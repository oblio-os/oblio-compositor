use smithay::{reexports::wayland_server::protocol::wl_surface::WlSurface, wayland::compositor::get_parent};

use super::{AppWindow, Oblio};

// Which windows there are, and which of them you can see.
impl Oblio {
    pub fn window(&self, id: u64) -> Option<&AppWindow> {
        self.windows.iter().find(|window| window.id == id)
    }

    /// The window in front, if this desktop has one.
    pub fn front(&self) -> Option<&AppWindow> {
        self.window(self.world.keyboard()?)
    }

    /// The windows you can see, the one in front first. What's behind a window that fills the screen isn't one of them: nobody
    /// draws it, and its app can rest. That starts when the app has drawn it that big, not when we ask it to.
    pub fn visible(&self) -> Vec<&AppWindow> {
        let mut windows: Vec<&AppWindow> =
            self.world.on_screen().into_iter().filter_map(|id| self.window(id)).collect();
        let covers = |window: &&AppWindow| window.frame().shape.fills_the_screen() && window.is_drawn();
        if let Some(front) = windows.iter().position(covers) {
            windows.truncate(front + 1);
        }
        windows
    }

    /// Is this a part of a window that you can't see now?
    pub fn is_hidden(&self, surface: &WlSurface) -> bool {
        let mut root = surface.clone();
        while let Some(parent) = get_parent(&root) {
            root = parent;
        }
        let window = self.windows.iter().find(|window| *window.surface.wl_surface() == root);
        window.is_some_and(|window| self.visible().iter().all(|visible| visible.id != window.id))
    }
}
