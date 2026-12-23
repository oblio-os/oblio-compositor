/// Some edges of something: the ones of a window you pull, or the ones of the screen a panel sticks to. Two next to each other are
/// a corner.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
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
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Side {
    Left,
    Right,
    Top,
    Bottom,
}
