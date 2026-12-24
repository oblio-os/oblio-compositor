//! The compositor. For now it runs inside a normal window.
//!
//!     oblio-compositor [PROGRAM [ARGUMENTS]]
//!
//! It starts this program first, like the shell.
//!
//! Which part knows which:
//!
//! - `oblio-world`, a crate of its own, decides where every window is and which one is in use. It knows nothing of the rest.
//! - `theme`, `settings`, `title_bar` and `screen` are how things look, and drawing them. Each only knows the ones before it, and
//!   none of them knows what happens on the desktop: they get told.
//! - `window`, `layer`, `popup`, `mouse`, `input`, `apps` and `wayland` each do their own part of `Oblio`, which is in `app`. There
//!   they meet.
//!
//! `boundaries.rs` checks this with the other tests.

mod app;
mod apps;
#[cfg(test)]
mod boundaries;
mod input;
mod layer;
mod mouse;
mod popup;
mod screen;
mod settings;
mod theme;
mod title_bar;
mod wayland;
mod window;

use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let mut arguments = std::env::args_os().skip(1);
    let first = arguments.next().map(|program| {
        let mut first = Command::new(program);
        first.args(arguments);
        first
    });
    match app::Oblio::run(first) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("oblio-compositor: {error}");
            ExitCode::FAILURE
        }
    }
}
