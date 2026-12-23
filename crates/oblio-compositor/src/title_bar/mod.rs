//! How a title bar looks: where its parts go, and painting them. Which windows have one, the world decides.

mod canvas;
mod fonts;
mod icon;
mod layout;
mod painter;

pub use layout::{Button, Layout};
pub use painter::{Painter, TitleBar};
