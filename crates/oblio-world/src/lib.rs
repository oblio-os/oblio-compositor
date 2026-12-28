//! The brain of the desktop: which windows there are, where they are, and which one is in use.
//! It knows nothing about graphics or about how apps talk to us, so it can be tested without any of them.
//!
//! - `world.rs` is the only door: every change goes through it as an `Event` (`event.rs`). Most of those are an `Action` (`action.rs`), what
//!   someone wants.
//! - `state.rs` has every fact once. `windows.rs`, `order.rs`, `desktops.rs`, `hand.rs`, `choices.rs` and the folder `tiles` are its parts.
//! - `rules.rs` has what's always true. It runs after every change, so no action has to think of it.
//! - The actions only say what you want: `opening.rs` windows that come and go, `using.rs` which one you use and which ones you see,
//!   `shapes.rs` how much of the screen one fills, `tiling.rs` where a tile goes, `moving.rs` and `resizing.rs` the keys for that,
//!   `grip.rs` the mouse, `landing.rs` what the edges of the screen are for, `dialogs.rs` which windows belong to another one,
//!   `neighbours.rs` which one is on what side, `together.rs` how tiles change in one picture, and `returning.rs` how windows come
//!   back after a restart.
//! - `places.rs` says where everything is. `saved.rs` is how it's written down for after a restart.
//!
//! The other files are small things that all of them use.

mod action;
mod choices;
mod desktops;
mod dialogs;
mod drawn;
mod edges;
mod event;
mod fit;
mod frame;
mod grip;
mod hand;
mod landing;
mod moving;
mod neighbours;
mod opening;
mod order;
mod panel;
mod place;
mod places;
mod resizing;
mod returning;
mod rules;
mod saved;
mod shape;
mod shapes;
mod sizes;
mod state;
mod tiles;
mod tiling;
mod title_bars;
mod together;
mod using;
mod windows;
mod world;

pub use action::Action;
pub use choices::Choices;
pub use desktops::DesktopNumber;
pub use drawn::{Deal, Drawn};
pub use edges::{Edges, Side};
pub use event::Event;
pub use fit::Fit;
pub use frame::Frame;
pub use grip::Grip;
pub use landing::{Landing, Part};
pub use panel::{Keeps, Margin, Panel, arrange};
pub use place::Place;
pub use shape::Shape;
pub use sizes::Sizes;
pub use state::State;
pub use title_bars::TitleBars;
pub use world::{Listener, World};
