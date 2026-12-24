//! Keeps Oblio running. Your apps stay open when the compositor stops and starts again.
//!
//!     oblio-session [--mine FOLDER] COMPOSITOR [SHELL]
//!
//! Apps talk to the compositor through a socket. This program holds it, so it's never gone: apps that can reconnect wait at the
//! door until there's a compositor again. For now those are apps made with Qt 6.
//!
//! When a new compositor doesn't work, the last one that did comes back.
//!
//! If you make your own compositor or shell, put it in FOLDER, with the same name. As long as it's there, it goes before the other
//! one.
//!
//! It does nothing else, so there's no reason for it to stop itself.

mod keep;
mod patience;

use std::{
    error::Error,
    os::fd::AsRawFd,
    path::{Path, PathBuf},
    process::ExitCode,
    thread,
};

use rustix::io::{FdFlags, fcntl_setfd};
use wayland_server::ListeningSocket;

use keep::keep;

fn main() -> ExitCode {
    let mut arguments = std::env::args_os().skip(1).peekable();
    let mine = arguments.next_if(|argument| argument == "--mine").and_then(|_| arguments.next()).map(PathBuf::from);
    let Some(compositor) = arguments.next() else {
        eprintln!("usage: oblio-session [--mine FOLDER] COMPOSITOR [SHELL]");
        return ExitCode::FAILURE;
    };
    match run(compositor.as_ref(), arguments.next().map(PathBuf::from), mine) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("oblio-session: {error}");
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

    if let Some(shell) = shell {
        let (name, mine) = (name.clone(), mine.clone());
        // It ends together with us.
        thread::spawn(move || {
            let kept = keep(&shell, mine.as_deref(), |command| {
                command.env("WAYLAND_DISPLAY", &name).env_remove("DISPLAY");
            });
            if let Err(error) = kept {
                eprintln!("oblio-session: {error}. You can go on without it.");
            }
        });
    }
    keep(compositor, mine.as_deref(), |command| {
        command.arg("--socket").arg(&name).arg(door.as_raw_fd().to_string());
        // Everything you open gets this from the compositor.
        command.env("QT_WAYLAND_RECONNECT", "1");
    })
}
