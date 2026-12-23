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

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let app = std::env::args().nth(1).ok_or("which app should I open? for example: oblio-compositor konsole")?;
    app::Oblio::run(app)
}
