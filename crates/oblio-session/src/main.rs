//! Keeps Oblio running. Your apps stay open when the compositor stops and starts again.
//!
//!     oblio-session [--mine FOLDER] COMPOSITOR [SHELL]
//!
//! Apps talk to the compositor through a socket. This program holds it, so it's never gone: apps that can reconnect wait at the
//! door until there's a compositor again. For now those are apps made with Qt 6.
//!
//! When a new compositor doesn't work, the last one that did comes back. It says itself that it works: see `oblio-agreed`. When none of them
//! works, the last try is without the windows that were saved, because it can be those that break it.
//!
//! If you make your own compositor or shell, put it in FOLDER, with the same name. As long as it's there, it goes before the other
//! one.
//!
//! It does nothing else, so there's no reason for it to stop itself.

mod keep;
mod log;
mod patience;
mod run;
mod state;

use std::{
    cell::Cell,
    error::Error,
    fs,
    os::fd::AsRawFd,
    path::{Path, PathBuf},
    process::ExitCode,
    sync::mpsc::channel,
    thread,
};

use rustix::io::{FdFlags, fcntl_setfd};
use wayland_server::ListeningSocket;

use keep::Program;
use state::States;

fn main() -> ExitCode {
    let mut arguments = std::env::args_os().skip(1).peekable();
    let mine = arguments.next_if(|argument| argument == "--mine").and_then(|_| arguments.next()).map(PathBuf::from);
    let Some(compositor) = arguments.next() else {
        oblio_say::say!("usage: oblio-session [--mine FOLDER] COMPOSITOR [SHELL]");
        return ExitCode::FAILURE;
    };
    match run(compositor.as_ref(), arguments.next().map(PathBuf::from), mine) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            oblio_say::say!("oblio-session: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Until you close the compositor, or it can't stay up.
fn run(compositor: &Path, shell: Option<PathBuf>, mine: Option<PathBuf>) -> Result<(), Box<dyn Error>> {
    let door = ListeningSocket::bind_auto("wayland", 1..33)?;
    let name = door.socket_name().ok_or("the socket has no name")?.to_owned();
    // Every compositor we start gets the same one.
    fcntl_setfd(&door, FdFlags::empty())?;

    log::keep_small();
    let states = States::new();
    // Every compositor that starts after the first one is a new chance for the shell.
    let (chance, new_chances) = channel();
    let is_first = Cell::new(true);
    if let Some(shell) = shell {
        let (name, mine, state) = (name.clone(), mine.clone(), states.of(&shell));
        // It ends together with us.
        thread::spawn(move || {
            let shell = Program { official: &shell, mine: mine.as_deref(), state, new_chances: Some(new_chances) };
            // It only gives up when we end.
            let _ = shell.keep(|command, _| {
                command.env("WAYLAND_DISPLAY", &name).env_remove("DISPLAY");
            });
        });
    }
    let compositor =
        Program { official: compositor, mine: mine.as_deref(), state: states.of(compositor), new_chances: None };
    compositor.keep(|command, last_try| {
        if last_try {
            forget_windows(&name.to_string_lossy());
        }
        command.arg("--socket").arg(&name).arg(door.as_raw_fd().to_string());
        // Everything you open gets this from the compositor.
        command.env("QT_WAYLAND_RECONNECT", "1");
        if !is_first.replace(false) {
            // There may be no shell to hear it.
            let _ = chance.send(());
        }
    })
}

/// It can be the saved windows that break every compositor. They stay next to it, to find out why.
fn forget_windows(socket: &str) {
    let Some(file) = oblio_agreed::memory(socket) else { return };
    if fs::rename(&file, file.with_extension("broken.json")).is_ok() {
        oblio_say::say!("oblio-session: no compositor works, so this is the last try, without the saved windows");
    }
}
