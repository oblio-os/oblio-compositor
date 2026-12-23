use std::collections::BTreeMap;

use crate::{Edges, Place, Shape, World, tiles::Pull};

/// How far you pull a maximised window before it comes loose, in pixels.
const LOOSE: f64 = 8.0;

/// What you hold of a window with the mouse. Only the world makes one, so there's never one for something you can't do.
#[derive(Clone, Debug, PartialEq)]
pub enum Grip {
    /// All of a floating window. The spot is where on it you hold it.
    Window { id: u64, spot: (f64, f64) },
    /// A maximised window. It comes loose when you really pull it, not from a click. This is where the mouse was.
    Maximised { id: u64, mouse: (f64, f64) },
    /// Some of its edges.
    Edges {
        id: u64,
        edges: Edges,
        /// Where the window and the mouse were at the start.
        from: Place,
        mouse: (f64, f64),
        /// The tiles that the room was divided between at the start. None for a floating window.
        tiles: Vec<u64>,
    },
}

impl Grip {
    pub fn window(&self) -> u64 {
        match self {
            Self::Window { id, .. } | Self::Maximised { id, .. } | Self::Edges { id, .. } => *id,
        }
    }

    /// The edges you hold, if that's what you hold.
    pub fn edges(&self) -> Option<Edges> {
        if let Self::Edges { edges, .. } = self { Some(*edges) } else { None }
    }
}

// Moving and resizing with the mouse: grab something, and drag it for as long as you hold it.
impl World {
    /// Only a floating window can be moved. A maximised one floats again when you pull it.
    pub fn grab(&self, id: u64, mouse: (f64, f64)) -> Option<Grip> {
        let window = self.window(id)?;
        match window.drawn_shape().filter(|shape| *shape == window.shape())? {
            Shape::Normal => {
                let place = self.place(id)?;
                Some(Grip::Window { id, spot: (mouse.0 - f64::from(place.x), mouse.1 - f64::from(place.y)) })
            }
            Shape::Maximised => Some(Grip::Maximised { id, mouse }),
            Shape::Tiled | Shape::Fullscreen => None,
        }
    }

    pub fn grab_edges(&self, id: u64, edges: Edges, mouse: (f64, f64)) -> Option<Grip> {
        let edges = edges.and(self.edges_to_pull(id))?;
        Some(Grip::Edges { id, edges, from: self.shown(id)?, mouse, tiles: self.neighbours(id) })
    }

    /// The edge or corner that belongs to this part of the window.
    pub fn grab_nearest_edges(&self, id: u64, mouse: (f64, f64)) -> Option<Grip> {
        let (place, x, y) = (self.shown(id)?, mouse.0.floor() as i32, mouse.1.floor() as i32);
        let edges = match self.shape(id) {
            Shape::Tiled => place.nearest_of(self.edges_to_pull(id), x, y),
            _ => place.nearest_edges(x, y),
        };
        self.grab_edges(id, edges, mouse)
    }

    /// Can you still hold this? Not when you can't see the window any more, or when it's not what you grabbed: it got another
    /// shape, or the tiles are divided in another way.
    pub fn is_held(&self, grip: &Grip) -> bool {
        let id = grip.window();
        let shape = self.shape(id);
        self.visible().contains(&id)
            && match grip {
                Grip::Window { .. } => shape == Shape::Normal,
                Grip::Maximised { .. } => shape == Shape::Maximised,
                Grip::Edges { tiles, .. } => !shape.fills_the_screen() && self.neighbours(id) == *tiles,
            }
    }

    /// The mouse is here now, so what you hold goes along. Returns what you hold after that, which can be nothing.
    pub fn drag(&mut self, grip: Grip, mouse: (f64, f64)) -> Option<Grip> {
        if !self.is_held(&grip) {
            return None;
        }
        match &grip {
            Grip::Window { id, spot } => self.move_window(*id, mouse, *spot),
            Grip::Maximised { id, mouse: start } => {
                if (mouse.0 - start.0).hypot(mouse.1 - start.1) >= LOOSE {
                    return self.pull_loose(*id, mouse);
                }
            }
            Grip::Edges { id, edges, from, mouse: start, tiles } => {
                let by = ((mouse.0 - start.0).round() as i32, (mouse.1 - start.1).round() as i32);
                if tiles.is_empty() {
                    self.pull_window(*id, *from, *edges, by);
                } else {
                    self.pull_tile(*id, *from, *edges, by, tiles);
                }
            }
        }
        Some(grip)
    }

    fn neighbours(&self, id: u64) -> Vec<u64> {
        if self.shape(id) == Shape::Tiled { self.tiled_with(id) } else { Vec::new() }
    }

    /// This spot of the window is under the mouse.
    fn move_window(&mut self, id: u64, mouse: (f64, f64), spot: (f64, f64)) {
        if let Some(window) = self.window_mut(id) {
            window.floats_at.x = (mouse.0 - spot.0).round() as i32;
            window.floats_at.y = (mouse.1 - spot.1).round() as i32;
        }
        // It stops where you can still reach it, also for the next time.
        if let Some(place) = self.place(id)
            && let Some(window) = self.window_mut(id)
        {
            window.floats_at = place;
        }
    }

    /// A maximised window gets its own size back, right under the mouse. You hold the same part of it as before, so a title bar
    /// stays in your hand. A tiled one goes back to its tile, and out of your hand.
    fn pull_loose(&mut self, id: u64, mouse: (f64, f64)) -> Option<Grip> {
        self.maximise(id, false);
        if self.shape(id) != Shape::Normal {
            return None;
        }
        let (room, own) = (self.room, self.window(id)?.floats_at);
        let along = |mouse: f64, start: i32, length: i32, size: i32| {
            (mouse - f64::from(start)) * f64::from(size) / f64::from(length.max(1))
        };
        let spot = (along(mouse.0, room.x, room.width, own.width), along(mouse.1, room.y, room.height, own.height));
        self.move_window(id, mouse, spot);
        Some(Grip::Window { id, spot })
    }

    fn pull_window(&mut self, id: u64, from: Place, edges: Edges, by: (i32, i32)) {
        let place = from.pulled(edges, by, self.smallest(id), self.room);
        if let Some(window) = self.window_mut(id) {
            (window.floats_at, window.pulled) = (place, edges);
        }
    }

    /// Move the lines between a tile and its neighbours.
    fn pull_tile(&mut self, id: u64, from: Place, edges: Edges, by: (i32, i32), tiles: &[u64]) {
        let smallest: BTreeMap<u64, (i32, i32)> = tiles.iter().map(|id| (*id, self.smallest(*id))).collect();
        let space = self.tiled_space(tiles);
        let desktop = self.desktop_of(id).and_then(|desktop| self.desktops.get_mut(&desktop));
        let Some(desktop) = desktop else { return };
        let (x, y) = (from.x + by.0, from.y + by.1);
        for (pulled, sideways, far, to) in [
            (edges.left, true, false, x),
            (edges.right, true, true, x + from.width),
            (edges.top, false, false, y),
            (edges.bottom, false, true, y + from.height),
        ] {
            if pulled {
                desktop.tiles.pull(Pull { window: id, sideways, far, to }, space, &smallest);
            }
        }
    }
}
