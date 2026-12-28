use serde::{Deserialize, Serialize};

use crate::{DesktopNumber, Grip, Place, state::State};

/// What you hold with the mouse, and where the mouse was then. There's one hand, so there's one of these at most, and only the world has
/// it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Held {
    pub grip: Grip,
    pub mouse: (f64, f64),
    /// Did you drag it to there? A new one, you only took hold of.
    pub dragged: bool,
}

impl Held {
    pub fn is_at(&self, mouse: (f64, f64)) -> bool {
        self.dragged && self.mouse == mouse
    }
}

impl State {
    /// What you hold now. Whatever happens, it's something that you can hold.
    pub fn holding(&self) -> Option<&Grip> {
        self.held.as_ref().map(|held| &held.grip)
    }

    /// Where your hand has this window. That's something else than where it floats: it only gets that when you let go of it there. A tile
    /// hangs in it as big as it was.
    pub(crate) fn in_hand(&self, id: u64) -> Option<Place> {
        let held = self.held.as_ref().filter(|held| held.dragged)?;
        let Grip::Window { id: this, at: (x, y), lifted, .. } = &held.grip else { return None };
        let size = lifted.as_ref().map_or(self.window(id)?.floats_at, |lifted| lifted.place);
        (*this == id).then_some(Place { x: *x, y: *y, ..size })
    }

    /// Are you still busy with something on this desktop? Not when you only took hold of it.
    pub(crate) fn is_busy_on(&self, desktop: DesktopNumber) -> bool {
        let busy = self.held.as_ref().filter(|held| held.dragged && !matches!(held.grip, Grip::Fixed { .. }));
        busy.is_some_and(|held| self.desktop_of(held.grip.window()) == Some(desktop))
    }

    pub(crate) fn hold(&mut self, grip: Option<Grip>, mouse: (f64, f64)) {
        self.let_go();
        self.held = grip.map(|grip| Held { grip, mouse, dragged: false });
    }
}
