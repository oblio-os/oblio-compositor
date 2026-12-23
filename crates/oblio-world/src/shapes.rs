use crate::{Shape, World};

// Tiled, floating, maximised or fullscreen. After the last two, a window is what it was before.
impl World {
    /// The shape a window should have. Its app may still have to draw it.
    pub fn shape(&self, id: u64) -> Shape {
        self.window(id).map(|window| window.shape()).unwrap_or_default()
    }

    pub fn maximise(&mut self, id: u64, on: bool) {
        if let Some(window) = self.window_mut(id) {
            window.maximised = on;
            let desktop = window.desktop;
            self.make_way(desktop);
        }
    }

    pub fn fullscreen(&mut self, id: u64, on: bool) {
        if let Some(window) = self.window_mut(id) {
            window.fullscreen = on;
            let desktop = window.desktop;
            self.make_way(desktop);
        }
    }

    /// What you use is never hidden: the windows that you used before it make way. A fullscreen one gets maximised, whatever comes.
    /// A maximised one goes back to its own place for a tile, because that's behind it, and for the next one that you maximise.
    pub(crate) fn make_way(&mut self, desktop: u64) {
        let here = |id: &u64| self.desktop_of(*id) == Some(desktop) && !self.is_minimised(*id);
        let last_used_first: Vec<u64> = self.recent.iter().rev().copied().filter(here).collect();
        let mut needs_the_tiled_space = false;
        for (at, id) in last_used_first.into_iter().enumerate() {
            let Some(window) = self.window_mut(id) else { continue };
            if window.fullscreen && at > 0 {
                (window.fullscreen, window.maximised) = (false, true);
            }
            window.maximised &= !needs_the_tiled_space;
            needs_the_tiled_space |= matches!(window.shape(), Shape::Tiled | Shape::Maximised);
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

    /// Tile a window, or let it float. Each way it adapts to what's there now, from where you see it. From maximised or fullscreen
    /// you see what you asked for.
    pub fn switch_tiled(&mut self, id: u64) {
        if self.window(id).is_some_and(|window| window.tiled) {
            self.let_float(id);
        } else {
            // It lands on the tile that its middle is on.
            let middle = self.window(id).map(|window| self.floating(window).middle());
            middle.into_iter().for_each(|middle| self.tile_at(id, middle));
        }
        self.maximise(id, false);
        self.fullscreen(id, false);
    }

    /// It keeps the middle of its tile, and has the size that it floated with last.
    fn let_float(&mut self, id: u64) {
        let (tile, space) = (self.tile(id), self.window_space);
        self.untile(id);
        if let (Some(tile), Some(window)) = (tile, self.window_mut(id)) {
            window.floats_at = window.floats_at.around(tile.middle()).within(space);
        }
    }

    /// New windows on this desktop are tiled from now on, or they float. The ones that are there stay as they are.
    pub fn switch_mode(&mut self) {
        let desktop = self.desktops.entry(self.desktop).or_default();
        desktop.tiles_new_windows = !desktop.tiles_new_windows;
    }
}
