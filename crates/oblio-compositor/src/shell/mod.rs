//! The line to `oblio-shell`: what it hears about the desktop, and what it can ask.
//!
//! What they can say is in `oblio-shell.xml`. Something new starts there, then in `News`, and then it doesn't build until
//! `app/tell.rs` says where it comes from.

mod protocol;
mod shells;
mod who;

pub use protocol::oblio_shell_v1::{Kind, OblioShellV1, Request};
pub use shells::{News, Shells};
pub use who::is_the_shell;
