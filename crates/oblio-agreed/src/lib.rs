//! What `oblio-session` and the programs that it keeps running agree on. All three use this, so there's one place for
//! it. The shell is in another repository, and gets it from here.
//!
//! A program tells `oblio-session` how it's doing through a pipe. It's a file that's open already, and the variable
//! `OBLIO_SESSION_LINE` says which one: `PROCESS:NUMBER`, with the process that gave it. It takes one word on a line:
//!
//! - `waits`: nothing is wrong, but it can't show anything yet. This can take as long as it wants.
//! - `works`: you can see it.
//!
//! A program that never says anything is fine too. Then `oblio-session` can only look at how long it runs.

mod line;
mod memory;

pub use line::{LINE, Line, WAITS, WORKS};
pub use memory::memory;
