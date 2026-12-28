use serde::{Deserialize, Serialize};

/// Some edges of something: the ones of a window you pull, or the ones of the screen a panel sticks to. Two next to each other are
/// a corner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Edges {
    pub left: bool,
    pub right: bool,
    pub top: bool,
    pub bottom: bool,
}

impl Edges {
    pub const ALL: Self = Self { left: true, right: true, top: true, bottom: true };

    /// The ones that are in both. Nothing if there are none.
    pub fn and(self, other: Self) -> Option<Self> {
        let both = Self {
            left: self.left && other.left,
            right: self.right && other.right,
            top: self.top && other.top,
            bottom: self.bottom && other.bottom,
        };
        (both != Self::default()).then_some(both)
    }
}

/// One side of something.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

impl Side {
    /// Left or right, and not up or down.
    pub fn is_sideways(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }

    pub fn opposite(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
            Self::Top => Self::Bottom,
            Self::Bottom => Self::Top,
        }
    }
}
