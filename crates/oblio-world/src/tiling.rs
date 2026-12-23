use crate::{Edges, Place, Shape, Side, World};

// Where a tile goes: when a window arrives, when you move it, and when you put it down.
impl World {
    /// A new window shares a tile with the window in use. If that one floats, it's the tile that the mouse is on or nearest to.
    /// Either way the mouse says which half it gets.
    pub(crate) fn tile_new_window(&mut self, id: u64, mouse: (i32, i32)) {
        let in_use = self.last_used().filter(|other| self.window(*other).is_some_and(|window| window.tiled));
        match in_use.and_then(|other| Some((other, self.tile(other)?))) {
            Some(tile) => self.share_tile(id, tile, mouse),
            None => self.tile_at(id, mouse),
        }
    }

    /// The window shares the tile that this spot is on or nearest to, and gets the half where the spot is. Exactly between two
    /// tiles, it's the one that was there first.
    pub(crate) fn tile_at(&mut self, id: u64, spot: (i32, i32)) {
        let ours = self.desktop_of(id).and_then(|desktop| self.desktops.get(&desktop));
        let others = ours.into_iter().flat_map(|desktop| desktop.tiles.oldest_first());
        let others = others.filter(|other| *other != id && !self.is_minimised(*other));
        let tiles = others.filter_map(|other| Some((other, self.tile(other)?)));
        let reach = self.reach();
        match tiles.min_by_key(|(_, tile)| tile.inside(-reach).distance(spot)) {
            Some(tile) => self.share_tile(id, tile, spot),
            None => self.put_tile(id, None, true, false),
        }
    }

    /// Cut a tile in two along its longer side.
    fn share_tile(&mut self, id: u64, (other, tile): (u64, Place), spot: (i32, i32)) {
        let (side_by_side, middle) = (tile.width >= tile.height, tile.middle());
        // Rounding can put a spot that's exactly in the middle one pixel before it.
        let first = if side_by_side { spot.0 + 1 < middle.0 } else { spot.1 + 1 < middle.1 };
        self.put_tile(id, Some(other), side_by_side, first);
    }

    fn put_tile(&mut self, id: u64, other: Option<u64>, side_by_side: bool, first: bool) {
        let Some(window) = self.window_mut(id) else { return };
        window.tiled = true;
        let desktop = window.desktop;
        self.desktops.entry(desktop).or_default().tiles.add(id, other, side_by_side, first);
        self.make_way(desktop);
    }

    /// Take a window out of the tiles, so that it floats.
    pub(crate) fn untile(&mut self, id: u64) {
        let desktop = self.desktop_of(id).and_then(|desktop| self.desktops.get_mut(&desktop));
        desktop.into_iter().for_each(|desktop| desktop.tiles.remove(id));
        if let Some(window) = self.window_mut(id) {
            (window.tiled, window.pulled) = (false, Edges::default());
        }
    }

    /// Move a tile to this side: it leaves its place, and shares the tile that's just past the middle of that side.
    pub fn move_tile(&mut self, id: u64, side: Side) {
        let Some(tile) = self.tile(id).filter(|_| self.shape(id) == Shape::Tiled) else { return };
        let windows = self.tiled_with(id);
        // At the edge of the screen, its side counts up to there: over the gap, and over a bar.
        let tile = tile.stretched(self.tiled_room(), self.screen());
        let (middle, past) = (tile.middle(), self.reach() + 1);
        let spot = match side {
            Side::Left => (tile.x - past, middle.1),
            Side::Right => (tile.x + tile.width + past, middle.1),
            Side::Top => (middle.0, tile.y - past),
            Side::Bottom => (middle.0, tile.y + tile.height + past),
        };
        let desktop = self.desktop_of(id).and_then(|desktop| self.desktops.get(&desktop));
        let partner = desktop.and_then(|desktop| desktop.tiles.partner(id, &windows));
        self.untile(id);
        match partner {
            // Towards the one window it shares a tile with, it goes to the other side of that.
            Some((other, there)) if there == side => {
                let side_by_side = matches!(side, Side::Left | Side::Right);
                self.put_tile(id, Some(other), side_by_side, matches!(side, Side::Left | Side::Top));
            }
            _ => self.tile_at(id, spot),
        }
    }

    /// Turn a tile and the one next to it: side by side, or one above the other. Only when you see it as a tile.
    pub fn turn_split(&mut self, id: u64) {
        let windows = self.tiled_with(id);
        if self.shape(id) == Shape::Tiled
            && let Some(desktop) = self.desktop_of(id).and_then(|desktop| self.desktops.get_mut(&desktop))
        {
            desktop.tiles.turn(id, &windows);
        }
    }

    /// From this far, a spot in the gap still belongs to a tile: half of the gap, and one for rounding.
    fn reach(&self) -> i32 {
        (self.sizes.inner_gap + 1) / 2 + 1
    }
}
