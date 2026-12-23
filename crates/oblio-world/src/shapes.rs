use crate::{Shape, World};

// How much of the screen a window fills. What it had before is always kept.
impl World {
    /// The shape a window should have. Its app may still have to draw it.
    pub fn shape(&self, id: u64) -> Shape {
        self.window(id).map(|window| window.shape()).unwrap_or_default()
    }

    pub fn maximise(&mut self, id: u64, on: bool) {
        if let Some(window) = self.window_mut(id) {
            window.maximised = on;
        }
    }

    pub fn fullscreen(&mut self, id: u64, on: bool) {
        if let Some(window) = self.window_mut(id) {
            window.fullscreen = on;
        }
    }

    /// Maximise a window, or back to how it was. From fullscreen you see what you asked for: maximised.
    pub fn switch_maximised(&mut self, id: u64) {
        let on = self.shape(id) != Shape::Maximised;
        self.fullscreen(id, false);
        self.maximise(id, on);
    }

    /// Only the app and nothing else, or back to how it was.
    pub fn switch_fullscreen(&mut self, id: u64) {
        self.fullscreen(id, self.shape(id) != Shape::Fullscreen);
    }

    /// Tile a window, or let it float. Each way it comes back to where it was. From maximised or fullscreen you see what you
    /// asked for.
    pub fn switch_tiled(&mut self, id: u64) {
        let Some(window) = self.window_mut(id) else { return };
        window.tiled = !window.tiled;
        (window.maximised, window.fullscreen) = (false, false);

        // The first time, it gets part of the tile that was used last, split along its longer side.
        let desktop = window.desktop;
        let tiled = |other: &u64| {
            let here = self.window(*other).is_some_and(|window| window.tiled && window.desktop == desktop);
            here && *other != id && !self.is_minimised(*other)
        };
        let next_to = self.recent.iter().rev().copied().find(tiled);
        let split = next_to.and_then(|other| self.tile(other)).unwrap_or(self.room);
        self.desktops.entry(desktop).or_default().tiles.add(id, next_to, split.width >= split.height);
    }

    /// New windows on this desktop are tiled from now on, or they float. The ones that are there stay as they are.
    pub fn switch_mode(&mut self) {
        let desktop = self.desktops.entry(self.desktop).or_default();
        desktop.tiles_new_windows = !desktop.tiles_new_windows;
    }
}
