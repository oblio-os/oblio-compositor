//! What Oblio runs on: a window on another desktop, or the computer itself. The only place that knows which one it is.

mod card;
mod host;
mod news;
#[cfg(test)]
mod nowhere;
mod real;
mod terminals;
mod touchpads;
mod waiting;
mod window;

pub use card::Card;
pub use host::{Host, Listener, Turn};
pub use news::News;
#[cfg(test)]
pub use nowhere::Nowhere;
pub use terminals::Terminals;
pub use touchpads::Touchpads;
