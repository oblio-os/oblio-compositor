use oblio_world::{Edges, Place, Shape};
use smithay::{
    input::pointer::{Focus, GrabStartData},
    utils::{Logical, Point, Serial},
};

use super::grab::OurClick;
use crate::{app::Oblio, title_bar::Button};

/// How far you pull a maximised window before it comes loose, in pixels.
const PULL: f64 = 8.0;

/// What you hold until you let go of the mouse button.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Held {
    Window {
        id: u64,
        /// Where on the window you hold it.
        spot: Point<f64, Logical>,
    },
    /// A maximised window. It comes loose when you really pull it, not from a click.
    Maximised { id: u64, mouse: Point<f64, Logical> },
    Edge {
        id: u64,
        edges: Edges,
        /// Where the window and the mouse were at the start.
        from: Place,
        mouse: Point<f64, Logical>,
    },
    /// A button on a title bar.
    Button(u64, Button),
}

impl Held {
    pub fn window(self) -> u64 {
        match self {
            Self::Window { id, .. } | Self::Maximised { id, .. } | Self::Edge { id, .. } | Self::Button(id, _) => id,
        }
    }
}

// Only a floating window can be moved and resized. One that fills the screen has to be made smaller first.
impl Oblio {
    pub(super) fn by_its_window(&self, id: u64) -> Option<Held> {
        let (mouse, place) = (self.mouse.at, self.world.place(id)?);
        match self.world.shape(id) {
            Shape::Normal => Some(Held::Window { id, spot: mouse - Point::from((place.x, place.y)).to_f64() }),
            Shape::Maximised => Some(Held::Maximised { id, mouse }),
            Shape::Tiled | Shape::Fullscreen => None,
        }
    }

    pub(super) fn by_its_edge(&self, id: u64, edges: Edges) -> Option<Held> {
        let window = self.window(id).filter(|_| self.world.shape(id) == Shape::Normal)?;
        Some(Held::Edge { id, edges, from: self.shown(window)?, mouse: self.mouse.at })
    }

    /// The edge or corner that belongs to this part of the window.
    pub(super) fn by_its_nearest_edge(&self, id: u64) -> Option<Held> {
        let mouse = self.mouse.at.to_i32_floor::<i32>();
        self.by_its_edge(id, self.shown(self.window(id)?)?.nearest_edges(mouse.x, mouse.y))
    }

    /// An app says that you're dragging its window. The click was the app's, and from now on it's ours.
    pub fn move_for_app(&mut self, id: u64, click: Serial) {
        self.take_from_app(self.by_its_window(id), click);
    }
    pub fn resize_for_app(&mut self, id: u64, edges: Edges, click: Serial) {
        self.take_from_app(self.by_its_edge(id, edges), click);
    }

    fn take_from_app(&mut self, held: Option<Held>, click: Serial) {
        if let (Some(held), Some(start)) = (held, self.wayland.pointer.grab_start_data()) {
            self.hold(Some(held), start.button, click);
        }
    }

    /// This click is ours until you let go, also when you hold nothing with it. No app hears of it.
    pub(super) fn hold(&mut self, held: Option<Held>, button: u32, click: Serial) {
        let start = GrabStartData { focus: None, button, location: self.mouse.at };
        let pointer = self.wayland.pointer.clone();
        pointer.set_grab(self, OurClick(start), click, Focus::Clear);
        self.mouse.held = held;
        self.drag_along();
        self.changed = true;
    }

    /// The mouse moved, so what you hold does too.
    pub(super) fn drag_along(&mut self) {
        match self.mouse.held {
            Some(Held::Window { id, spot }) => {
                let corner = (self.mouse.at - spot).to_i32_round::<i32>();
                self.world.move_window(id, corner.x, corner.y);
            }
            Some(Held::Maximised { id, mouse }) => {
                let pulled = self.mouse.at - mouse;
                if pulled.x.hypot(pulled.y) < PULL {
                    return;
                }
                let spot = self.world.pull_loose(id, self.mouse.at.into());
                self.mouse.held = spot.map(|spot| Held::Window { id, spot: spot.into() });
            }
            Some(Held::Edge { id, edges, from, mouse }) => {
                let by = (self.mouse.at - mouse).to_i32_round::<i32>();
                self.world.resize_window(id, from, edges, (by.x, by.y), self.smallest(id));
            }
            Some(Held::Button(..)) | None => return,
        }
        self.changed = true;
    }

    pub fn is_resizing(&self, window: u64) -> bool {
        matches!(self.mouse.held, Some(Held::Edge { id, .. }) if id == window)
    }
}
