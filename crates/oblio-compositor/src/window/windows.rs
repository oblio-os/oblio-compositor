use smithay::{
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    wayland::{compositor::add_pre_commit_hook, shell::xdg::ToplevelSurface},
};

use super::AppWindow;
use crate::app::{Oblio, Owner};

// Which windows there are. The world knows them by their numbers, and apps by their surfaces.
impl Oblio {
    pub fn window(&self, id: u64) -> Option<&AppWindow> {
        self.windows.iter().find(|window| window.id == id)
    }

    /// The window that has this surface.
    pub fn window_of(&self, surface: &WlSurface) -> Option<&AppWindow> {
        self.windows.iter().find(|window| window.surface() == surface)
    }

    pub fn window_of_mut(&mut self, surface: &WlSurface) -> Option<&mut AppWindow> {
        self.windows.iter_mut().find(|window| window.surface() == surface)
    }

    /// The window in use: the one you used last, unless you're typing in something else, like a launcher.
    pub fn in_use(&self) -> Option<u64> {
        self.world.last_used().filter(|_| self.keyboard_layer().is_none())
    }

    /// An app opened a window. What it should look like, the app hears when it asks.
    pub fn new_window(&mut self, toplevel: ToplevelSurface) {
        add_pre_commit_hook::<Self, _>(toplevel.wl_surface(), |oblio, _, surface| oblio.window_draws(surface));
        self.windows.push(AppWindow::new(self.world.open(self.mouse.at.into()), toplevel));
        self.leave_layers();
        self.world_changed();
    }

    pub fn window_closed(&mut self, surface: &WlSurface) {
        if let Some(id) = self.window_of(surface).map(|window| window.id) {
            self.windows.retain(|window| window.id != id);
            self.world.close(id);
            self.stop_waiting(id);
            self.world_changed();
        }
    }

    /// Only a question: the app closes the window itself, maybe after asking you to save something.
    pub fn ask_to_close(&self, id: u64) {
        if let Some(window) = self.window(id) {
            window.toplevel.send_close();
        }
    }

    /// An app drew something new, or it has a question. For a new window, that's how big it should be.
    pub fn window_has_news(&mut self, surface: &WlSurface) {
        let Some(Owner::Window(id)) = self.owner(surface) else { return };
        let Some(window) = self.windows.iter_mut().find(|window| window.id == id) else { return };
        if window.surface() == surface {
            window.agreement.picture_shows();
        }
        // Where a window is follows what its app has really drawn, and not what we asked it. So the world has to know.
        if self.world.learn(id, window.needs(), window.drawn()) {
            self.look_again();
        }
        self.tell_app_its_first_state(surface);
    }
}
