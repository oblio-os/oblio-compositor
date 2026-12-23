use std::{error::Error, os::fd::AsFd, sync::Arc};

use smithay::{
    backend::winit::{WinitEvent, WinitEventLoop},
    reexports::{
        calloop::{
            Interest, LoopHandle, Mode, PostAction,
            generic::{Generic, NoIoDrop},
        },
        wayland_server::Display,
    },
    wayland::socket::ListeningSocketSource,
};

use super::Oblio;
use crate::{
    settings::{self, News},
    wayland::ClientState,
};

/// The things that wake us up. Until one of them happens, we sleep.
pub fn up_for(
    on: &LoopHandle<'static, Oblio>,
    person: WinitEventLoop,
    door: ListeningSocketSource,
    display: &Display<Oblio>,
) -> Result<(), Box<dyn Error>> {
    // 1. The person did something.
    on.insert_source(person, |event, _, oblio| match event {
        WinitEvent::Input(event) => oblio.input(event),
        // The next picture asks for the size itself.
        WinitEvent::Resized { .. } | WinitEvent::Redraw => oblio.changed = true,
        WinitEvent::CloseRequested => oblio.closed = true,
        WinitEvent::Focus(false) => oblio.let_go_of_keys(),
        WinitEvent::Focus(true) => {}
    })
    .map_err(|failed| failed.error)?;

    // 2. A new app knocks on the door.
    let mut apps = display.handle();
    on.insert_source(door, move |app, _, _| {
        if let Err(error) = apps.insert_client(app, Arc::new(ClientState::default())) {
            eprintln!("an app couldn't connect: {error}");
        }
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
