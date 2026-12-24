//! The brain of the desktop: which windows there are, where they are, and which one is in use.
//! It knows nothing about graphics or about how apps talk to us, so it can be tested without any of them.
//!
//! `World` is all of it together, in nine files: `world.rs` has the windows and desktops, `shapes.rs` how much of the screen a
//! window fills, `tiling.rs` where a tile goes, `places.rs` where everything is, `together.rs` how tiles change, `grip.rs` what
//! you do with the mouse, `dialogs.rs` which windows belong to another one, `neighbours.rs` which one is on what side, and
//! `returning.rs` how windows come back after a restart. The other files are its parts.

mod desktop;
mod dialogs;
mod drawn;
mod edges;
mod fit;
mod frame;
mod grip;
mod neighbours;
mod panel;
mod place;
mod places;
mod returning;
mod shape;
mod shapes;
mod sizes;
mod tiles;
mod tiling;
mod title_bars;
mod together;
mod window;
mod world;

pub use desktop::DesktopNumber;
pub use drawn::{Deal, Drawn};
pub use edges::{Edges, Side};
pub use fit::Fit;
pub use frame::Frame;
pub use grip::Grip;
pub use panel::{Keeps, Margin, Panel};
pub use place::Place;
pub use shape::Shape;
pub use sizes::Sizes;
pub use title_bars::TitleBars;
pub use world::World;
