/// Which cursors you see.
#[derive(Clone, Debug, PartialEq)]
pub struct CursorSettings {
    /// The name of its folder.
    pub theme: String,
    pub size: i32,
}

impl Default for CursorSettings {
    fn default() -> Self {
        Self { theme: String::from("default"), size: 24 }
    }
}
