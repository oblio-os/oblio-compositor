use crate::{Place, Shape, Side, state::State, tiling::Room};

// Moving a tile, with the keys or with the mouse. Where it's empty, it keeps its size.
impl State {
    /// Move a tile to this side. Over what's empty it slides until it touches something, and keeps its size. If it touches something
    /// already, it trades places with the window it shares with, or shares the tile that's just past the middle of that side.
    pub(crate) fn move_tile(&mut self, id: u64, side: Side) {
        let Some(tile) = self.tile(id).filter(|_| self.shape(id) == Shape::Tiled) else { return };
        let far = self.room_ahead(id, tile, side);
        if far > self.reach() && self.move_to(id, tile.moved(side, far)) {
            return;
        }
        // At the edge of the screen, its side counts up to there: over the gap, and over a bar.
        let (all, past) = (tile.stretched(self.tiled_room(), self.screen()), self.reach() + 1);
        let middle = all.middle();
        let spot = match side {
            Side::Left => (all.x - past, middle.1),
            Side::Right => (all.x + all.width + past, middle.1),
            Side::Top => (middle.0, all.y - past),
            Side::Bottom => (middle.0, all.y + all.height + past),
        };
        // It's too big for the empty place there, so it gets as much of its size as fits.
        if let Some((Room::Empty(which), 0)) = self.nearest_room(id, spot)
            && let Some(empty) = self.empty_around(id).get(which).copied()
        {
            let fits = tile.shrunk_to(empty).within(empty);
            let there = fits.moved(side, fits.turned(side).left_until(empty.turned(side)));
            self.move_to(id, there.filling(empty, self.choices.sizes.inner_gap));
            return;
        }
        let Some(windows) = self.sharing_with(id).map(|sharing| sharing.windows) else { return };
        let partner = self.tiles_of(id).and_then(|tiles| tiles.partner(id, &windows));
        if partner.is_some_and(|(_, there)| there == side) {
            self.tiles_of_mut(id).into_iter().for_each(|tiles| tiles.trade_places(id, &windows));
        } else {
            self.lift(id);
            self.tile_at(id, spot);
        }
    }

    /// You put down a tile that you lifted, and it hung here. Where it's empty it keeps its size, and goes to the nearest side: of the
    /// screen, or of another tile. On a tile, it shares that. Without either, it gets everything.
    pub(crate) fn put_down(&mut self, id: u64, mouse: (i32, i32), hung: Place) {
        let empty = match self.nearest_room(id, mouse) {
            Some((Room::Tile(..), _)) => return self.tile_at(id, mouse),
            Some((Room::Empty(which), _)) => self.empty_around(id).get(which).copied(),
            None => return self.tile_at(id, mouse),
        };
        let empty = empty.unwrap_or(self.tiled_room());
        let place = self.free_place(id, empty.nearest(mouse), hung).unwrap_or_else(|| {
            let fits = hung.shrunk_to(empty);
            let near = |at: i32, start: i32, spare: i32| if 2 * (at - start) < spare { start } else { start + spare };
            let x = near(fits.x, empty.x, empty.width - fits.width);
            Place { x, y: near(fits.y, empty.y, empty.height - fits.height), ..fits }
        });
        if !self.put_at(id, place) {
            self.tile_at(id, mouse);
        }
    }

    /// The nearest place of this size where it's empty, against a side, and with this spot in it.
    fn free_place(&self, id: u64, spot: (i32, i32), hung: Place) -> Option<Place> {
        let (room, gap, others) = (self.tiled_room(), self.choices.sizes.inner_gap, self.other_tiles(id));
        let Place { width, height, .. } = hung;
        let sides = |tile: &Place| [tile.x - gap - width, tile.x + tile.width + gap];
        let ends = |tile: &Place| [tile.y - gap - height, tile.y + tile.height + gap];
        let xs = others.iter().flat_map(sides).chain([room.x, room.x + room.width - width]);
        let ys: Vec<i32> = others.iter().flat_map(ends).chain([room.y, room.y + room.height - height]).collect();
        let places = xs.flat_map(|x| ys.iter().map(move |y| Place { x, y: *y, ..hung }));
        let free = places.filter(|place| {
            place.contains(spot.0, spot.1)
                && room.has_all_of(*place)
                && others.iter().all(|other| other.is_apart(*place, gap))
        });
        free.min_by_key(|place| (place.x - hung.x).abs() + (place.y - hung.y).abs())
    }

    /// How far this tile can go to that side before it touches another one, or the edge of the screen.
    fn room_ahead(&self, id: u64, tile: Place, side: Side) -> i32 {
        let (from, gap) = (tile.turned(side), self.choices.sizes.inner_gap);
        let others = self.other_tiles(id).into_iter().map(|other| other.turned(side));
        let in_the_way = others.filter(|other| {
            other.x >= from.x + from.width
                && other.y < from.y + from.height + gap
                && from.y < other.y + other.height + gap
        });
        let ends = in_the_way.map(|other| other.x - gap - from.x - from.width);
        ends.chain([from.left_until(self.tiled_room().turned(side))]).min().unwrap_or_default()
    }

    fn other_tiles(&self, id: u64) -> Vec<Place> {
        let others = self.sharing_with(id).into_iter().flat_map(|sharing| sharing.windows.into_keys());
        let others = others.filter(|other| *other != id);
        others.filter_map(|other| self.tile(other)).collect()
    }

    /// Move a tile to exactly this place, where it's empty. A big one, or one next to something empty, leaves something empty. A small
    /// one leaves its place to the tiles next to it, unless one of those would come where it's going. Returns whether it could.
    fn move_to(&mut self, id: u64, place: Place) -> bool {
        let Some(before) = self.tiles_of(id).cloned() else { return false };
        let stays_empty = self.is_next_to_empty(id) || self.is_big(id);
        for stays_empty in [stays_empty, true] {
            self.leave_place(id, stays_empty);
            if self.put_at(id, place) {
                return true;
            }
            self.tiles_of_mut(id).into_iter().for_each(|tiles| *tiles = before.clone());
        }
        false
    }

    /// Give a window without a tile exactly this place. Returns whether it could.
    pub(crate) fn put_at(&mut self, id: u64, place: Place) -> bool {
        let Some(sharing) = self.sharing_with(id) else { return false };
        let could = self.tiles_of_mut(id).is_some_and(|tiles| tiles.put_at(id, place, sharing.space()));
        self.window_mut(id).into_iter().for_each(|window| window.was_empty |= could);
        could
    }
}
