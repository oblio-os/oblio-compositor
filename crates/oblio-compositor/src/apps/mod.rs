//! Opening apps. An app is known by its id everywhere, like "org.kde.konsole": that's the name of its desktop file.

mod desktop_file;
mod open;

pub use open::open;
