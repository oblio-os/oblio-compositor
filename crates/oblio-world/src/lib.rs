//! The brain of the desktop: which windows there are, where they are, and which one is in use.
//! It knows nothing about screens, graphics or apps, so it can be tested without any of them.

mod edges;
mod fit;
mod frame;
mod panel;
mod place;
mod shape;
mod title_bars;
mod window;
mod world;

pub use edges::Edges;
pub use fit::Fit;
pub use frame::Frame;
pub use panel::{Keeps, Margin, Panel};
pub use place::Place;
pub use shape::Shape;
pub use title_bars::TitleBars;
pub use window::Window;
pub use world::World;
