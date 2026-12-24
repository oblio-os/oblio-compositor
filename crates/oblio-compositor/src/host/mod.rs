//! What Oblio runs on: a window on another desktop, or the computer itself. The only place that knows which one it is.

mod host;
mod news;
mod real;
mod terminals;
mod window;

pub use host::{Host, Listener, Turn};
pub use news::News;
pub use terminals::Terminals;
