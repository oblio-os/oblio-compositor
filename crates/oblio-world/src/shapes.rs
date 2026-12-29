use crate::{Shape, state::State, windows::Window};

// Tiled, floating, maximised or fullscreen. After the last two, a window is what it was before.
impl State {
    /// The shape a window should have. Its app may still have to draw it.
    pub fn shape(&self, id: u64) -> Shape {
        self.window(id).map(|window| self.shape_of(window)).unwrap_or_default()
    }

    pub(crate) fn shape_of(&self, window: &Window) -> Shape {
        match window {
            Window { fullscreen: true, .. } => Shape::Fullscreen,
            Window { maximised: true, .. } => Shape::Maximised,
            _ if self.is_tiled(window.id()) => Shape::Tiled,
            _ => Shape::Normal,
        }
    }

    pub(crate) fn maximise(&mut self, id: u64, on: bool) {
        self.window_mut(id).into_iter().for_each(|window| window.maximised = on);
    }

    pub(crate) fn fullscreen(&mut self, id: u64, on: bool) {
        self.window_mut(id).into_iter().for_each(|window| window.fullscreen = on);
    }

    /// Maximise a window, or back to how it was. From fullscreen you see what you asked for: maximised.
    pub(crate) fn switch_maximised(&mut self, id: u64) {
        let on = self.shape(id) != Shape::Maximised;
        self.fullscreen(id, false);
        self.maximise(id, on);
    }

    /// Only the app and nothing else, or back to how it was.
    pub(crate) fn switch_fullscreen(&mut self, id: u64) {
        self.fullscreen(id, self.shape(id) != Shape::Fullscreen);
    }

    /// Tile a window, or let it float. Each way it adapts to what's there now, from where you see it. From maximised or fullscreen
    /// you see what you asked for.
    pub(crate) fn switch_tiled(&mut self, id: u64) {
        if self.is_tiled(id) {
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

    /// New windows on this desktop are tiled from now on, or they float. The ones that are there stay as they are, until you pull one
    /// loose.
    pub(crate) fn switch_mode(&mut self) {
        let desktop = self.desktops.get_mut(self.desktop());
        desktop.tiles_new_windows = !desktop.tiles_new_windows;
    }
}
