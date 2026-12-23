use crate::tiles::Tiles;

/// What a desktop remembers. Its windows know themselves if they're tiled, and where they float.
#[derive(Default)]
pub(crate) struct Desktop {
    /// New windows come in tiled, and not floating.
    pub tiles_new_windows: bool,
    pub tiles: Tiles,
}
