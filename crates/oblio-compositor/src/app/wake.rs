use std::{error::Error, os::fd::AsFd, sync::Arc};

use smithay::{
    backend::winit::{WinitEvent, WinitEventLoop},
    reexports::{
        calloop::{Interest, LoopHandle, Mode, PostAction, generic::Generic},
        wayland_server::Display,
    },
    wayland::socket::ListeningSocketSource,
};

use super::Oblio;
use crate::wayland::ClientState;

/// The three things that wake us up. Until one of them happens, we sleep.
pub fn up_for(
    on: &LoopHandle<'static, Oblio>,
    person: WinitEventLoop,
    door: ListeningSocketSource,
    display: &Display<Oblio>,
) -> Result<(), Box<dyn Error>> {
    // 1. The person did something.
    on.insert_source(person, |event, _, oblio| match event {
        WinitEvent::Input(event) => oblio.input(event),
        WinitEvent::Resized { size, .. } => oblio.resize(size),
        WinitEvent::Redraw => oblio.changed = true,
        WinitEvent::CloseRequested => oblio.closed = true,
        _ => {}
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

    Ok(())
}
