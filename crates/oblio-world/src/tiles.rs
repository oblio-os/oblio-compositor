use std::{collections::BTreeMap, mem};

use serde::{Deserialize, Serialize};

use crate::{Edges, Place, Side};

/// How the tiled windows of a desktop divide the room between them. A window keeps its tile while it takes no room, like when
/// it's minimised. So it comes back to the same spot.
#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct Tiles {
    all: Option<Tile>,
    /// The windows in it, the one that has been a tile the longest first.
    order: Vec<u64>,
    /// How many times a tile was turned or taken out.
    rearranged: u32,
}

#[derive(Debug, Serialize, Deserialize)]
enum Tile {
    Window(u64),
    /// Two tiles next to each other, or one above the other. That only changes when you turn them.
    Pair {
        side_by_side: bool,
        /// How much of the room is for the first one: 0.5 is half.
        share: f64,
        both: Box<[Tile; 2]>,
    },
}

/// How small each window may get.
type Smallest = BTreeMap<u64, (i32, i32)>;

/// What there is to divide.
#[derive(Clone, Copy)]
pub(crate) struct Space<'a> {
    pub room: Place,
    /// What stays empty between two tiles.
    pub gap: i32,
    /// The windows that take room now.
    pub windows: &'a [u64],
}

/// Where one edge of a window's tile should go.
#[derive(Clone, Copy)]
pub(crate) struct Pull {
    pub window: u64,
    /// The left or right edge. Otherwise it's the top or bottom.
    pub sideways: bool,
    /// The right or bottom edge. Otherwise it's the left or top.
    pub far: bool,
    pub to: i32,
}

impl Tiles {
    /// Give a window half of the tile next to it, or of everything: the first half is the left or upper one. One that has a tile
    /// keeps that.
    pub fn add(&mut self, id: u64, next_to: Option<u64>, side_by_side: bool, first: bool) {
        let Some(all) = &mut self.all else {
            self.all = Some(Tile::Window(id));
            self.order.push(id);
            return;
        };
        if all.has(&[id]) {
            return;
        }
        let tile = match next_to {
            Some(other) if all.has(&[other]) => all.find(other),
            _ => Some(all),
        };
        if let Some(tile) = tile {
            let old = mem::replace(tile, Tile::Window(id));
            let new = Tile::Window(id);
            let both = Box::new(if first { [new, old] } else { [old, new] });
            *tile = Tile::Pair { side_by_side, share: 0.5, both };
            self.order.push(id);
        }
    }

    /// A window is gone. The tile next to it gets its room.
    pub fn remove(&mut self, id: u64) {
        if self.order.contains(&id) {
            self.order.retain(|other| *other != id);
            self.all = self.all.take().and_then(|all| all.without(id));
            self.rearranged += 1;
        }
    }

    /// Turn the pair that a window is in: next to each other becomes one above the other, or back. The shares stay.
    pub fn turn(&mut self, id: u64, windows: &[u64]) {
        if self.all.as_mut().is_some_and(|all| all.turn(id, windows)) {
            self.rearranged += 1;
        }
    }

    /// Another number means that a line between the same windows can be another line now.
    pub fn rearranged(&self) -> u32 {
        self.rearranged
    }

    pub fn oldest_first(&self) -> impl Iterator<Item = u64> {
        self.order.iter().copied()
    }

    /// The window that this one shares a tile with, and on which side of it that is. Nothing if that's a group.
    pub fn partner(&self, id: u64, windows: &[u64]) -> Option<(u64, Side)> {
        self.all.as_ref()?.partner(id, windows)
    }

    pub fn place(&self, id: u64, space: Space) -> Option<Place> {
        self.all.as_ref()?.place(id, space)
    }

    /// The edges of a window's tile with another tile behind them. Only those can be pulled.
    pub fn shared_edges(&self, id: u64, windows: &[u64]) -> Edges {
        self.all.as_ref().and_then(|all| all.shared_edges(id, windows)).unwrap_or_default()
    }

    /// Move the line between two tiles. What's on one side of it grows, and the other side shrinks, but no window gets smaller
    /// than its smallest size.
    pub fn pull(&mut self, pull: Pull, space: Space, smallest: &Smallest) {
        if let Some(all) = &mut self.all {
            all.pull(pull, space, smallest);
        }
    }
}

impl Tile {
    /// Is one of these windows in it?
    fn has(&self, windows: &[u64]) -> bool {
        match self {
            Self::Window(id) => windows.contains(id),
            Self::Pair { both, .. } => both.iter().any(|tile| tile.has(windows)),
        }
    }

    fn find(&mut self, id: u64) -> Option<&mut Self> {
        match self {
            Self::Window(here) if *here == id => Some(self),
            Self::Window(_) => None,
            Self::Pair { both, .. } => both.iter_mut().find_map(|tile| tile.find(id)),
        }
    }

    fn without(self, id: u64) -> Option<Self> {
        match self {
            Self::Window(here) => (here != id).then_some(self),
            Self::Pair { side_by_side, share, both } => {
                let [first, second] = *both;
                match (first.without(id), second.without(id)) {
                    (Some(first), Some(second)) => {
                        Some(Self::Pair { side_by_side, share, both: Box::new([first, second]) })
                    }
                    (first, second) => first.or(second),
                }
            }
        }
    }

    fn place(&self, id: u64, space: Space) -> Option<Place> {
        match self {
            Self::Window(here) => (*here == id).then_some(space.room),
            Self::Pair { side_by_side, share, both } => {
                let [first, second] = &**both;
                let (one, other) = space.divided(first, second, *side_by_side, *share).unwrap_or((space, space));
                first.place(id, one).or_else(|| second.place(id, other))
            }
        }
    }

    fn shared_edges(&self, id: u64, windows: &[u64]) -> Option<Edges> {
        let Self::Pair { side_by_side, both, .. } = self else {
            return self.has(&[id]).then(Edges::default);
        };
        let [first, second] = &**both;
        let (tile, other) = if first.has(&[id]) { (first, second) } else { (second, first) };
        let mut edges = tile.shared_edges(id, windows)?;
        if other.has(windows) {
            match (*side_by_side, first.has(&[id])) {
                (true, true) => edges.right = true,
                (true, false) => edges.left = true,
                (false, true) => edges.bottom = true,
                (false, false) => edges.top = true,
            }
        }
        Some(edges)
    }

    fn partner(&self, id: u64, windows: &[u64]) -> Option<(u64, Side)> {
        let Self::Pair { side_by_side, both, .. } = self else { return None };
        let [first, second] = &**both;
        let (tile, other, side) = match (first.has(&[id]), side_by_side) {
            (true, true) => (first, second, Side::Right),
            (true, false) => (first, second, Side::Bottom),
            (false, true) => (second, first, Side::Left),
            (false, false) => (second, first, Side::Top),
        };
        // The smallest pair that you see counts, like for turning.
        let alone = !windows.iter().any(|window| *window != id && tile.has(&[*window]));
        if !alone || !other.has(windows) {
            return tile.partner(id, windows);
        }
        let mut others = windows.iter().filter(|window| other.has(&[**window]));
        others.next().filter(|_| others.next().is_none()).map(|other| (*other, side))
    }

    /// Returns whether the pair was in here. It's the smallest one that you see: next to a minimised window, nothing would turn.
    fn turn(&mut self, id: u64, windows: &[u64]) -> bool {
        let Self::Pair { side_by_side, both, .. } = self else { return false };
        let [first, second] = &mut **both;
        let (tile, other) = if first.has(&[id]) { (first, second) } else { (second, first) };
        if tile.turn(id, windows) {
            return true;
        }
        let found = tile.has(&[id]) && other.has(windows);
        *side_by_side ^= found;
        found
    }

    /// Returns whether the line was in here. The one nearest to the window counts, so we look in the smallest tiles first.
    fn pull(&mut self, pull: Pull, space: Space, smallest: &Smallest) -> bool {
        let Self::Pair { side_by_side, share, both } = self else { return false };
        let [first, second] = &mut **both;
        let divided = space.divided(first, second, *side_by_side, *share);
        let (one, other) = divided.unwrap_or((space, space));
        let in_first = first.has(&[pull.window]);
        let (tile, its_space) = if in_first { (&mut *first, one) } else { (&mut *second, other) };
        if tile.pull(pull, its_space, smallest) {
            return true;
        }
        if divided.is_none() || *side_by_side != pull.sideways || in_first != pull.far {
            return false;
        }
        let along = |place: Place| if pull.sideways { (place.x, place.width) } else { (place.y, place.height) };
        let ((start, _), (_, now), (_, rest)) = (along(space.room), along(one.room), along(other.room));
        // One that's too small already doesn't have to grow, but it doesn't shrink either.
        let least = first.needs(pull.sideways, space, smallest).min(now);
        let most = now + rest - second.needs(pull.sideways, space, smallest).min(rest);
        let wanted = if pull.far { pull.to - start } else { pull.to - start - space.gap };
        if now + rest > 0 {
            *share = f64::from(wanted.clamp(least, most)) / f64::from(now + rest);
        }
        true
    }

    /// How wide or tall this tile has to be, so that no window in it is too small.
    fn needs(&self, sideways: bool, space: Space, smallest: &Smallest) -> i32 {
        match self {
            Self::Window(id) if !space.windows.contains(id) => 0,
            Self::Window(id) => {
                let (width, height) = smallest.get(id).copied().unwrap_or_default();
                if sideways { width } else { height }
            }
            Self::Pair { side_by_side, share, both } => {
                let [first, second] = both.each_ref().map(|tile| tile.needs(sideways, space, smallest));
                if *side_by_side != sideways || !both.iter().all(|tile| tile.has(space.windows)) {
                    return first.max(second);
                }
                // They keep their shares when the whole tile gets smaller.
                let whole = (f64::from(first) / share).max(f64::from(second) / (1.0 - share));
                (whole.ceil() as i32).saturating_add(space.gap)
            }
        }
    }
}

impl Space<'_> {
    /// The space for each of two tiles. Nothing if one of them takes no room: then the other gets all of it.
    fn divided(self, first: &Tile, second: &Tile, side_by_side: bool, share: f64) -> Option<(Self, Self)> {
        if !first.has(self.windows) || !second.has(self.windows) {
            return None;
        }
        let (one, other) = self.room.split(side_by_side, share, self.gap);
        Some((Self { room: one, ..self }, Self { room: other, ..self }))
    }
}
