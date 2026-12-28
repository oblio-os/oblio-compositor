use crate::{Edges, Place, Shape, state::State, tiles::Sharing};

/// Where a window can go.
pub(crate) enum Room {
    /// The tile of this window, to share.
    Tile(u64, Place),
    /// An empty place. This is its number.
    Empty(usize),
}

// Where a tile goes when a window arrives, and what happens to its place when it leaves.
impl State {
    /// A new window goes where it's empty: where the mouse is, or else in the biggest empty place. Without one, it shares a tile
    /// with the window in use. If that one floats, it's the tile that the mouse is on or nearest to. Then the mouse says which half
    /// it gets.
    pub(crate) fn tile_new_window(&mut self, id: u64, mouse: (i32, i32)) {
        if self.fill_empty(id, Some(mouse)) {
            return;
        }
        let in_use = self.last_used().filter(|other| self.is_tiled(*other));
        match in_use.and_then(|other| Some((other, self.tile(other)?))) {
            Some(tile) => self.share_tile(id, tile, mouse),
            None => self.tile_at(id, mouse),
        }
    }

    /// A window that comes from another desktop, where the mouse says nothing. It also goes where it's empty first. Otherwise it gets
    /// the second half of the tile used last here.
    pub(crate) fn tile_after_last_used(&mut self, id: u64) {
        if self.fill_empty(id, None) {
            return;
        }
        let here = self.desktop_of(id);
        let is_tile_here = |other: &u64| {
            *other != id && self.desktop_of(*other) == here && self.is_tiled(*other) && !self.is_minimised(*other)
        };
        let other = self.used.last_first().find(is_tile_here);
        match other.and_then(|other| Some((other, self.tile(other)?))) {
            Some((other, tile)) => self.put_tile(id, Some(other), tile.width >= tile.height, false),
            None => self.put_tile(id, None, true, false),
        }
    }

    /// The window goes to the tile or the empty place that this spot is on or nearest to. A tile it shares, and it gets the half
    /// where the spot is. An empty place it fills. Exactly between two tiles, it's the one that was there first.
    pub(crate) fn tile_at(&mut self, id: u64, spot: (i32, i32)) {
        match self.nearest_room(id, spot) {
            Some((Room::Tile(other, tile), _)) => self.share_tile(id, (other, tile), spot),
            Some((Room::Empty(which), _)) => self.put_in_empty(id, which),
            None => self.put_tile(id, None, true, false),
        }
    }

    /// What this spot is on or nearest to, and how far that is.
    pub(crate) fn nearest_room(&self, id: u64, spot: (i32, i32)) -> Option<(Room, i64)> {
        let others = self.tiles_of(id).into_iter().flat_map(|tiles| tiles.windows());
        let others = others.filter(|other| *other != id && !self.is_minimised(*other));
        let tiles = others.filter_map(|other| self.tile(other).map(|tile| (Room::Tile(other, tile), tile)));
        let empty = self.empty_around(id).into_iter().enumerate().map(|(which, place)| (Room::Empty(which), place));
        let reach = self.reach();
        let rooms = tiles.chain(empty).map(|(room, place)| (room, place.inside(-reach).distance(spot)));
        rooms.min_by_key(|(_, distance)| *distance)
    }

    /// The empty places on the desktop of this window.
    pub(crate) fn empty_around(&self, id: u64) -> Vec<Place> {
        let empty = |sharing: Sharing| Some(self.tiles_of(id)?.empty(sharing.space()));
        self.sharing_with(id).and_then(empty).unwrap_or_default()
    }

    /// Put a window where it's empty: here, or else where there's most room. Returns whether there was such a place.
    fn fill_empty(&mut self, id: u64, here: Option<(i32, i32)>) -> bool {
        let empty = self.empty_around(id);
        let under = here.and_then(|(x, y)| empty.iter().position(|place| place.contains(x, y)));
        // Of the same size, the first.
        let size = |which: &usize| i64::from(empty[*which].width) * i64::from(empty[*which].height);
        let which = under.or_else(|| (0..empty.len()).rev().max_by_key(size));
        which.into_iter().for_each(|which| self.put_in_empty(id, which));
        which.is_some()
    }

    fn put_in_empty(&mut self, id: u64, which: usize) {
        self.tiles_of_mut(id).into_iter().for_each(|tiles| tiles.fill(id, which));
        self.window_mut(id).into_iter().for_each(|window| window.was_empty = true);
    }

    /// Cut a tile in two along its longer side.
    fn share_tile(&mut self, id: u64, (other, tile): (u64, Place), spot: (i32, i32)) {
        let (side_by_side, middle) = (tile.width >= tile.height, tile.middle());
        // Rounding can put a spot that's exactly in the middle one pixel before it.
        let first = if side_by_side { spot.0 + 1 < middle.0 } else { spot.1 + 1 < middle.1 };
        self.put_tile(id, Some(other), side_by_side, first);
    }

    fn put_tile(&mut self, id: u64, other: Option<u64>, side_by_side: bool, first: bool) {
        self.tiles_of_mut(id).into_iter().for_each(|tiles| tiles.add(id, other, side_by_side, first));
        self.window_mut(id).into_iter().for_each(|window| window.was_empty = false);
    }

    /// The window leaves the tiles for good: it closes, floats from now on, or goes to another desktop. The place of a big one stays
    /// empty, so that what you made of the screen stays too. A small one would only leave a hole, so the others fill that, unless it's empty next to it already. After the
    /// last tile that you see, nothing stays empty: you start again with the whole screen.
    pub(crate) fn untile(&mut self, id: u64) {
        if !self.is_tiled(id) {
            return;
        }
        let has_its_room = self.has_its_room(id) && !self.is_minimised(id);
        let last = has_its_room && self.sharing_with(id).is_some_and(|sharing| sharing.windows.len() == 1);
        self.leave_place(id, has_its_room && !last && (self.is_big(id) || self.is_next_to_empty(id)));
        if last {
            self.tiles_of_mut(id).into_iter().for_each(|tiles| tiles.close_empty());
        }
    }

    /// You lift a tile, or it moves. The others fill its place, whatever its size: it lands between them again. But what's next to
    /// something empty leaves something empty.
    pub(crate) fn lift(&mut self, id: u64) {
        let next_to_empty = self.is_next_to_empty(id);
        self.leave_place(id, next_to_empty);
    }

    /// Then its place becomes part of that when it leaves, and no window gets bigger for it.
    pub(crate) fn is_next_to_empty(&self, id: u64) -> bool {
        let next = |sharing: Sharing| Some(self.tiles_of(id)?.is_next_to_empty(id, sharing.space()));
        self.sharing_with(id).and_then(next).unwrap_or(false)
    }

    pub(crate) fn leave_place(&mut self, id: u64, stays_empty: bool) {
        if let Some(tiles) = self.tiles_of_mut(id) {
            if stays_empty { tiles.vacate(id) } else { tiles.remove(id) }
        }
        if let Some(window) = self.window_mut(id) {
            (window.was_empty, window.pulled) = (false, Edges::default());
        }
    }

    /// Does this tile take about half of the room, or more? It counts when it's nearer to a half than to a third.
    pub(crate) fn is_big(&self, id: u64) -> bool {
        // With the gap around it, two halves are exactly everything.
        let gap = self.choices.sizes.inner_gap;
        let size = |place: Place| i64::from(place.width + gap) * i64::from(place.height + gap);
        self.tile(id).is_some_and(|tile| size(tile) * 12 >= size(self.tiled_room()) * 5)
    }

    /// Nothing stays empty on this desktop: the tiles next to it grow into it. Only this once: what you leave empty later stays empty.
    pub(crate) fn fill_up(&mut self) {
        self.desktops.get_mut(self.desktop()).tiles_mut().close_empty();
    }

    /// Turn a tile and what's next to it: side by side, or one above the other. Only when you see it as a tile.
    pub(crate) fn turn_split(&mut self, id: u64) {
        if self.shape(id) == Shape::Tiled
            && let Some(sharing) = self.sharing_with(id)
            && let Some(tiles) = self.tiles_of_mut(id)
        {
            tiles.turn(id, &sharing.windows);
        }
    }

    /// From this far, a spot in the gap still belongs to a tile: half of the gap, and one for rounding.
    pub(crate) fn reach(&self) -> i32 {
        (self.choices.sizes.inner_gap + 1) / 2 + 1
    }
}
