//! The mouse: where it is, what a click is for, and how the cursor looks. What's under it is in `app/under.rs`, who hears of it in
//! `app/pointer.rs`, and what dragging does to a window, the world decides.

mod click;
mod cursor;
mod cursors;
mod motion;
mod mouse;
#[cfg(test)]
mod tests;

pub use click::{Click, MIDDLE};
pub use motion::scroll;
pub use mouse::{Mouse, Over, Part};
