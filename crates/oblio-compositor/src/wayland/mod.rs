//! Talking to apps. Smithay does the work; these files give it the answers it asks for.
//! Most of it is the same in every compositor. What we do with it is in the other folders.

mod clipboard;
mod frame;
mod layers;
mod numbers;
mod output;
mod seat;
mod surfaces;
mod wayland;
mod windows;

pub use numbers::{drawn_size, limited};
pub use surfaces::ClientState;
pub use wayland::Wayland;
