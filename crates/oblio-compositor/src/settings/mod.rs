//! ~/.config/oblio/desktop-settings.toml: reading it, watching it for changes, and writing in it without touching what's yours.

mod color;
mod cursor;
mod default_apps;
mod file;
mod settings;
mod table;
#[cfg(test)]
mod tests;
mod title_bar;
mod watch;

pub use cursor::CursorSettings;
pub use default_apps::{DefaultApp, DefaultApps};
pub use file::{bring_up_to_date, read, save_app_title_bar, save_title_bars};
pub use settings::{Settings, WindowSettings};
pub use title_bar::{ButtonSide, TitleBarSettings};
pub use watch::{News, watch};
