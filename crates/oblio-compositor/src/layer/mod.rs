//! What isn't a window but has its own spot on the screen: the wallpaper, bars, docks, notifications, a launcher. Each is on a
//! layer: some are behind the windows, some in front of them. Other programs draw them, like our own shell.

mod keyboard;
mod layer;
mod layers;

pub use layer::Layer;
pub use layers::Layers;
