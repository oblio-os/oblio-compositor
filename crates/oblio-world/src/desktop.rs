use crate::Tiles;

/// What a desktop remembers. Its windows know themselves where they float.
#[derive(Debug, Default)]
pub struct Desktop {
    /// Its windows are tiled now, and not floating.
    pub tiled: bool,
    pub tiles: Tiles,
}
