use std::{
    error::Error,
    time::{Duration, Instant},
};

use oblio_world::World;
use smithay::{
    reexports::{
        calloop::EventLoop,
        wayland_server::{Display, DisplayHandle},
    },
    utils::{Physical, SERIAL_COUNTER, Size},
};

use super::{Door, freeze::Freeze, memory::Memory, wake};
use crate::{
    host::{Host, Terminals, Turn},
    input::DirectionGuide,
    layer::{Layer, Layers},
    mouse::{Cursors, Mouse},
    popup::Popups,
    screen::Screen,
    settings::{self, CursorSettings, Settings},
    wayland::Wayland,
    window::{AppWindow, Together, Windows},
};

/// At most 250 pictures a second.
const BETWEEN_PICTURES: Duration = Duration::from_millis(4);

/// Everything the compositor knows.
pub struct Oblio {
    /// Decides: which windows there are, on which desktop, and which one is in use.
    pub world: World,
    /// The world for after a restart.
    pub memory: Memory,
    /// What the settings file says. The world has the sizes and the title bars too, because it decides with them.
    pub settings: Settings,
    pub windows: Windows,
    pub together: Together,
    /// What we need to talk to apps.
    pub wayland: Wayland,
    pub mouse: Mouse,
    pub popups: Popups,
    /// Where the arrows would take you.
    pub direction_guide: DirectionGuide,
    pub layers: Layers,
    pub terminals: Terminals,
    /// Something looks different, so a new picture is needed.
    pub changed: bool,
    /// When the person last did something, in milliseconds. Apps get it with everything the mouse and the keyboard do.
    pub time: u32,
    /// Our own window was closed.
    pub closed: bool,
    /// The name apps use to find us, like "wayland-2".
    pub socket: String,
}

impl Oblio {
    fn new(display: &DisplayHandle, socket: String, terminals: Terminals) -> Result<Self, Box<dyn Error>> {
        let memory = Memory::of(&socket)?;
        Ok(Self {
            world: memory.world(),
            memory,
            settings: Settings::default(),
            windows: Windows::default(),
            together: Together::default(),
            wayland: Wayland::new(display)?,
            mouse: Mouse::new(Cursors::new(CursorSettings::default())),
            popups: Popups::default(),
            direction_guide: DirectionGuide::default(),
            layers: Layers::default(),
            terminals,
            changed: true,
            time: 0,
            closed: false,
            socket,
        })
    }

    pub fn run(door: Door) -> Result<(), Box<dyn Error>> {
        let turn = Turn::wait()?;
        // Starting counts too, but not the wait for our turn.
        let freeze = Freeze::guard();
        let (host, outside, terminals) = Host::open(turn)?;
        let mut screen = Screen::new(host)?;
        let mut display: Display<Self> = Display::new()?;

        let mut oblio = Self::new(&display.handle(), door.name, terminals)?;
        oblio.resize(screen.size(), screen.refresh());
        // Until it moves, the mouse is in the middle.
        let (x, y) = oblio.world.screen().middle();
        oblio.mouse.at = (f64::from(x), f64::from(y)).into();
        if let Err(error) = settings::bring_up_to_date() {
            eprintln!("settings: {error}");
        }
        oblio.read_settings();

        let mut events: EventLoop<Self> = EventLoop::try_new()?;
        events.handle().insert_source(freeze, |(), (), _| ()).map_err(|failed| failed.error)?;
        wake::up_for(&events.handle(), outside, door.socket, &display)?;

        let start = Instant::now();
        let mut drawn = Instant::now();
        while !oblio.closed {
            // Something to draw: sleep until it's time for the next picture. Nothing to draw: until something happens, a cursor
            // that moves looks different, the direction guide comes, or an app takes too long, or has to come back.
            let next_look = [
                oblio.mouse.next_look,
                oblio.direction_guide.comes_at(),
                oblio.together.time_is_up(),
                oblio.next_look_for_apps(),
            ];
            let next_look = next_look.into_iter().flatten().min();
            let until_then = next_look.map(|at| at.saturating_duration_since(Instant::now()));
            let wait = match (screen.is_ready(), oblio.changed) {
                // We hear it when it is. Until then there's no use for a new picture.
                (false, _) => None,
                (true, true) => Some(BETWEEN_PICTURES.saturating_sub(drawn.elapsed())),
                (true, false) => until_then,
            };
            events.dispatch(wait, &mut oblio)?;
            oblio.changed |= next_look.is_some_and(|at| at <= Instant::now());
            display.dispatch_clients(&mut oblio)?;
            oblio.stop_waiting_for_apps();

            if oblio.changed && screen.is_ready() && drawn.elapsed() >= BETWEEN_PICTURES {
                drawn = Instant::now();
                oblio.change_tiles();
                oblio.show_guide_in_time();
                let cursor = oblio.cursor();
                screen.hide_other_cursor(&cursor);
                for surface in oblio.surfaces() {
                    // Only this app has a problem. Everything else carries on.
                    if let Err(error) = screen.load(&surface) {
                        eprintln!("an app has a picture that can't be read: {error}");
                    }
                }
                // The size can change any moment, so the slow work is done before we ask. Everything from here on uses this one:
                // what we tell the apps, where things go, and what we draw on.
                let size = screen.size();
                oblio.resize(size, screen.refresh());
                oblio.changed = false;
                oblio.tell_apps_their_state();
                oblio.tell_layers_their_size();
                screen.draw(size, &oblio.settings.theme, &oblio.scene(), &cursor)?;
                oblio.tell_apps_drawn(start.elapsed());
                oblio.remember();
            }
            display.flush_clients()?;
        }
        Ok(())
    }

    /// The settings file is new or changed. With a mistake in it, everything stays as it was.
    pub fn read_settings(&mut self) {
        // You can switch title bars with a key too, and then the world knows better.
        let now = Settings { title_bars: self.world.title_bars.clone(), ..self.settings.clone() };
        match settings::read(&now) {
            Ok(new) if new == now => {}
            Ok(new) => {
                (self.world.sizes, self.world.title_bars) = (new.sizes, new.title_bars.clone());
                if new.cursor != now.cursor {
                    self.mouse.cursors = Cursors::new(new.cursor.clone());
                }
                self.settings = new;
                self.world_changed();
            }
            Err(error) => eprintln!("settings: {error}"),
        }
    }

    /// The screen has this size now. The world is the one that remembers it.
    fn resize(&mut self, size: Size<i32, Physical>, refresh: i32) {
        self.arrange(size.into());
        self.wayland.tell_screen(size, refresh);
    }

    /// The world changed: give the keyboard and the pointer to the windows that should have them now. Everything that changes the
    /// world ends up here.
    pub fn world_changed(&mut self) {
        self.changed = true;
        if self.menu_is_old() {
            return self.close_menu();
        }
        let typing = self.keyboard_layer().map(Layer::surface);
        let typing =
            typing.or_else(|| self.in_use().and_then(|id| self.windows.get(id)).map(AppWindow::surface)).cloned();
        let keyboard = self.wayland.keyboard.clone();
        keyboard.set_focus(self, typing, SERIAL_COUNTER.next_serial());
        self.tell_pointer();
    }
}
