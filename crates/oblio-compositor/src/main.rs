//! The compositor. Inside another desktop it's a normal window. Without one, it takes the screen, the keyboard and the mouse.
//!
//! `oblio-session` starts it, and starts it again when it stops.
//!
//! Which part knows which:
//!
//! - `oblio-world`, a crate of its own, decides where every window is and which one is in use. It knows nothing of the rest.
//! - `oblio-settings`, another one, knows the settings file and nothing else.
//! - `host` is what it runs on: that window, or the computer itself. It doesn't know what we draw.
//! - `theme`, `title_bar` and `screen` are how things look, and drawing them. Each only knows the ones before it, and
//!   none of them knows what happens on the desktop: they get told.
//! - `window`, `layer`, `popup`, `mouse`, `input`, `apps` and `shell` each keep their own facts, get what they need, and answer. They can't write
//!   each other's facts.
//! - `app` connects all of them. None of them can see it.
//! - `request` and `surface` are small things that a few of them share.
//!
//! Whoever asks for something, with a key, a click, or from an app, it goes through one door: `app/act.rs`. It gets written down before it
//! happens (`app/log.rs`), so after a crash you know how you got there.
//!
//! What changes something doesn't tell anyone. After everything that happens, `app/tell.rs` compares what each app heard last, and what's
//! on the screen, with what's true now, and tells only what's different.
//!
//! Apps can say anything, also by mistake. Before each new picture on a surface we look first, and then the library does
//! (`app/wayland/surfaces.rs`).
//!
//! `boundaries.rs` checks this with the other tests, for new folders too.

mod app;
mod apps;
#[cfg(test)]
mod boundaries;
mod host;
mod input;
mod layer;
mod mouse;
mod popup;
mod request;
mod screen;
mod shell;
mod surface;
#[cfg(test)]
mod tests;
mod theme;
mod title_bar;
mod window;

use std::process::ExitCode;

fn main() -> ExitCode {
    // The system names us after the file we came from, and an older one of us, that `oblio-session` went back to, has none. This is
    // how `oblio-desktop` finds us.
    let _ = rustix::thread::set_name(c"oblio-compositor");
    apps::allow_more_files();
    let ended = app::run(std::env::args_os().skip(1));
    match ended {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            oblio_say::say!("oblio-compositor: {error}");
            ExitCode::FAILURE
        }
    }
}
