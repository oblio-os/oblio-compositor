//! Talking to apps. Smithay does the work; these files give it the answers it asks for.
//! Most of it is the same in every compositor. It wants the whole `Oblio`, so it's here. What we do with it is in the other folders.

mod card;
mod clipboard;
mod display;
mod frame;
mod layers;
mod our_click;
mod output;
mod seat;
mod shell;
mod surfaces;
mod wayland;
mod windows;

pub(super) use card::still_drawing;
pub use display::display;
pub(super) use our_click::OurClick;
pub use surfaces::ClientState;
pub use wayland::Wayland;
