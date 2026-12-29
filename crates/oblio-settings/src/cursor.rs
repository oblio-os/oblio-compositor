use crate::{Settings, table::Tables};

/// [cursor]: which cursors you see.
#[derive(Clone, Debug, PartialEq)]
pub struct CursorSettings {
    /// The name of its folder.
    pub theme: String,
    pub size: i32,
}

impl CursorSettings {
    pub(crate) fn read(file: &Tables, now: Option<&Self>) -> Self {
        let cursor = file.table("cursor", now);
        Self { theme: cursor.text("theme", |now| &now.theme), size: cursor.number("size", 12..=144, |now| now.size) }
    }
}

impl Default for CursorSettings {
    fn default() -> Self {
        Settings::default().cursor
    }
}
