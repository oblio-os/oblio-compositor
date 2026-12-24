use std::{
    error::Error,
    io::ErrorKind,
    os::{fd::AsFd, unix::net::UnixListener},
    sync::Arc,
};

use smithay::reexports::{
    calloop::{
        Interest, LoopHandle, Mode, PostAction,
        generic::{Generic, NoIoDrop},
    },
    wayland_server::Display,
};

use super::Oblio;
use crate::{
    host::{Listener, News as HostNews},
    settings::{self, News},
    wayland::ClientState,
};

/// The things that wake us up. Until one of them happens, we sleep.
pub fn up_for(
    on: &LoopHandle<'static, Oblio>,
    outside: Listener,
    door: UnixListener,
    display: &Display<Oblio>,
) -> Result<(), Box<dyn Error>> {
    // 1. The person did something, or something happened to the screen.
    outside.listen(on, |oblio, news| match news {
        HostNews::InWindow(event) => oblio.input(event),
        HostNews::OnComputer(event) => oblio.input(event),
        HostNews::KeyboardGone => oblio.let_go_of_keys(),
        HostNews::DrawAgain => oblio.changed = true,
        HostNews::Closed => oblio.closed = true,
    })?;

    // 2. A new app knocks on the door.
    let mut apps = display.handle();
    on.insert_source(Generic::new(door, Interest::READ, Mode::Level), move |_, door, _| {
        match door.accept() {
            Ok((app, _)) => {
                if let Err(error) = apps.insert_client(app, Arc::new(ClientState::default())) {
                    eprintln!("an app couldn't connect: {error}");
                }
            }
            // It left again before we could open.
            Err(error) if error.kind() == ErrorKind::WouldBlock => {}
            Err(error) => eprintln!("an app couldn't connect: {error}"),
        }
        Ok(PostAction::Continue)
    })
    .map_err(|failed| failed.error)?;

    // 3. An app says something. We only wake up here; the main loop reads it.
    let talk = display.as_fd().try_clone_to_owned()?;
    on.insert_source(Generic::new(talk, Interest::READ, Mode::Level), |_, _, _| Ok(PostAction::Continue))
        .map_err(|failed| failed.error)?;

    // 4. The settings file changed. We read all of it again.
    match settings::watch() {
        Ok(news) => {
            let read = |_, news: &mut NoIoDrop<News>, oblio: &mut Oblio| {
                if news.is_about_settings() {
                    oblio.read_settings();
                }
                Ok(PostAction::Continue)
            };
            on.insert_source(Generic::new(news, Interest::READ, Mode::Level), read).map_err(|failed| failed.error)?;
        }
        Err(error) => eprintln!("settings: changes only show after a restart: {error}"),
    }
    Ok(())
}
