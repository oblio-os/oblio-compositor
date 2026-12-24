//! Everything together. Each part of the desktop has its own folder; here they meet: what there is to draw, what's under the
//! mouse, and what a surface belongs to.

mod app;
mod door;
mod freeze;
mod memory;
mod owner;
mod pictures;
mod under;
mod wake;

pub use app::Oblio;
pub use door::Door;
pub use owner::Owner;
pub use under::Under;
