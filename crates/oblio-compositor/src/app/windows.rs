use oblio_world::Shape;

use super::{AppWindow, Oblio};

// Which windows there are, and which of them you can see.
impl Oblio {
    pub fn window(&self, id: u64) -> Option<&AppWindow> {
        self.windows.iter().find(|window| window.id == id)
    }

    /// The window in use: the one in front, unless you're typing in something else, like a launcher.
    pub fn in_use(&self) -> Option<u64> {
        self.world.keyboard().filter(|_| self.keyboard_layer().is_none())
    }

    pub fn front(&self) -> Option<&AppWindow> {
        self.window(self.in_use()?)
    }

    pub fn fullscreen_in_front(&self) -> bool {
        self.visible().iter().any(|window| window.frame().shape == Shape::Fullscreen && window.is_drawn())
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
}
