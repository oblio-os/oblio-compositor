use super::{
    Space, Tile,
    exact::{Pieces, put_together},
};
use crate::{Place, landing::Part};

// Making room for a window that gets a half or a quarter of the screen: the others go to what's left.
impl Tile {
    /// This, with a window in that part of it. For a half, everything else goes to the other half. For a quarter, what's mostly in the
    /// same half gets the quarter that's left there, and the rest gets the other half.
    pub fn with_part_for(&self, id: u64, Part { right, bottom }: Part, space: Space) -> Self {
        let pair = |side_by_side, last: bool, tile, other| {
            let both = Box::new(if last { [other, tile] } else { [tile, other] });
            Self::Pair { side_by_side, share: 0.5, both }
        };
        let window = Self::Window(id);
        let other_half = Part { right: !right, bottom: None }.of(space.room, space.gap);
        let Some(bottom) = bottom else {
            return pair(true, right, window, self.arranged(&|_| true, space, other_half));
        };
        let left_there = Part { right, bottom: Some(!bottom) }.of(space.room, space.gap);
        // One that's just as much in both halves goes to the other one: there's more room.
        let middle = 2 * space.room.x + space.room.width;
        let is_near = |place: Place| {
            let its_middle = 2 * place.x + place.width;
            if right { its_middle > middle } else { its_middle < middle }
        };
        let near = |id| space.windows.contains_key(&id) && self.place(id, space).is_some_and(is_near);
        let column = pair(false, bottom, window, self.arranged(&near, space, left_there));
        pair(true, right, column, self.arranged(&|id| !near(id), space, other_half))
    }

    /// Only these windows, in this room. If they're all in it already, they stay exactly where they are. Otherwise they fill it,
    /// without anything empty between them.
    fn arranged(&self, which: &dyn Fn(u64) -> bool, space: Space, room: Place) -> Self {
        let (mut pieces, mut hidden) = (Vec::new(), Vec::new());
        self.pick(which, space, &mut pieces, &mut hidden);
        let are_there = pieces.iter().all(|(place, _)| room.has_all_of(*place));
        let as_they_are = if are_there { put_together(room, space.gap, pieces) } else { None };
        let Some(tile) = as_they_are else {
            return self.clone().squeezed(which, space, Space { room, ..space }).unwrap_or(Self::Empty);
        };
        // The ones that take no room now, like minimised ones, get half of it when they're back.
        let side_by_side = room.width >= room.height;
        hidden.into_iter().fold(tile, |tile, other| Self::Pair {
            side_by_side,
            share: 0.5,
            both: Box::new([tile, other]),
        })
    }

    /// Each of these windows and its place, and the ones that take no room.
    fn pick(&self, which: &dyn Fn(u64) -> bool, space: Space, pieces: &mut Pieces, hidden: &mut Vec<Self>) {
        match self {
            Self::Window(id) if !which(*id) => {}
            Self::Window(id) if space.windows.contains_key(id) => pieces.push((space.room, self.clone())),
            Self::Window(_) => hidden.push(self.clone()),
            Self::Empty => {}
            Self::Pair { side_by_side, share, both } => {
                let [first, second] = &**both;
                let (one, other) = space.divided(first, second, *side_by_side, *share).unwrap_or((space, space));
                first.pick(which, one, pieces, hidden);
                second.pick(which, other, pieces, hidden);
            }
        }
    }

    /// Only these windows, from one room to another. They stay in the same order and keep their shares. But what was cut along its
    /// longer side still is after it: two tiles next to each other go one above the other in a narrow room, and don't become strips.
    fn squeezed(self, which: &dyn Fn(u64) -> bool, from: Space, to: Space) -> Option<Self> {
        let (mut side_by_side, share, [first, second]) = match self {
            Self::Window(id) => return which(id).then_some(self),
            Self::Empty => return None,
            Self::Pair { side_by_side, share, both } => (side_by_side, share, *both),
        };
        let (one, other) = from.divided(&first, &second, side_by_side, share).unwrap_or((from, from));
        let there = |tile: &Self| from.windows.keys().any(|id| which(*id) && tile.has(*id));
        let (mut its_first, mut its_second) = (to, to);
        if there(&first) && there(&second) {
            if side_by_side == from.is_wide() {
                side_by_side = to.is_wide();
            }
            let (room, other_room) = to.room.split(side_by_side, share, to.gap);
            (its_first, its_second) = (Space { room, ..to }, Space { room: other_room, ..to });
        }
        match (first.squeezed(which, one, its_first), second.squeezed(which, other, its_second)) {
            (Some(first), Some(second)) => Some(Self::Pair { side_by_side, share, both: Box::new([first, second]) }),
            (first, second) => first.or(second),
        }
    }
}
