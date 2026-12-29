use serde::{Deserialize, Serialize};

use crate::{Edges, Landing, Place, Shape, hand::Held, state::State, tiles::Tiles};

/// How far you pull a tiled or maximised window before it comes loose, in pixels.
const LOOSE: f64 = 8.0;

/// What you hold of a window with the mouse. Only the world makes one, so there's never one for something you can't do.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Grip {
    /// All of a floating window. The spot is where on it you hold it.
    Window {
        id: u64,
        /// Where your hand has it.
        at: (i32, i32),
        spot: (f64, f64),
        /// It's a tile again when you put it down. Only where new windows are tiles: anywhere else it floats once you pull it.
        lifted: Option<Lifted>,
        /// The edge of the screen where you grabbed it. That one doesn't count until you've been away from it: a window can be there
        /// already, and you only want to move it a bit.
        at_first: Option<Landing>,
    },
    /// A tiled or maximised window. It comes loose when you really pull it, not from a click. This is where the mouse was.
    Fixed { id: u64, shape: Shape, mouse: (f64, f64) },
    /// Some of its edges.
    Edges {
        id: u64,
        edges: Edges,
        /// Where the window and the mouse were at the start.
        from: Place,
        mouse: (f64, f64),
        /// How the room was divided. Nothing for a floating window.
        divided: Option<Divided>,
    },
}

/// A tile that you lifted, to put it back exactly where it was.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lifted {
    pub(crate) place: Place,
    /// All tiles with it, and just after without it.
    pub(crate) before: Tiles,
    pub(crate) after: Option<Tiles>,
}

/// The tiles while you pull a line between them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Divided {
    /// The ones that the room was divided between.
    between: Vec<u64>,
    /// How it was at the start. What you pull counts from there, so when the mouse is back where it was, everything is.
    before: Tiles,
    /// How you left it after the last bit. When it's something else now, somebody else changed it.
    last: Option<Tiles>,
}

impl Grip {
    pub fn window(&self) -> u64 {
        match self {
            Self::Window { id, .. } | Self::Fixed { id, .. } | Self::Edges { id, .. } => *id,
        }
    }

    /// The edges you hold, if that's what you hold.
    pub fn edges(&self) -> Option<Edges> {
        if let Self::Edges { edges, .. } = self { Some(*edges) } else { None }
    }
}

// Moving and resizing with the mouse: grab something, and drag it for as long as you hold it.
impl State {
    /// Grab a window to move it. A tiled or maximised one comes loose when you pull it. A fullscreen one stays.
    pub(crate) fn grab(&mut self, id: u64, mouse: (f64, f64)) {
        self.hold(self.grip_of(id, mouse), mouse);
    }

    fn grip_of(&self, id: u64, mouse: (f64, f64)) -> Option<Grip> {
        let window = self.window(id)?;
        match window.drawn_shape().filter(|shape| *shape == self.shape_of(window))? {
            Shape::Normal => {
                let place = self.place(id)?;
                Some(Grip::Window {
                    id,
                    at: (place.x, place.y),
                    spot: (mouse.0 - f64::from(place.x), mouse.1 - f64::from(place.y)),
                    lifted: None,
                    at_first: self.landing_at(mouse),
                })
            }
            shape @ (Shape::Tiled | Shape::Maximised) => Some(Grip::Fixed { id, shape, mouse }),
            Shape::Fullscreen => None,
        }
    }

    pub(crate) fn grab_edges(&mut self, id: u64, edges: Edges, mouse: (f64, f64)) {
        self.hold(self.grip_of_edges(id, edges, mouse), mouse);
    }

    fn grip_of_edges(&self, id: u64, edges: Edges, mouse: (f64, f64)) -> Option<Grip> {
        let edges = edges.and(self.edges_to_pull(id))?;
        Some(Grip::Edges { id, edges, from: self.shown(id)?, mouse, divided: self.divided(id) })
    }

    /// The edge or corner that belongs to this part of the window. The same for every window, also for a tile.
    pub(crate) fn grab_edges_from(&mut self, id: u64, mouse: (f64, f64)) {
        if let Some(place) = self.shown(id) {
            self.grab_edges(id, place.edges_from(mouse.0.floor() as i32, mouse.1.floor() as i32), mouse);
        }
    }

    /// Can you still hold this? Not when you can't see the window any more, or when it's not what you grabbed: it got another
    /// shape, or the tiles are divided in another way.
    pub(crate) fn can_hold(&self, grip: &Grip) -> bool {
        let id = grip.window();
        let shape = self.shape(id);
        self.visible().contains(&id)
            && match grip {
                Grip::Window { .. } => shape == Shape::Normal,
                Grip::Fixed { shape: grabbed, .. } => shape == *grabbed,
                Grip::Edges { divided, .. } => {
                    let now = self.divided(id);
                    let same = match (divided, &now) {
                        // Without a last one, it was you who just moved it.
                        (Some(held), Some(now)) => {
                            held.between == now.between && (held.last.is_none() || held.last == now.last)
                        }
                        (held, now) => held.is_none() && now.is_none(),
                    };
                    !shape.covers() && same
                }
            }
    }

    /// The mouse is here now, so what you hold goes along.
    pub(crate) fn drag_to(&mut self, mouse: (f64, f64)) {
        if let Some(held) = &mut self.held {
            (held.mouse, held.dragged) = (mouse, true);
            let grip = held.grip.clone();
            self.drag(grip, mouse);
        }
    }

    fn drag(&mut self, mut grip: Grip, mouse: (f64, f64)) {
        match &mut grip {
            Grip::Window { at, spot, at_first, .. } => {
                *at_first = at_first.filter(|landing| self.landing_at(mouse) == Some(*landing));
                *at = ((mouse.0 - spot.0).round() as i32, (mouse.1 - spot.1).round() as i32);
            }
            Grip::Fixed { id, mouse: start, .. } => {
                if (mouse.0 - start.0).hypot(mouse.1 - start.1) >= LOOSE
                    && let Some(loose) = self.pull_loose(*id, mouse)
                {
                    return self.drag(loose, mouse);
                }
            }
            Grip::Edges { id, edges, from, mouse: start, divided } => {
                let by = ((mouse.0 - start.0).round() as i32, (mouse.1 - start.1).round() as i32);
                if let Some(Divided { before, last, .. }) = divided {
                    *last = None;
                    self.tiles_of_mut(*id).into_iter().for_each(|tiles| *tiles = before.clone());
                    self.pull_tile(*id, *from, *edges, by);
                } else {
                    self.pull_window(*id, *from, *edges, by);
                }
            }
        }
        let id = grip.window();
        self.held.iter_mut().for_each(|held| held.grip = grip.clone());
        // It stops where you can still reach it, also for the next time.
        if let (Some(reached), Some(Held { grip: Grip::Window { at, .. }, .. })) = (self.place(id), &mut self.held) {
            *at = (reached.x, reached.y);
        }
    }

    /// You hold it no longer. A tile that you lifted gets half of the tile under the mouse, or a place where it's empty, in
    /// its own size. Against an edge of the screen, any window gets that part of it.
    pub(crate) fn let_go(&mut self) {
        let (landing, in_hand) = (self.lands(), self.held.as_ref().and_then(|held| self.in_hand(held.grip.window())));
        // When it didn't go anywhere, there's nothing to put down.
        let (Some(Held { grip: Grip::Window { id, lifted, .. }, mouse, .. }), Some(hung)) = (self.held.take(), in_hand)
        else {
            return;
        };
        if let Some(landing) = landing {
            self.land(id, landing, lifted);
        } else {
            // A tile keeps the size that it floats with.
            let Some(window) = self.window_mut(id) else { return };
            (window.floats_at.x, window.floats_at.y) = (hung.x, hung.y);
            if lifted.is_some() && !self.is_tiled(id) {
                self.put_down(id, (mouse.0.round() as i32, mouse.1.round() as i32), hung);
            }
        }
        let gets_another = self.shape(id) != Shape::Normal;
        self.window_mut(id).into_iter().for_each(|window| window.let_go_at = gets_another.then_some(hung));
    }

    /// What you hold is something you can't hold any more, so you let go of it. Returns whether that was so.
    pub(crate) fn you_only_hold_whats_there(&mut self) -> bool {
        let lost = self.holding().is_some_and(|grip| !self.can_hold(grip));
        if lost {
            self.let_go();
        }
        lost
    }

    /// What your hand made of the tiles isn't known before the rules ran, so this is one of them.
    pub(crate) fn your_hand_knows_the_tiles_it_made(&mut self) {
        let now = self.holding().and_then(|grip| self.tiles_of(grip.window())).cloned();
        match self.held.as_mut().map(|held| &mut held.grip) {
            Some(Grip::Window { lifted: Some(Lifted { after: made @ None, .. }), .. }) => *made = now,
            Some(Grip::Edges { divided: Some(Divided { last: made @ None, .. }), .. }) => *made = now,
            _ => {}
        }
    }

    /// How the room is divided now, with this tile in it. Nothing for a window that isn't one.
    fn divided(&self, id: u64) -> Option<Divided> {
        let (sharing, tiles) = (self.sharing_with(id)?, self.tiles_of(id)?.clone());
        let between = sharing.windows.into_keys().collect();
        (self.shape(id) == Shape::Tiled).then(|| Divided { between, before: tiles.clone(), last: Some(tiles) })
    }

    /// Where new windows are tiles, a tile stays one: it keeps its size and hangs around the mouse. Any other window floats from now on,
    /// also a tile. It gets its own size back, and you hold the same part of it as before: a title bar stays in your hand.
    fn pull_loose(&mut self, id: u64, mouse: (f64, f64)) -> Option<Grip> {
        let (room, own, at_first) = (self.place(id)?, self.window(id)?.floats_at, self.landing_at(mouse));
        self.maximise(id, false);
        if self.is_tiled(id) && self.tiles_new_windows(self.desktop_of(id)?) {
            let (tile, before) = (self.tile(id)?, self.tiles_of(id)?.clone());
            self.lift(id);
            let spot = (f64::from(tile.width) / 2.0, f64::from(tile.height) / 2.0);
            let lifted = Some(Lifted { place: tile, before, after: None });
            Some(Grip::Window { id, at: (tile.x, tile.y), spot, lifted, at_first })
        } else {
            self.untile(id);
            let along = |mouse: f64, start: i32, length: i32, size: i32| {
                (mouse - f64::from(start)) * f64::from(size) / f64::from(length.max(1))
            };
            let spot = (along(mouse.0, room.x, room.width, own.width), along(mouse.1, room.y, room.height, own.height));
            Some(Grip::Window { id, at: (own.x, own.y), spot, lifted: None, at_first })
        }
    }

    pub(crate) fn pull_window(&mut self, id: u64, from: Place, edges: Edges, by: (i32, i32)) {
        let place = from.pulled(edges, by, self.smallest(id), self.window_space);
        if let Some(window) = self.window_mut(id) {
            (window.floats_at, window.pulled) = (place, edges);
        }
    }
}
