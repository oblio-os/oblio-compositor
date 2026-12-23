use oblio_world::{Edges, Place, Shape};
use smithay::utils::{Logical, Point};

use crate::app::Oblio;

/// A window that follows the pointer until you let go.
pub enum Drag {
    Move {
        window: u64,
        /// Where on the window you hold it.
        hold: Point<f64, Logical>,
    },
    Resize {
        window: u64,
        edges: Edges,
        /// Where the window and the pointer were at the start.
        from: Place,
        mouse: Point<f64, Logical>,
    },
}

// A window that fills the screen can't be dragged. It has to be made smaller first.
impl Oblio {
    pub fn start_move(&mut self, window: u64) {
        if self.world.shape(window) == Shape::Normal
            && let Some(place) = self.world.place(window)
        {
            let corner = Point::from((place.x, place.y)).to_f64();
            self.drag = Some(Drag::Move { window, hold: self.mouse - corner });
        }
    }

    pub fn start_resize(&mut self, window: u64, edges: Edges) {
        if self.world.shape(window) == Shape::Normal
            && let Some(from) = self.window(window).and_then(|window| self.shown(window))
        {
            self.drag = Some(Drag::Resize { window, edges, from, mouse: self.mouse });
            self.drag_along();
        }
    }

    /// Resize from anywhere on the window.
    pub(super) fn start_resize_here(&mut self, window: u64) {
        if let Some(place) = self.window(window).and_then(|window| self.shown(window)) {
            let mouse = self.mouse.to_i32_floor::<i32>();
            self.start_resize(window, place.nearest_edges(mouse.x, mouse.y));
        }
    }

    /// The pointer moved, so the window or the edge you hold does too.
    pub(super) fn drag_along(&mut self) {
        match self.drag {
            Some(Drag::Move { window, hold }) => {
                let corner = (self.mouse - hold).to_i32_round::<i32>();
                self.world.move_window(window, corner.x, corner.y);
            }
            Some(Drag::Resize { window, edges, from, mouse }) => {
                let by = (self.mouse - mouse).to_i32_round::<i32>();
                self.world.resize_window(window, from, edges, (by.x, by.y), self.smallest(window));
            }
            None => return,
        }
        self.changed = true;
    }

    pub fn is_resizing(&self, id: u64) -> bool {
        matches!(self.drag, Some(Drag::Resize { window, .. }) if window == id)
    }
}
