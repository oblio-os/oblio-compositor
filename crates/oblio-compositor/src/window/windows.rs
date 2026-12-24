use smithay::{
    reexports::wayland_server::{Resource, protocol::wl_surface::WlSurface},
    wayland::{compositor::add_pre_commit_hook, shell::xdg::ToplevelSurface},
};

use super::AppWindow;
use crate::app::{Oblio, Owner};

/// The real window behind each number in the world. The world knows them by their numbers, and apps by their surfaces.
#[derive(Default)]
pub struct Windows {
    all: Vec<AppWindow>,
}

impl Windows {
    pub fn get(&self, id: u64) -> Option<&AppWindow> {
        self.all.iter().find(|window| window.id == id)
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut AppWindow> {
        self.all.iter_mut().find(|window| window.id == id)
    }

    /// The window that has this surface.
    pub fn of(&self, surface: &WlSurface) -> Option<&AppWindow> {
        self.all.iter().find(|window| window.surface() == surface)
    }

    pub fn of_mut(&mut self, surface: &WlSurface) -> Option<&mut AppWindow> {
        self.all.iter_mut().find(|window| window.surface() == surface)
    }

    pub(super) fn iter_mut(&mut self) -> impl Iterator<Item = &mut AppWindow> {
        self.all.iter_mut()
    }
}

// How windows come and go.
impl Oblio {
    /// The window in use: the one you used last, unless you're typing in something else, like a launcher.
    pub fn in_use(&self) -> Option<u64> {
        self.world.last_used().filter(|_| self.keyboard_layer().is_none())
    }

    /// An app is making a window. It opens when the app has said what kind of window it is, and asks what it should look like.
    pub fn new_window(&mut self, toplevel: ToplevelSurface) {
        add_pre_commit_hook::<Self, _>(toplevel.wl_surface(), |oblio, _, surface| oblio.window_draws(surface));
        let client = toplevel.wl_surface().client();
        // 0 is never an app.
        let process =
            client.and_then(|client| client.get_credentials(&self.wayland.display).ok()).map_or(0, |app| app.pid);
        self.windows.all.push(AppWindow::new(self.world.create(process), toplevel));
    }

    fn open_window(&mut self, id: u64, fixed_size: bool) {
        let number = self.world.open(id, self.mouse.at.into(), fixed_size);
        self.windows.get_mut(id).into_iter().for_each(|window| window.id = number);
        self.leave_layers();
        self.world_changed();
    }

    /// The app says that a window belongs to another one, like a dialog.
    pub fn learn_owner(&mut self, toplevel: &ToplevelSurface) {
        let owner = toplevel.parent().and_then(|owner| self.windows.of(&owner)).map(|owner| owner.id);
        if let Some(id) = self.windows.of(toplevel.wl_surface()).map(|window| window.id) {
            self.world.set_owner(id, owner);
            self.world_changed();
        }
    }

    pub fn window_closed(&mut self, surface: &WlSurface) {
        if let Some(id) = self.windows.of(surface).map(|window| window.id) {
            self.windows.all.retain(|window| window.id != id);
            self.world.close(id);
            self.stop_waiting(id);
            self.world_changed();
        }
    }

    /// Only a question: the app closes the window itself, maybe after asking you to save something.
    pub fn ask_to_close(&self, id: u64) {
        if let Some(window) = self.windows.get(id) {
            window.toplevel.send_close();
        }
    }

    /// An app drew something new, or it has a question. For a new window, that's how big it should be.
    pub fn window_has_news(&mut self, surface: &WlSurface) {
        let Some(Owner::Window(id)) = self.owner(surface) else { return };
        let Some(window) = self.windows.get_mut(id) else { return };
        if window.surface() == surface {
            window.agreement.picture_shows();
        }
        let (asks, fixed_size) = (!window.toplevel.is_initial_configure_sent(), window.has_fixed_size());
        // Where a window is follows what its app has really drawn, and not what we asked it. So the world has to know.
        if self.world.learn(id, window.needs(), window.drawn()) {
            self.look_again();
        }
        if asks {
            self.open_window(id, fixed_size);
        }
        self.tell_app_its_first_state(surface);
    }
}
