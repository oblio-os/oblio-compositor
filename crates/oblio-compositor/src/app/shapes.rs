use oblio_world::Shape;

use super::Oblio;

// Shortcuts, title bar buttons and the apps' own buttons all end up here.
impl Oblio {
    pub fn minimise(&mut self, id: u64) {
        self.world.minimise(id);
        self.let_go();
    }

    /// Maximise a window, or back to how it was.
    pub fn switch_maximised(&mut self, id: u64) {
        let on = self.world.shape(id) != Shape::Maximised;
        // From fullscreen you see what you asked for: maximised.
        self.world.fullscreen(id, false);
        self.world.maximise(id, on);
        self.let_go();
    }

    /// Only the app and nothing else, or back to how it was.
    pub fn switch_fullscreen(&mut self, id: u64) {
        self.world.fullscreen(id, self.world.shape(id) != Shape::Fullscreen);
        self.let_go();
    }

    /// Tile the windows on this desktop, or let them float again.
    pub fn switch_tiled(&mut self) {
        self.world.switch_tiled();
        self.let_go();
    }

    /// A window you're dragging would jump back to the mouse, and a menu would be in the wrong place.
    fn let_go(&mut self) {
        self.mouse.held = None;
        self.close_menu();
        self.world_changed();
    }
}
