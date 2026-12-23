//! The brain of the desktop: which windows there are, where they are, and which one is in use.
//! It knows nothing about graphics or about how apps talk to us, so it can be tested without any of them.
//!
//! `World` is all of it together, in four files: `world.rs` has the windows and desktops, `shapes.rs` how much of the screen a
//! window fills, `places.rs` where everything is, and `grip.rs` what you do with the mouse. The other files are its parts.

mod desktop;
mod drawn;
mod edges;
mod fit;
mod frame;
mod grip;
mod panel;
mod place;
mod places;
mod shape;
mod shapes;
mod sizes;
mod tiles;
mod title_bars;
mod window;
mod world;

pub use drawn::{Deal, Drawn};
pub use edges::Edges;
pub use fit::Fit;
pub use frame::Frame;
pub use grip::Grip;
pub use panel::{Keeps, Margin, Panel};
pub use place::Place;
pub use shape::Shape;
pub use sizes::Sizes;
pub use title_bars::TitleBars;
pub use world::World;
