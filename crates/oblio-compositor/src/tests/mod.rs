//! The whole compositor, without a screen: a real `Oblio`, apps that really talk to it, and a hand on the mouse and the keyboard.
//!
//! A test says what a person or an app does, and then what an app heard or where you see something. It never asks how that came about,
//! so the code can be built differently and the test still holds.
//!
//! `#[ignore = "known bug: ..."]` is on what should be true and isn't yet. `cargo test -- --ignored` shows them all.
//!
//! What only needs the rules about windows is tested in `oblio-world`, and small pieces next to their own code.

mod app;
mod copies;
mod desk;
mod hand;

mod bars;
mod broken_apps;
mod card;
mod clipboard;
mod keyboard;
mod log;
mod menus;
mod mouse;
mod pictures;
mod random;
mod restart;
mod settings;
mod shell;
mod title_bars;
mod touchpad;
mod windows;
