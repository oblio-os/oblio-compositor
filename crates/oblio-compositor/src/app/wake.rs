use std::{
    cell::Cell,
    error::Error,
    io::ErrorKind,
    os::{fd::AsFd, unix::net::UnixListener},
    rc::Rc,
    sync::Arc,
    time::Duration,
};

use oblio_say::Trouble;
use oblio_settings::News;
use smithay::reexports::{
    calloop::{
        Interest, LoopHandle, Mode, PostAction,
        generic::{Generic, NoIoDrop},
        timer::{TimeoutAction, Timer},
    },
    wayland_server::{Display, DisplayHandle},
};

use super::{Oblio, wayland::ClientState};
use crate::{
    host::{Listener, News as HostNews},
    shell::is_the_shell,
};

/// When an app can't come in, it stays at the door, and we'd hear it knock without a pause. So we look again after this long.
const DOOR_STAYS_CLOSED: Duration = Duration::from_secs(1);

fn let_in(on: &LoopHandle<'static, Oblio>, door: UnixListener, mut apps: DisplayHandle) -> Result<(), Box<dyn Error>> {
    let (door, mut trouble) = (Generic::new(door, Interest::READ, Mode::Level), Trouble::default());
    let this = Rc::new(Cell::new(None));
    let (later, itself) = (on.clone(), this.clone());
    let source = on.insert_source(door, move |_, door, _| {
        let app = match door.accept() {
            // It left again before we could open.
            Err(error) if error.kind() == ErrorKind::WouldBlock => return Ok(PostAction::Continue),
            app => app.and_then(|(app, _)| {
                let state = ClientState::new(is_the_shell(&app));
                apps.insert_client(app, Arc::new(state))
            }),
        };
        if trouble.hear("an app couldn't connect", app).is_some() {
            return Ok(PostAction::Continue);
        }
        // Mostly there are too many open files, until another app ends.
        let (door, on) = (itself.get(), later.clone());
        let open = move |_, (): &mut (), _: &mut Oblio| {
            let opened = door.map_or(Ok(()), |door| on.enable(&door));
            Trouble::default().hear("no new apps can connect", opened);
            TimeoutAction::Drop
        };
        match later.insert_source(Timer::from_duration(DOOR_STAYS_CLOSED), open) {
            Ok(_) => Ok(PostAction::Disable),
            Err(_) => Ok(PostAction::Continue),
        }
    });
    this.set(Some(source.map_err(|failed| failed.error)?));
    Ok(())
}

/// The things that wake us up. Until one of them happens, we sleep.
pub fn up_for(
    on: &LoopHandle<'static, Oblio>,
    outside: Listener,
    door: UnixListener,
    display: &Display<Oblio>,
    settings: Result<News, Box<dyn Error>>,
) -> Result<(), Box<dyn Error>> {
    // 1. The person did something, or something happened to the screen.
    outside.listen(on, |oblio, news| match news {
        HostNews::InWindow(event) => oblio.input(event),
        HostNews::OnComputer(event) => oblio.input(event),
        HostNews::KeyboardGone => oblio.let_go_of_keys(),
        HostNews::DrawAgain => oblio.new_pixels = true,
        HostNews::Closed => oblio.closed = true,
    })?;

    // 2. A new app knocks on the door.
    let_in(on, door, display.handle())?;

    // 3. An app says something. We only wake up here; the main loop reads it.
    let talk = display.as_fd().try_clone_to_owned()?;
    on.insert_source(Generic::new(talk, Interest::READ, Mode::Level), |_, _, _| Ok(PostAction::Continue))
        .map_err(|failed| failed.error)?;

    // 4. The settings file changed. We read all of it again.
    match settings {
        Ok(news) => {
            let read = |_, news: &mut NoIoDrop<News>, oblio: &mut Oblio| {
                if news.is_about_settings() {
                    oblio.read_settings();
                }
                Ok(PostAction::Continue)
            };
            on.insert_source(Generic::new(news, Interest::READ, Mode::Level), read).map_err(|failed| failed.error)?;
        }
        Err(error) => oblio_say::say!("settings: changes only show after a restart: {error}"),
    }
    Ok(())
}
