//! The compositor. Inside another desktop it's a normal window. Without one, it takes the screen, the keyboard and the mouse.
//!
//! `oblio-session` starts it, and starts it again when it stops.
//!
//! Which part knows which:
//!
//! - `oblio-world`, a crate of its own, decides where every window is and which one is in use. It knows nothing of the rest.
//! - `host` is what it runs on: that window, or the computer itself. It doesn't know what we draw.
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
mod host;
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

use std::process::ExitCode;

fn main() -> ExitCode {
    // The system names us after the file we came from, and an older one of us, that `oblio-session` went back to, has none. This is
    // how `oblio-desktop` finds us.
    let _ = rustix::thread::set_name(c"oblio-compositor");
    let ended = app::Door::from_arguments(std::env::args_os().skip(1)).and_then(app::Oblio::run);
    match ended {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("oblio-compositor: {error}");
            ExitCode::FAILURE
        }
    }
}
