//! Everything together. Each part of the desktop has its own folder and keeps its own facts, and none of them can see this one. Here they
//! meet, with one idea in each file:
//!
//! - `run.rs` is the loop. `wake.rs` is what wakes it up.
//! - `act.rs` is the one door for what someone asks. `log.rs` writes it down.
//! - `tell.rs` tells everyone what's true now.
//! - `input.rs`, `keyboard.rs` and `pointer.rs` are the way in for what the person does, and `wayland/` for what apps do.
//! - `windows.rs`, `together.rs`, `popups.rs`, `title_bars.rs`, `owner.rs`, `under.rs` and `pictures.rs` each answer a question that takes
//!   more than one part, like what's under the mouse.
//!
//! A rule doesn't belong here. When something here has to decide how, it's for one of the parts, or for the world.

mod act;
mod app;
mod door;
mod freeze;
mod input;
mod keyboard;
mod log;
mod memory;
mod owner;
mod pictures;
mod pointer;
mod popups;
mod run;
mod tell;
mod title_bars;
mod together;
mod under;
mod wake;
mod wayland;
mod windows;

use app::Oblio;
pub use run::run;

/// What the tests may look at. For everyone else, `run` is all there is.
#[cfg(test)]
pub mod inside {
    pub use super::{
        app::Oblio,
        log::{Log, tests as logs},
        memory::Memory,
        wayland::{ClientState, display},
    };
}
