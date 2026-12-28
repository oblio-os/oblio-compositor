use serde::{Deserialize, Serialize};

use crate::{Grip, Place, grip::Lifted, hand::Held, state::State};

/// This close to the edge of the screen, in pixels, the window you drag gets a part of it.
const NEAR: i32 = 20;

/// Where a window lands when you drag it against an edge of the screen.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Landing {
    /// It's a tile there, whatever it was.
    Part(Part),
    /// At the top. A floating window stays one, and a tile stays a tile, for when it goes back.
    Maximised,
}

/// The left or right half of the room for tiles. Near a corner it's only the upper or lower quarter there.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Part {
    pub right: bool,
    pub bottom: Option<bool>,
}

impl Part {
    pub(crate) fn of(self, room: Place, gap: i32) -> Place {
        let of_two = |(first, second), last| if last { second } else { first };
        let half: Place = of_two(room.split(true, 0.5, gap), self.right);
        self.bottom.map_or(half, |bottom| of_two(half.split(false, 0.5, gap), bottom))
    }
}

// Dragging a window against the edge of the screen.
impl State {
    /// Where the window that you hold would come if you let go of it now, against an edge of the screen. Nothing anywhere else.
    pub fn landing(&self) -> Option<Place> {
        let id = self.holding()?.window();
        match self.lands()? {
            // Trying it on a copy says exactly what you'd get. That isn't always a half: another window can need more room.
            Landing::Part(part) => {
                let mut tried = Self { held: None, ..self.clone() };
                tried.give_part(id, part);
                tried.settle();
                tried.tile(id)
            }
            Landing::Maximised => Some(self.tiled_room()),
        }
    }

    pub(crate) fn lands(&self) -> Option<Landing> {
        let Held { grip, mouse, .. } = self.held.as_ref()?;
        let Grip::Window { at_first, .. } = grip else { return None };
        self.landing_at(*mouse).filter(|landing| Some(*landing) != *at_first && self.can_hold(grip))
    }

    /// What the edge of the screen here is for. On the left and right, the upper and lower quarter are corners.
    pub(crate) fn landing_at(&self, mouse: (f64, f64)) -> Option<Landing> {
        let (screen, x, y) = (self.screen(), mouse.0.floor() as i32, mouse.1.floor() as i32);
        let right = x >= screen.width - NEAR;
        if right || x < NEAR {
            let (top, bottom) = (y < screen.height / 4, y >= screen.height - screen.height / 4);
            return Some(Landing::Part(Part { right, bottom: (top || bottom).then_some(bottom) }));
        }
        (y < NEAR).then_some(Landing::Maximised)
    }

    /// You let go of the window there.
    pub(crate) fn land(&mut self, id: u64, landing: Landing, lifted: Option<Lifted>) {
        match landing {
            Landing::Part(part) => self.give_part(id, part),
            Landing::Maximised => {
                lifted.into_iter().for_each(|lifted| self.put_back(id, lifted));
                self.maximise(id, true);
            }
        }
    }

    /// If it's empty there, nobody else moves. But it gets exactly that part: when what's left next to it would be too small for any
    /// window, the others make room as well.
    fn give_part(&mut self, id: u64, part: Part) {
        let Some(sharing) = self.sharing_with(id) else { return };
        let (space, place) = (sharing.space(), part.of(sharing.room, sharing.gap));
        let Some(tiles) = self.tiles_of_mut(id) else { return };
        let mut only_there = tiles.clone();
        let fits = only_there.put_at(id, place, space) && {
            only_there.clean(space, false);
            only_there.place(id, space) == Some(place)
        };
        if fits {
            *tiles = only_there;
        } else {
            tiles.make_room(id, part, space);
        }
        self.window_mut(id).into_iter().for_each(|window| window.was_empty = true);
    }

    /// A tile that you lifted is exactly where it was again. If the tiles changed since, it's as near to that as it can be.
    fn put_back(&mut self, id: u64, Lifted { place, before, after }: Lifted) {
        if self.is_tiled(id) {
            return;
        }
        if let Some(tiles) = self.tiles_of_mut(id).filter(|tiles| after.as_ref() == Some(*tiles)) {
            *tiles = before;
            self.window_mut(id).into_iter().for_each(|window| window.was_empty = true);
        } else {
            self.put_down(id, place.middle(), place);
        }
    }
}
