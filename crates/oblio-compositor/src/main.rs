//! The compositor. For now it runs inside a normal window.
//!
//!     cargo run -p oblio-compositor -- konsole

mod app;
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
    let app = std::env::args().nth(1).ok_or("which app should I open? for example: oblio-compositor konsole".into());
    match app.and_then(app::Oblio::run) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("oblio-compositor: {error}");
            ExitCode::FAILURE
        }
    }
}
