use std::{
    error::Error,
    ffi::OsString,
    time::{Duration, Instant},
};

use oblio_agreed::Line;
use oblio_say::Trouble;
use oblio_settings::SettingsFile;
use smithay::reexports::{calloop::EventLoop, wayland_server::Display};

use super::{Oblio, app::Files, door::Door, freeze::Freeze, log::Log, memory::Memory, wake, wayland::display};
use crate::{
    host::{Host, Turn},
    screen::{Look, Screen},
};

/// At most 250 pictures a second.
const BETWEEN_PICTURES: Duration = Duration::from_millis(4);

/// How long the screen shows one picture. It shows this many in 1000 seconds.
fn one_picture(refresh: i32) -> Duration {
    Duration::from_secs(1000) / refresh.max(1).unsigned_abs()
}

const UNREADABLE: &str = "an app has a picture that can't be read";

/// Start the desktop, and run it until its window closes.
pub fn run(arguments: impl IntoIterator<Item = OsString>) -> Result<(), Box<dyn Error>> {
    let mut line = Line::take();
    let door = Door::from_arguments(arguments)?;
    line.waits();
    let turn = Turn::wait()?;
    // Starting counts too, but not the wait for our turn.
    let freeze = Freeze::guard();
    let (host, outside, terminals, devices) = Host::open(turn)?;
    let mut screen = Screen::new(host)?;
    let mut display: Display<Oblio> = display()?;

    let files = Files { memory: Memory::of(&door.name)?, log: Log::of(&door.name)?, settings: SettingsFile::yours() };
    let mut events: EventLoop<Oblio> = EventLoop::try_new()?;
    let mut oblio = Oblio::new(&display.handle(), events.handle(), door.name, files, terminals, devices)?;
    oblio.resize(screen.size(), screen.refresh());
    // Until it moves, the mouse is in the middle.
    let (x, y) = oblio.world.screen().middle();
    oblio.mouse.move_to((f64::from(x), f64::from(y)).into());
    if let Err(error) = oblio.settings_file.bring_up_to_date() {
        oblio_say::say!("settings: {error}");
    }
    oblio.read_settings();

    screen.card().into_iter().for_each(|card| oblio.draws_with(&card));
    events.handle().insert_source(freeze, |(), (), _| ()).map_err(|failed| failed.error)?;
    wake::up_for(&events.handle(), outside, door.socket, &display, oblio.settings_file.watch())?;

    let start = Instant::now();
    let (mut drawn, mut pause) = (Instant::now(), BETWEEN_PICTURES);
    let mut last: Option<Look> = None;
    let mut unreadable = Trouble::default();
    // The last picture is right, and everyone knows everything.
    let mut done = false;
    while !oblio.closed {
        // There can be something to draw: sleep until it's time for the next picture. Nothing to draw: until something happens, a
        // cursor that moves looks different, the direction guide comes, a shortcut repeats, or an app takes too long, or has to
        // come back.
        let next_look = [
            oblio.mouse.next_look(),
            oblio.direction_guide.comes_at(),
            oblio.repeat.next(),
            oblio.together.time_is_up(),
            oblio.next_look_for_apps(),
        ];
        let next_look = next_look.into_iter().flatten().min();
        let until = |at: Option<Instant>| at.map(|at| at.saturating_duration_since(Instant::now()));
        let wait = match (screen.is_ready(), done) {
            // We hear it when it is, or we've waited long enough. Until then there's no use for a new picture.
            (false, _) => until(screen.too_long_at()),
            (true, false) => Some(pause.saturating_sub(drawn.elapsed())),
            (true, true) => until(next_look),
        };
        events.dispatch(wait, &mut oblio)?;
        oblio.round(&mut display, |picture| unreadable.hear(UNREADABLE, screen.read(picture)).is_some())?;
        // Whatever it was that woke us, we look what's different now. Nobody has to say so.
        done = false;
        if screen.starts_over(Instant::now()) {
            last = None;
        }
        // A picture is on the screen.
        if last.is_some() && screen.is_ready() {
            line.works();
        }

        if screen.is_ready() && drawn.elapsed() >= pause {
            let now = Instant::now();
            let (look, more) = oblio.next_look(|surfaces| {
                // With a picture that can't be read, only that app has a problem. Everything else carries on.
                let loaded = surfaces.iter().map(|surface| screen.load(surface)).filter(Result::is_err).last();
                unreadable.hear(UNREADABLE, loaded.unwrap_or(Ok(())));
                (screen.size(), screen.refresh())
            });
            let new = oblio.is_new(&look, last.as_ref());
            if new {
                drawn = now;
                // Without anything to see there's no news from the screen that it's there. Then apps still draw at its pace.
                pause = if screen.draw(&look)? { BETWEEN_PICTURES } else { one_picture(screen.refresh()) };
                last = Some(look);
            }
            oblio.tell_apps_drawn(start.elapsed());
            oblio.remember();
            done = !new && !more;
        }
        display.flush_clients()?;
    }
    Ok(())
}
