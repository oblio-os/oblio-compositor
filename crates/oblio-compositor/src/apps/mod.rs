//! Opening apps. An app is known by its id everywhere, like "org.kde.konsole": that's the name of its desktop file.

mod desktop_file;
mod files;
mod open;

pub use files::allow_more as allow_more_files;
pub use open::open;
