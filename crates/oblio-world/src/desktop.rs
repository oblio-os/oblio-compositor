use serde::{Deserialize, Serialize};

use crate::tiles::Tiles;

/// Which desktop: 1, 2, 3... Windows have numbers too, and like this you can't mix them up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct DesktopNumber(pub u64);

/// What a desktop remembers. Its windows know themselves if they're tiled, and where they float.
#[derive(Default, Serialize, Deserialize)]
pub(crate) struct Desktop {
    /// New windows come in tiled, and not floating.
    pub tiles_new_windows: bool,
    pub tiles: Tiles,
}
