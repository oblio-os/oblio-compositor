use super::{Space, Tile, tiles::share_of};
use crate::Place;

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

impl Pull {
    /// How far the edge goes into the tile.
    pub(super) fn inwards(&self, tile: Place) -> i32 {
        let (start, length) = if self.sideways { (tile.x, tile.width) } else { (tile.y, tile.height) };
        if self.far { start + length - self.to } else { self.to - start }
    }
}

// Moving the line between two tiles.
impl Tile {
    /// Returns whether the line was in here. The one nearest to the window counts, so we look in the smallest tiles first.
    pub(super) fn pull(&mut self, pull: Pull, space: Space) -> bool {
        let Self::Pair { side_by_side, share, both } = self else { return false };
        let [first, second] = &mut **both;
        let divided = space.divided(first, second, *side_by_side, *share);
        let (one, other) = divided.unwrap_or((space, space));
        let in_first = first.has(pull.window);
        let (tile, its_space) = if in_first { (&mut *first, one) } else { (&mut *second, other) };
        if tile.pull(pull, its_space) {
            return true;
        }
        if divided.is_none() || *side_by_side != pull.sideways || in_first != pull.far {
            return false;
        }
        let along = |place: Place| if pull.sideways { (place.x, place.width) } else { (place.y, place.height) };
        let ((start, _), (_, now), (_, rest)) = (along(space.room), along(one.room), along(other.room));
        let wanted = if pull.far { pull.to - start } else { pull.to - start - space.gap };
        // With something empty in it, only what touches the line changes. A window has a place of its own then, and its other side
        // stays where it is.
        if first.has_empty() || second.has_empty() {
            let least = now - first.spare(pull.sideways, true, one);
            let most = now + second.spare(pull.sideways, false, other);
            let by = wanted.clamp(least, most) - now;
            first.stretch(pull.sideways, true, one, by);
            second.stretch(pull.sideways, false, other, -by);
            *share = share_of(now + by, rest - by);
            return true;
        }
        // Without that, everything on both sides keeps its share. One that's too small already doesn't have to grow, but it doesn't
        // shrink either.
        let needs = |tile: &Self| tile.needs(pull.sideways, space, true).unwrap_or_default();
        let least = needs(first).min(now);
        let most = now + rest - needs(second).min(rest);
        if now + rest > 0 {
            let first = wanted.clamp(least, most);
            *share = share_of(first, now + rest - first);
        }
        true
    }

    /// How much shorter it can get at one end, when only what touches that end changes.
    fn spare(&self, side_by_side: bool, last: bool, space: Space) -> i32 {
        let Self::Pair { side_by_side: way, share, both } = self else {
            let needs = self.needs(side_by_side, space, true).unwrap_or_default();
            return (space.length(side_by_side) - needs).max(0);
        };
        let [first, second] = &**both;
        let Some((one, other)) = space.divided(first, second, *way, *share) else {
            let seen = if first.takes_room(space.windows) { first } else { second };
            return seen.spare(side_by_side, last, space);
        };
        let [of_first, of_second] =
            [(first, one), (second, other)].map(|(tile, its)| tile.spare(side_by_side, last, its));
        match (*way == side_by_side, last) {
            (true, true) => of_second,
            (true, false) => of_first,
            (false, _) => of_first.min(of_second),
        }
    }
}
