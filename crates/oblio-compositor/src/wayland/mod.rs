//! Talking to apps. Smithay does the work; these files give it the answers it asks for.
//! Most of it is the same in every compositor. What is ours is in `windows.rs` and `frame.rs`.

mod clipboard;
mod frame;
mod layers;
mod output;
mod seat;
mod surfaces;
mod wayland;
mod windows;

pub use surfaces::ClientState;
pub use wayland::Wayland;
