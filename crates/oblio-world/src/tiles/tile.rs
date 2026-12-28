use serde::{Deserialize, Serialize};

use super::{Sharers, Space};
use crate::{Edges, Place, Side};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) enum Tile {
    Window(u64),
    /// Nothing is here. The next new window is.
    Empty,
    /// Two tiles next to each other, or one above the other. That only changes when you turn them.
    Pair {
        side_by_side: bool,
        /// How much of the room is for the first one: 0.5 is half.
        share: f64,
        both: Box<[Tile; 2]>,
    },
}

impl Tile {
    pub fn has(&self, id: u64) -> bool {
        match self {
            Self::Window(here) => *here == id,
            Self::Empty => false,
            Self::Pair { both, .. } => both.iter().any(|tile| tile.has(id)),
        }
    }

    /// Is there a window here that takes room?
    pub(super) fn has_any(&self, windows: &Sharers) -> bool {
        match self {
            Self::Window(id) => windows.contains_key(id),
            Self::Empty => false,
            Self::Pair { both, .. } => both.iter().any(|tile| tile.has_any(windows)),
        }
    }

    /// All windows in it, also the ones that take no room.
    pub(super) fn windows(&self, found: &mut Vec<u64>) {
        match self {
            Self::Window(id) => found.push(*id),
            Self::Empty => {}
            Self::Pair { both, .. } => both.iter().for_each(|tile| tile.windows(found)),
        }
    }

    /// Is there something here that needs a place? An empty one does too: it was left empty.
    pub(super) fn takes_room(&self, windows: &Sharers) -> bool {
        match self {
            Self::Window(id) => windows.contains_key(id),
            Self::Empty => true,
            Self::Pair { both, .. } => both.iter().any(|tile| tile.takes_room(windows)),
        }
    }

    pub(super) fn find(&mut self, id: u64) -> Option<&mut Self> {
        match self {
            Self::Window(here) if *here == id => Some(self),
            Self::Window(_) | Self::Empty => None,
            Self::Pair { both, .. } => both.iter_mut().find_map(|tile| tile.find(id)),
        }
    }

    /// The empty place after this many others.
    pub(super) fn find_empty(&mut self, skip: &mut usize) -> Option<&mut Self> {
        match self {
            Self::Window(_) => None,
            Self::Empty if *skip == 0 => Some(self),
            Self::Empty => {
                *skip -= 1;
                None
            }
            Self::Pair { both, .. } => both.iter_mut().find_map(|tile| tile.find_empty(skip)),
        }
    }

    pub(super) fn empty(&self, space: Space, places: &mut Vec<Place>) {
        match self {
            Self::Window(_) => {}
            Self::Empty => places.push(space.room),
            Self::Pair { side_by_side, share, both } => {
                let [first, second] = &**both;
                let (one, other) = space.divided(first, second, *side_by_side, *share).unwrap_or((space, space));
                first.empty(one, places);
                second.empty(other, places);
            }
        }
    }

    /// Do this to both tiles of a pair. When one of them is gone, the other one gets everything.
    pub(super) fn each(self, change: impl Fn(Self) -> Option<Self>) -> Option<Self> {
        let Self::Pair { side_by_side, share, both } = self else { return Some(self) };
        match both.map(change) {
            [Some(first), Some(second)] => Some(Self::Pair { side_by_side, share, both: Box::new([first, second]) }),
            [first, second] => first.or(second),
        }
    }

    pub(super) fn has_empty(&self) -> bool {
        match self {
            Self::Window(_) => false,
            Self::Empty => true,
            Self::Pair { both, .. } => both.iter().any(Self::has_empty),
        }
    }

    pub(super) fn without_empty(self) -> Option<Self> {
        if matches!(self, Self::Empty) { None } else { self.each(Self::without_empty) }
    }

    pub(super) fn without(self, id: u64) -> Option<Self> {
        match self {
            Self::Window(here) => (here != id).then_some(self),
            _ => self.each(|tile| tile.without(id)),
        }
    }

    pub(super) fn place(&self, id: u64, space: Space) -> Option<Place> {
        match self {
            Self::Window(here) => (*here == id).then_some(space.room),
            Self::Empty => None,
            Self::Pair { side_by_side, share, both } => {
                let [first, second] = &**both;
                let (one, other) = space.divided(first, second, *side_by_side, *share).unwrap_or((space, space));
                first.place(id, one).or_else(|| second.place(id, other))
            }
        }
    }

    pub(super) fn places(&self, space: Space, places: &mut Vec<(u64, Place)>) {
        match self {
            Self::Window(id) if space.windows.contains_key(id) => places.push((*id, space.room)),
            Self::Window(_) | Self::Empty => {}
            Self::Pair { side_by_side, share, both } => {
                let [first, second] = &**both;
                let (one, other) = space.divided(first, second, *side_by_side, *share).unwrap_or((space, space));
                first.places(one, places);
                second.places(other, places);
            }
        }
    }

    pub(super) fn lines(&self, id: u64, windows: &Sharers) -> Option<Edges> {
        let Self::Pair { side_by_side, both, .. } = self else {
            return self.has(id).then(Edges::default);
        };
        let [first, second] = &**both;
        let (tile, other) = if first.has(id) { (first, second) } else { (second, first) };
        let mut edges = tile.lines(id, windows)?;
        if other.takes_room(windows) {
            match (*side_by_side, first.has(id)) {
                (true, true) => edges.right = true,
                (true, false) => edges.left = true,
                (false, true) => edges.bottom = true,
                (false, false) => edges.top = true,
            }
        }
        Some(edges)
    }

    pub(super) fn partner(&self, id: u64, windows: &Sharers) -> Option<(u64, Side)> {
        let Self::Pair { side_by_side, both, .. } = self else { return None };
        let [first, second] = &**both;
        let (tile, other, side) = match (first.has(id), side_by_side) {
            (true, true) => (first, second, Side::Right),
            (true, false) => (first, second, Side::Bottom),
            (false, true) => (second, first, Side::Left),
            (false, false) => (second, first, Side::Top),
        };
        // The smallest pair that you see counts, like for turning.
        let alone = !windows.keys().any(|window| *window != id && tile.has(*window));
        if !alone || !other.has_any(windows) {
            return tile.partner(id, windows);
        }
        let mut others = windows.keys().filter(|window| other.has(**window));
        others.next().filter(|_| others.next().is_none()).map(|other| (*other, side))
    }

    /// Returns whether the pair was in here. It's the smallest one with another window in it.
    pub(super) fn trade_places(&mut self, id: u64, windows: &Sharers) -> bool {
        let Self::Pair { share, both, .. } = self else { return false };
        let (tile, other) = if both[0].has(id) { (0, 1) } else { (1, 0) };
        if both[tile].trade_places(id, windows) {
            return true;
        }
        let found = both[tile].has(id) && both[other].has_any(windows);
        if found {
            both.swap(0, 1);
            *share = 1.0 - *share;
        }
        found
    }

    /// Returns whether the pair was in here. It's the smallest one that you see: next to a minimised window, nothing would turn.
    pub(super) fn turn(&mut self, id: u64, windows: &Sharers) -> bool {
        let Self::Pair { side_by_side, both, .. } = self else { return false };
        let [first, second] = &mut **both;
        let (tile, other) = if first.has(id) { (first, second) } else { (second, first) };
        if tile.turn(id, windows) {
            return true;
        }
        let found = tile.has(id) && other.takes_room(windows);
        *side_by_side ^= found;
        found
    }
}
