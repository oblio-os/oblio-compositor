use std::mem;

use crate::Place;

/// How the windows of a desktop divide the room between them. Every window has a tile, also when it takes no room now, like
/// a minimised one. So it always comes back to the same spot.
#[derive(Debug, Default)]
pub struct Tiles(Option<Tile>);

#[derive(Debug)]
enum Tile {
    Window(u64),
    /// Two tiles next to each other, or one above the other. That never changes by itself.
    Pair {
        side_by_side: bool,
        both: Box<[Tile; 2]>,
    },
}

impl Tiles {
    /// Give a window the right or lower half of the tile next to it, or of everything.
    pub fn add(&mut self, id: u64, next_to: Option<u64>, side_by_side: bool) {
        let Some(all) = &mut self.0 else {
            self.0 = Some(Tile::Window(id));
            return;
        };
        let tile = match next_to {
            Some(other) if all.any(&|id| id == other) => all.find(other),
            _ => Some(all),
        };
        if let Some(tile) = tile {
            let old = mem::replace(tile, Tile::Window(id));
            *tile = Tile::Pair { side_by_side, both: Box::new([old, Tile::Window(id)]) };
        }
    }

    /// A window is gone. The tile next to it gets its room.
    pub fn remove(&mut self, id: u64) {
        self.0 = self.0.take().and_then(|all| all.without(id));
    }

    /// Where a window's tile is, when only `these` windows take room.
    pub fn place(&self, id: u64, room: Place, gap: i32, these: &dyn Fn(u64) -> bool) -> Option<Place> {
        self.0.as_ref()?.place(id, room, gap, these)
    }
}

impl Tile {
    fn any(&self, these: &dyn Fn(u64) -> bool) -> bool {
        match self {
            Self::Window(id) => these(*id),
            Self::Pair { both, .. } => both.iter().any(|tile| tile.any(these)),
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
            Self::Pair { side_by_side, both } => {
                let [first, second] = *both;
                match (first.without(id), second.without(id)) {
                    (Some(first), Some(second)) => Some(Self::Pair { side_by_side, both: Box::new([first, second]) }),
                    (first, second) => first.or(second),
                }
            }
        }
    }

    fn place(&self, id: u64, room: Place, gap: i32, these: &dyn Fn(u64) -> bool) -> Option<Place> {
        match self {
            Self::Window(here) => (*here == id).then_some(room),
            Self::Pair { side_by_side, both } => {
                let [first, second] = &**both;
                let shared = first.any(these) && second.any(these);
                let (one, other) = if shared { room.halves(*side_by_side, gap) } else { (room, room) };
                first.place(id, one, gap, these).or_else(|| second.place(id, other, gap, these))
            }
        }
    }
}
