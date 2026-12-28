use std::collections::BTreeMap;

use super::Tile;
use crate::Place;

/// The windows that take room now, and how small each of them may get. What's empty always takes room.
pub(crate) type Sharers = BTreeMap<u64, (i32, i32)>;

/// Everything it takes to divide the room of a desktop.
pub(crate) struct Sharing {
    pub room: Place,
    /// What stays empty between two tiles.
    pub gap: i32,
    pub windows: Sharers,
    /// Smaller than this is no use to any window.
    pub least: (i32, i32),
}

/// A part of that room.
#[derive(Clone, Copy)]
pub(crate) struct Space<'a> {
    pub room: Place,
    pub gap: i32,
    pub windows: &'a Sharers,
    pub least: (i32, i32),
}

impl Sharing {
    pub fn space(&self) -> Space<'_> {
        Space { room: self.room, gap: self.gap, windows: &self.windows, least: self.least }
    }
}

impl Space<'_> {
    pub fn is_wide(self) -> bool {
        self.room.width >= self.room.height
    }

    pub fn length(self, side_by_side: bool) -> i32 {
        if side_by_side { self.room.width } else { self.room.height }
    }

    /// The space for each of two tiles. Nothing if one of them takes no room: then the other gets all of it.
    ///
    /// The share is what they want. What they get is as near to that as it can be with every window as big as it has to be. This is the
    /// only place where a room gets divided, so nothing you do can make a tile too small while there's room.
    pub fn divided(self, first: &Tile, second: &Tile, side_by_side: bool, share: f64) -> Option<(Self, Self)> {
        let asked = (first.needs(side_by_side, self, true)?, second.needs(side_by_side, self, true)?);
        let (one, other) = self.room.split(side_by_side, share, self.gap);
        let along = |place: Place| if side_by_side { place.width } else { place.height };
        let (wanted, both) = (along(one), along(one) + along(other));
        let gets = if asked.0 + asked.1 <= both {
            wanted.clamp(asked.0, both - asked.1)
        } else {
            // Not everything that the apps ask fits. Then each at least gets what you can still use.
            let least = (first.needs(side_by_side, self, false)?, second.needs(side_by_side, self, false)?);
            if least.0 + least.1 <= both {
                wanted.clamp(least.0, both - least.1)
            } else {
                // Not even that fits, so everyone is just as much too small.
                let (one, other) = (i64::from(least.0), i64::from(least.1));
                (i64::from(both) * one / (one + other).max(1)) as i32
            }
        };
        let (one, other) =
            if gets == wanted { (one, other) } else { self.room.cut(side_by_side, gets, both - gets, self.gap) };
        Some((Self { room: one, ..self }, Self { room: other, ..self }))
    }
}

impl Tile {
    /// How wide or tall this tile has to be, so that no window in it is too small: for what their apps ask, or only to be of any use.
    /// Nothing if it takes no room.
    pub(super) fn needs(&self, sideways: bool, space: Space, all_they_ask: bool) -> Option<i32> {
        match self {
            Self::Empty => Some(0),
            Self::Window(id) => {
                let asked = space.windows.get(id)?;
                let (width, height) = if all_they_ask { asked } else { &space.least };
                Some(if sideways { *width } else { *height })
            }
            Self::Pair { side_by_side, both, .. } => {
                match both.each_ref().map(|tile| tile.needs(sideways, space, all_they_ask)) {
                    [Some(first), Some(second)] if *side_by_side == sideways => Some(first + space.gap + second),
                    [first, second] => first.max(second),
                }
            }
        }
    }
}
