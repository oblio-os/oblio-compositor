//! Keeps Oblio running. Your apps stay open when the compositor stops and starts again.
//!
//!     oblio-session COMPOSITOR [SHELL]
//!
//! Apps talk to the compositor through a socket. This program holds it, so it's never gone: apps that can reconnect wait at the
//! door until there's a compositor again. For now those are apps made with Qt 6.
//!
//! It does nothing else, so there's no reason for it to stop itself.

mod keep;
mod patience;

use std::{
    error::Error,
    ffi::{OsStr, OsString},
    os::fd::AsRawFd,
    process::{Command, ExitCode},
    thread,
};

use rustix::io::{FdFlags, fcntl_setfd};
use wayland_server::ListeningSocket;

use keep::keep;

fn main() -> ExitCode {
    let mut programs = std::env::args_os().skip(1);
    let Some(compositor) = programs.next() else {
        eprintln!("usage: oblio-session COMPOSITOR [SHELL]");
        return ExitCode::FAILURE;
    };
    match run(&compositor, programs.next()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("oblio-session: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Until you close the compositor, or it can't stay up.
fn run(compositor: &OsStr, shell: Option<OsString>) -> Result<(), Box<dyn Error>> {
    let door = ListeningSocket::bind_auto("wayland", 1..33)?;
    let name = door.socket_name().ok_or("the socket has no name")?.to_owned();
    // Every compositor we start gets the same one.
    fcntl_setfd(&door, FdFlags::empty())?;

    if let Some(shell) = shell {
        let name = name.clone();
        // It ends together with us.
        thread::spawn(move || {
            let shell = || {
                let mut command = Command::new(&shell);
                command.env("WAYLAND_DISPLAY", &name).env_remove("DISPLAY");
                command
            };
            if let Err(error) = keep(shell) {
                eprintln!("oblio-session: {error}. You can go on without it.");
            }
        });
    }
    keep(|| {
        let mut command = Command::new(compositor);
        command.arg("--socket").arg(&name).arg(door.as_raw_fd().to_string());
        // Everything you open gets this from the compositor.
        command.env("QT_WAYLAND_RECONNECT", "1");
        command
    })
}
