//! Menus, tooltips and lists that drop down. An app draws them; we say where they go, and when a menu has to close.
//! They aren't windows: each belongs to a window or to another popup, and has no border or title bar.

mod menu;
mod place;
mod popups;

pub use popups::Popups;
