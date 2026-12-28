use std::mem;

use serde::{Deserialize, Serialize};

use super::{Pull, Sharers, Space, Tile};
use crate::{Edges, Place, Side, landing::Part};

/// How the tiled windows of a desktop divide the room between them. Some of it can be empty: then you see the desktop there. A window keeps
/// its tile while it takes no room, like when it's minimised. So it comes back to the same spot.
///
/// A window is tiled when it's in here. That's written nowhere else.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Tiles {
    all: Option<Tile>,
    /// Which one was there first. One that you move, came last. The tree says who is in it, and this only in what order.
    came: Vec<u64>,
}

/// A tile sticks to the edge of the screen for this many pixels. So you don't cut off a strip by accident, and it's easy to put back.
const STICKS: i32 = 30;

/// The share of the first one, when they're this long.
pub(super) fn share_of(first: i32, second: i32) -> f64 {
    f64::from(first) / f64::from((first + second).max(1))
}

impl Tiles {
    pub const NONE: Self = Self { all: None, came: Vec::new() };

    pub fn from_before(all: Option<Tile>, came: Vec<u64>) -> Self {
        Self { all, came }
    }

    /// The tree, and the order in which they came.
    pub fn into_parts(self) -> (Option<Tile>, Vec<u64>) {
        (self.all, self.came)
    }

    /// Give a window half of the tile next to it, or of everything: the first half is the left or upper one. One that has a tile
    /// keeps that.
    pub fn add(&mut self, id: u64, next_to: Option<u64>, side_by_side: bool, first: bool) {
        let Some(all) = &mut self.all else {
            self.all = Some(Tile::Window(id));
            return;
        };
        if all.has(id) {
            return;
        }
        let tile = match next_to {
            Some(other) if all.has(other) => all.find(other),
            _ => Some(all),
        };
        if let Some(tile) = tile {
            let old = mem::replace(tile, Tile::Window(id));
            let new = Tile::Window(id);
            let both = Box::new(if first { [new, old] } else { [old, new] });
            *tile = Tile::Pair { side_by_side, share: 0.5, both };
        }
    }

    /// A window is gone. The tile next to it gets its room.
    pub fn remove(&mut self, id: u64) {
        self.all = self.all.take().and_then(|all| all.without(id));
        self.came.retain(|other| *other != id);
    }

    /// A window is gone, and its place stays empty.
    pub fn vacate(&mut self, id: u64) {
        if let Some(tile) = self.all.as_mut().and_then(|all| all.find(id)) {
            *tile = Tile::Empty;
            self.came.retain(|other| *other != id);
        }
    }

    /// The empty places, from left to right and from top to bottom.
    pub fn empty(&self, space: Space) -> Vec<Place> {
        let mut places = Vec::new();
        self.all.iter().for_each(|all| all.empty(space, &mut places));
        places
    }

    /// Put a window in one of the empty places: the first one is 0.
    pub fn fill(&mut self, id: u64, mut which: usize) {
        if let Some(tile) = self.all.as_mut().and_then(|all| all.find_empty(&mut which)) {
            *tile = Tile::Window(id);
        }
    }

    /// Put a window without a tile exactly here. Returns whether it could.
    pub fn put_at(&mut self, id: u64, place: Place, space: Space) -> bool {
        let mut all = self.all.clone().map_or(Tile::Empty, |all| all.tidy(space));
        let could = !all.has(id) && all.put_at(id, place, space);
        if could {
            self.all = Some(all);
        }
        could
    }

    /// Put a window without a tile in this part of the room, and everything else in what's left.
    pub fn make_room(&mut self, id: u64, part: Part, space: Space) {
        self.all = Some(self.all.take().unwrap_or(Tile::Empty).with_part_for(id, part, space));
    }

    /// A window and the one it shares a tile with trade places, with their sizes.
    pub fn trade_places(&mut self, id: u64, windows: &Sharers) {
        self.all.iter_mut().for_each(|all| _ = all.trade_places(id, windows));
    }

    /// What has to be true of tiles after every change: empty places that touch are one, none is too small for any window, and without any
    /// window there's nothing to divide. While you're still busy, a small one can grow, and
    /// there can be only empty places: then the only window is in your hand.
    pub fn clean(&mut self, space: Space, is_busy: bool) {
        self.tidy(space);
        self.close_small(space, if is_busy { (STICKS, STICKS) } else { space.least });
        self.tidy(space);
        self.all = self.all.take().filter(|all| is_busy || all.has_a_window());
        self.came = self.windows();
    }

    fn tidy(&mut self, space: Space) {
        self.all = self.all.take().map(|all| all.tidy(space));
    }

    /// Give everything that's empty to the tiles next to it.
    pub fn close_empty(&mut self) {
        self.all = self.all.take().and_then(Tile::without_empty);
    }

    /// The same for the empty places that are less wide than this, or less tall: whichever way they were cut off.
    fn close_small(&mut self, space: Space, smallest: (i32, i32)) {
        self.all = self.all.take().map(|all| all.without_small(space, smallest));
    }

    /// Is it empty next to this window, on the side of what it shares with?
    pub fn is_next_to_empty(&self, id: u64, space: Space) -> bool {
        self.all.as_ref().and_then(|all| all.is_next_to_empty(id, space)).unwrap_or(false)
    }

    /// Turn the pair that a window is in: next to each other becomes one above the other, or back. The shares stay.
    pub fn turn(&mut self, id: u64, windows: &Sharers) {
        self.all.iter_mut().for_each(|all| _ = all.turn(id, windows));
    }

    /// The window that this one shares a tile with, and on which side of it that is. Nothing if that's a group.
    pub fn partner(&self, id: u64, windows: &Sharers) -> Option<(u64, Side)> {
        self.all.as_ref()?.partner(id, windows)
    }

    /// Where each window is that takes room.
    pub fn places(&self, space: Space) -> Vec<(u64, Place)> {
        let mut places = Vec::new();
        self.all.iter().for_each(|all| all.places(space, &mut places));
        places
    }

    /// Every window that has a tile.
    pub fn in_no_order(&self) -> Vec<u64> {
        let mut windows = Vec::new();
        self.all.iter().for_each(|all| all.windows(&mut windows));
        windows
    }

    /// The same, the one that came first at the start.
    pub fn windows(&self) -> Vec<u64> {
        let mut windows = self.in_no_order();
        // One that has only just come isn't in the order yet.
        windows.sort_by_key(|id| self.came.iter().position(|other| other == id).unwrap_or(usize::MAX));
        windows
    }

    pub fn has(&self, id: u64) -> bool {
        self.all.as_ref().is_some_and(|all| all.has(id))
    }

    pub fn place(&self, id: u64, space: Space) -> Option<Place> {
        self.all.as_ref()?.place(id, space)
    }

    /// The edges of a window's tile that are a line: there's another tile behind them, or an empty place. The others are at the edge
    /// of everything.
    pub fn lines(&self, id: u64, windows: &Sharers) -> Edges {
        self.all.as_ref().and_then(|all| all.lines(id, windows)).unwrap_or_default()
    }

    /// Move the line between two tiles. What's on one side of it grows, and the other side shrinks, but no window gets smaller
    /// than its smallest size. At the edge of everything there's no line yet. Pull that far enough inwards, and what you leave is
    /// empty. Pull it back, and it's gone.
    pub fn pull(&mut self, pull: Pull, space: Space) {
        let Some(all) = &mut self.all else { return };
        if !all.pull(pull, space)
            && let Some(place) = all.place(pull.window, space)
            && pull.inwards(place) >= STICKS + space.gap
            && let Some(tile) = all.find(pull.window)
        {
            let (window, share) = (Tile::Window(pull.window), if pull.far { 1.0 } else { 0.0 });
            let both = Box::new(if pull.far { [window, Tile::Empty] } else { [Tile::Empty, window] });
            *tile = Tile::Pair { side_by_side: pull.sideways, share, both };
            all.pull(pull, space);
        }
    }
}
