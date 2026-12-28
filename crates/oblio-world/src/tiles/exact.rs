use super::{Space, Tile, tiles::share_of};
use crate::Place;

/// Tiles, and the place that each of them has.
pub(super) type Pieces = Vec<(Place, Tile)>;

/// Where a room is cut in two.
#[derive(Clone, Copy)]
struct Cut {
    side_by_side: bool,
    /// How wide or tall both parts are.
    first: i32,
    second: i32,
}

// Putting a window exactly somewhere, instead of next to another one. For that the tiles around it have to be paired in another way,
// without any of them moving.
impl Tile {
    /// Put this window exactly here. Returns whether that worked: it has to be empty there, and everything has to be pairs again
    /// after it.
    pub fn put_at(&mut self, id: u64, place: Place, space: Space) -> bool {
        // As deep as we can, so that as little as possible gets other pairs.
        if let Self::Pair { side_by_side, share, both } = self {
            let [first, second] = &mut **both;
            match space.divided(first, second, *side_by_side, *share) {
                Some((one, _)) if one.room.has_all_of(place) => return first.put_at(id, place, one),
                Some((_, other)) if other.room.has_all_of(place) => return second.put_at(id, place, other),
                Some(_) => {}
                None if first.takes_room(space.windows) => return first.put_at(id, place, space),
                None if second.takes_room(space.windows) => return second.put_at(id, place, space),
                None => {}
            }
        }
        let (mut pieces, mut hidden) = (Vec::new(), Vec::new());
        self.clone().take_apart(place, space, &mut pieces, &mut hidden);
        // Windows that take no room, like minimised ones, had their place where this one comes. So they share it when they're back.
        let side_by_side = place.width >= place.height;
        let pair = |tile, other| Self::Pair { side_by_side, share: 0.5, both: Box::new([tile, other]) };
        pieces.push((place, hidden.into_iter().fold(Self::Window(id), pair)));
        let Some(new) = put_together(space.room, space.gap, pieces) else { return false };
        *self = new;
        true
    }

    /// Everything that isn't in the way of this place stays together. What's empty isn't a piece: it's what's left at the end.
    fn take_apart(self, place: Place, space: Space, pieces: &mut Pieces, hidden: &mut Vec<Self>) {
        if !self.takes_room(space.windows) {
            hidden.push(self);
            return;
        }
        if self.has_a_window() && space.room.is_apart(place, space.gap) {
            pieces.push((space.room, self));
            return;
        }
        match self {
            Self::Empty => {}
            Self::Window(_) => pieces.push((space.room, self)),
            Self::Pair { side_by_side, share, both } => {
                let [first, second] = *both;
                let (one, other) = space.divided(&first, &second, side_by_side, share).unwrap_or((space, space));
                first.take_apart(place, one, pieces, hidden);
                second.take_apart(place, other, pieces, hidden);
            }
        }
    }

    /// Also one that takes no room.
    pub(super) fn has_a_window(&self) -> bool {
        match self {
            Self::Window(_) => true,
            Self::Empty => false,
            Self::Pair { both, .. } => both.iter().any(Self::has_a_window),
        }
    }
}

/// Make pairs of these pieces, so that each of them stays exactly where it is. Nothing if there's no line that goes through the whole
/// room without going through a piece, like with five tiles around each other in a ring.
pub(super) fn put_together(room: Place, gap: i32, mut pieces: Pieces) -> Option<Tile> {
    if pieces.is_empty() {
        return Some(Tile::Empty);
    }
    if let [(place, _)] = &pieces[..]
        && *place == room
    {
        return pieces.pop().map(|(_, tile)| tile);
    }
    let area = |place: Place| i64::from(place.width) * i64::from(place.height);
    // A line between windows is best, so that pulling one of them changes no other. Of several, the one that cuts the longer side.
    // Without one, it's the line that leaves the biggest empty place in one piece.
    let worth = |cut: &Cut| {
        let [first, second] = cut.parts(room, gap);
        let has_any = |part: Place| pieces.iter().any(|(place, _)| part.has_all_of(*place));
        match (has_any(first), has_any(second)) {
            (true, true) => (true, i64::from(cut.side_by_side == (room.width >= room.height))),
            (true, false) => (false, area(second)),
            _ => (false, area(first)),
        }
    };
    let cut = cuts(room, gap, &pieces).max_by_key(worth)?;
    let [first, second] = cut.parts(room, gap);
    let (one, other): (Pieces, Pieces) = pieces.into_iter().partition(|(place, _)| first.has_all_of(*place));
    let both = Box::new([put_together(first, gap, one)?, put_together(second, gap, other)?]);
    let share = share_of(cut.first, cut.second);
    Some(Tile::Pair { side_by_side: cut.side_by_side, share, both })
}

/// Every line along an edge of a piece that goes through none of them.
fn cuts(room: Place, gap: i32, pieces: &Pieces) -> impl Iterator<Item = Cut> {
    let edges = pieces.iter().flat_map(move |(place, _)| {
        [
            (true, room.width, place.x + place.width - room.x),
            (true, room.width, place.x - gap - room.x),
            (false, room.height, place.y + place.height - room.y),
            (false, room.height, place.y - gap - room.y),
        ]
    });
    let cuts = edges.map(move |(side_by_side, all, first)| Cut { side_by_side, first, second: all - gap - first });
    cuts.filter(move |cut| {
        let [first, second] = cut.parts(room, gap);
        let in_one = |place: Place| first.has_all_of(place) || second.has_all_of(place);
        cut.first > 0 && cut.second > 0 && pieces.iter().all(|(place, _)| in_one(*place))
    })
}

impl Cut {
    fn parts(self, room: Place, gap: i32) -> [Place; 2] {
        let past = self.first + gap;
        if self.side_by_side {
            [Place { width: self.first, ..room }, Place { x: room.x + past, width: self.second, ..room }]
        } else {
            [Place { height: self.first, ..room }, Place { y: room.y + past, height: self.second, ..room }]
        }
    }
}
