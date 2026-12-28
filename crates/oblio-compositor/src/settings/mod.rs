//! ~/.config/oblio/desktop-settings.toml: reading it, watching it for changes, and writing in it without touching what's yours.

mod color;
mod cursor;
mod default_apps;
mod file;
mod general;
mod mistakes;
mod settings;
mod shortcuts;
mod table;
#[cfg(test)]
mod tests;
mod title_bar;
mod touchpad;
mod watch;

pub use cursor::CursorSettings;
pub use default_apps::{DefaultApp, DefaultApps};
pub use file::{bring_up_to_date, read, save_app_title_bar, save_title_bars};
pub use general::GeneralSettings;
pub use mistakes::{Mistake, Mistakes};
pub use settings::Settings;
pub use shortcuts::{ShortcutSettings, Written};
pub use title_bar::{ButtonSide, TitleBarSettings};
pub use touchpad::TouchpadSettings;
pub use watch::{News, watch};
