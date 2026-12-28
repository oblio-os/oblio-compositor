//! Shows one picture of everything, and decides nothing: what goes where comes in a `Scene`. It becomes a list of things, front to back,
//! and the host draws the ones that are different from the last picture.

mod border;
mod canvas;
mod cursor;
mod fill;
mod part;
mod screen;
mod thing;

pub use border::{Border, Outline};
pub use cursor::Cursor;
pub use screen::{Drawing, Look, Picture, Scene, Screen};
