//! ~/.config/oblio/desktop-settings.toml: finding it, reading it, watching it for changes, and writing in it without touching what's yours.
//!
//! The compositor and the shell both read their settings with this, so there's one place that knows the file. It gives plain values, and
//! doesn't know what a window, a menu or a key is.
//!
//! A new setting is a line with its explanation in `default.toml`, a field, and the line that reads it, next to that field. Its default is only
//! in `default.toml`. The tests go through that file by themselves, so they find a setting that nobody reads.

mod arrangement;
mod color;
mod cursor;
mod default_apps;
mod file;
mod general;
mod mistakes;
mod panels;
mod settings;
mod shortcuts;
mod table;
mod text;
mod theme;
mod title_bar;
mod touchpad;
mod watch;
mod windows;

pub use arrangement::Arrangement;
pub use color::Color;
pub use cursor::CursorSettings;
pub use default_apps::{DefaultApp, DefaultApps};
pub use file::SettingsFile;
pub use general::GeneralSettings;
pub use mistakes::Mistake;
pub use panels::{Edge, MenuSettings, PanelSettings};
pub use settings::Settings;
pub use shortcuts::{ShortcutSettings, Written};
pub use text::{DEFAULT, with_missing_settings, with_title_bar};
pub use theme::Theme;
pub use title_bar::{ButtonSide, TitleBarSettings};
pub use touchpad::TouchpadSettings;
pub use watch::News;
pub use windows::WindowSettings;
