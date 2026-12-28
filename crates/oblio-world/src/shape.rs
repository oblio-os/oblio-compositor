/// What kind of place a window has.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Shape {
    /// It doesn't: it has its own place and size.
    #[default]
    Normal,
    /// It shares the room with the other tiled windows.
    Tiled,
    /// All the room of the tiled windows together, over them.
    Maximised,
    /// The whole screen, over the panels too, and only the app.
    Fullscreen,
}

impl Shape {
    /// How far back it is: a fullscreen window is in front, and tiles are behind everything.
    pub(crate) fn depth(self) -> u8 {
        match self {
            Self::Fullscreen => 0,
            Self::Normal => 1,
            Self::Maximised => 2,
            Self::Tiled => 3,
        }
    }

    /// Does it hide what's behind it? A maximised window does too: that's only tiles, and it has exactly their space.
    pub(crate) fn covers(self) -> bool {
        matches!(self, Self::Maximised | Self::Fullscreen)
    }

    /// Only then a window follows its app, which may round its size. In any other shape its place is what it is, and the app's
    /// picture has to fit.
    pub fn has_its_own_size(self) -> bool {
        self == Self::Normal
    }
}
