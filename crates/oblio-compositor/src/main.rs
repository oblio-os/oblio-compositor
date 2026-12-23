//! The compositor. For now it runs inside a normal window.
//!
//!     oblio-compositor [PROGRAM [ARGUMENTS]]
//!
//! It starts this program first, like the shell.

mod app;
mod apps;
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
