use super::{Space, Tile, tiles::share_of};

// What's empty: one place where it can be one, and nothing that's too small for any window.
impl Tile {
    /// Two empty places that touch along a whole side are one after this. No window moves.
    pub(super) fn tidy(self, space: Space) -> Self {
        let Self::Pair { side_by_side, share, both } = self else { return self };
        let [first, second] = *both;
        let divided = space.divided(&first, &second, side_by_side, share);
        let (one, other) = divided.unwrap_or((space, space));
        let (first, second) = (first.tidy(one), second.tidy(other));
        if divided.is_none() {
            return Self::Pair { side_by_side, share, both: Box::new([first, second]) };
        }
        let touching = first.empty_end(side_by_side, one, true);
        let Some(length) = touching.filter(|_| second.empty_end(side_by_side, other, false).is_some()) else {
            return Self::along_both(side_by_side, share, [(first, one), (second, other)], space);
        };
        // The one at the start of the second takes over the one at the end of the first, and the gap between them.
        let by = length + space.gap;
        let mut second = second;
        second.stretch(side_by_side, false, other, by);
        let Some(first) = first.without_end(side_by_side, one, true) else { return second };
        let (before, after) = (one.length(side_by_side) - by, other.length(side_by_side) + by);
        Self::Pair { side_by_side, share: share_of(before, after), both: Box::new([first, second]) }
    }

    /// Two tiles that both start or end with an empty strip, just as wide: that's one strip next to both of them.
    fn along_both(side_by_side: bool, share: f64, both: [(Self, Space); 2], space: Space) -> Self {
        let across = !side_by_side;
        for last in [false, true] {
            let [one, other] = both.each_ref().map(|(tile, its)| tile.empty_end(across, *its, last));
            let Some(strip) = one.filter(|_| one == other) else { continue };
            let without = both.clone().map(|(tile, its)| tile.without_end(across, its, last));
            let [Some(first), Some(second)] = without else { continue };
            let tiles = Self::Pair { side_by_side, share, both: Box::new([first, second]) };
            let rest = space.length(across) - strip - space.gap;
            let (share, both) = if last {
                (share_of(rest, strip), [tiles, Self::Empty])
            } else {
                (share_of(strip, rest), [Self::Empty, tiles])
            };
            return Self::Pair { side_by_side: across, share, both: Box::new(both) };
        }
        Self::Pair { side_by_side, share, both: Box::new(both.map(|(tile, _)| tile)) }
    }

    /// How long the empty place is that this tile ends with, or starts with, if there is one over that whole side.
    fn empty_end(&self, side_by_side: bool, space: Space, last: bool) -> Option<i32> {
        match self {
            Self::Empty => Some(space.length(side_by_side)),
            Self::Pair { side_by_side: way, share, both } if *way == side_by_side => {
                let [first, second] = &**both;
                let (one, other) = space.divided(first, second, *way, *share)?;
                let (tile, its_space) = if last { (second, other) } else { (first, one) };
                tile.empty_end(side_by_side, its_space, last)
            }
            _ => None,
        }
    }

    /// Without the empty place that it ends with, or starts with. Nothing if that's all there is.
    fn without_end(self, side_by_side: bool, space: Space, last: bool) -> Option<Self> {
        let Self::Pair { share, both, .. } = self else { return None };
        let [first, second] = *both;
        let (one, other) = space.divided(&first, &second, side_by_side, share).unwrap_or((space, space));
        let ((end, its), (stays, there)) =
            if last { ((second, other), (first, one)) } else { ((first, one), (second, other)) };
        let gone = end.empty_end(side_by_side, its, last).unwrap_or_default() + space.gap;
        let Some(end) = end.without_end(side_by_side, its, last) else { return Some(stays) };
        let (left, there) = (its.length(side_by_side) - gone, there.length(side_by_side));
        Some(if last {
            Self::Pair { side_by_side, share: share_of(there, left), both: Box::new([stays, end]) }
        } else {
            Self::Pair { side_by_side, share: share_of(left, there), both: Box::new([end, stays]) }
        })
    }

    /// Make it this much longer or shorter at one end. Only what touches that end changes, and everything else stays where it is.
    pub(super) fn stretch(&mut self, side_by_side: bool, last: bool, space: Space, by: i32) {
        let Self::Pair { side_by_side: way, share, both } = self else { return };
        let [first, second] = &mut **both;
        let Some((one, other)) = space.divided(first, second, *way, *share) else {
            both.iter_mut().for_each(|tile| tile.stretch(side_by_side, last, space, by));
            return;
        };
        let along = *way == side_by_side;
        if along {
            let (before, after) = (one.length(side_by_side), other.length(side_by_side));
            *share = if last { share_of(before, after + by) } else { share_of(before + by, after) };
        }
        if !along || !last {
            first.stretch(side_by_side, last, one, by);
        }
        if !along || last {
            second.stretch(side_by_side, last, other, by);
        }
    }

    pub(super) fn without_small(self, space: Space, smallest: (i32, i32)) -> Self {
        let Self::Pair { side_by_side, share, both } = self else { return self };
        let [mut first, mut second] = *both;
        let (one, other) = space.divided(&first, &second, side_by_side, share).unwrap_or((space, space));
        let small = |tile: &Self, Space { room, .. }: Space| {
            let too_small = if side_by_side { room.width < smallest.0 } else { room.height < smallest.1 };
            too_small && tile.takes_room(space.windows) && !tile.has_any(space.windows)
        };
        // A window that takes no room now can have its place in there. When it's back, half is a better size than almost nothing.
        let pair = |first, second| Self::Pair { side_by_side, share: 0.5, both: Box::new([first, second]) };
        if small(&first, one) {
            // Only what touches it gets bigger.
            second.stretch(side_by_side, false, other, one.length(side_by_side) + space.gap);
            let second = second.without_small(space, smallest);
            return match first.without_empty() {
                Some(hidden) => pair(hidden, second),
                None => second,
            };
        }
        if small(&second, other) {
            first.stretch(side_by_side, true, one, other.length(side_by_side) + space.gap);
            let first = first.without_small(space, smallest);
            return match second.without_empty() {
                Some(hidden) => pair(first, hidden),
                None => first,
            };
        }
        let both = Box::new([first.without_small(one, smallest), second.without_small(other, smallest)]);
        Self::Pair { side_by_side, share, both }
    }

    /// The smallest pair that you see counts, like for turning.
    pub(super) fn is_next_to_empty(&self, id: u64, space: Space) -> Option<bool> {
        let Self::Pair { side_by_side, share, both } = self else { return None };
        let [first, second] = &**both;
        let (one, other) = space.divided(first, second, *side_by_side, *share).unwrap_or((space, space));
        let in_first = first.has(id);
        let (tile, its_space) = if in_first { (first, one) } else { (second, other) };
        let (next, next_space) = if in_first { (second, other) } else { (first, one) };
        let is_empty =
            || !next.has_any(space.windows) || next.empty_end(*side_by_side, next_space, !in_first).is_some();
        let nearer = tile.is_next_to_empty(id, its_space);
        nearer.or_else(|| next.takes_room(space.windows).then(is_empty))
    }
}
