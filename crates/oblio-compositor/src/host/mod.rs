//! What Oblio runs on: a window on another desktop, or the computer itself. The only place that knows which one it is.

mod card;
mod devices;
mod host;
mod last_picture;
mod news;
#[cfg(test)]
mod nowhere;
mod real;
mod refused;
mod terminals;
mod waiting;
mod window;

pub use card::Card;
pub use devices::Devices;
pub use host::{Host, Listener, Turn};
pub use news::News;
#[cfg(test)]
pub use nowhere::Nowhere;
pub use terminals::Terminals;
