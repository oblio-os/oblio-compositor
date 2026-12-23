//! The mouse: what a click does, what you hold until you let go, and how the cursor looks. What's under it is in `app/under.rs`, and
//! what dragging does to a window, the world decides.

mod click;
mod cursor;
mod cursors;
mod grab;
mod hold;
mod motion;
mod mouse;
#[cfg(test)]
mod tests;

pub use cursors::Cursors;
pub use hold::Held;
pub use mouse::{Mouse, Over};
