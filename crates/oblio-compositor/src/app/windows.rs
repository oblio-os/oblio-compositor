// How windows come and go. Apps talk about a surface, the world about a number.

use oblio_world::Event;
use smithay::{
    reexports::wayland_server::{Resource, protocol::wl_surface::WlSurface},
    wayland::shell::xdg::ToplevelSurface,
};

use super::Oblio;
use crate::{popup::Owner, window::Now};

impl Oblio {
    /// The window in use: the one you used last, unless you're typing in something else, like a launcher.
    pub fn in_use(&self) -> Option<u64> {
        self.world.last_used().filter(|_| self.layers.in_use().is_none())
    }

    /// An app is making a window. It opens when the app has said what kind of window it is, and asks what it should look like.
    pub(super) fn new_window(&mut self, toplevel: ToplevelSurface) {
        let client = toplevel.wl_surface().client();
        // 0 is never an app.
        let process =
            client.and_then(|client| client.get_credentials(&self.wayland.display).ok()).map_or(0, |app| app.pid);
        self.windows.open(self.world.create(process), toplevel);
    }

    pub(super) fn window_closed(&mut self, surface: &WlSurface) {
        if let Some(id) = self.windows.close(surface) {
            self.world.happens(Event::Closed(id));
            // Its app can still be waiting for us to take its last picture.
            self.show_waiting(|window| window == id);
        }
    }

    /// An app drew something new, or it has a question. For a new window, that's how big it should be.
    pub(super) fn window_has_news(&mut self, surface: &WlSurface) {
        let Some(Owner::Window(id)) = self.owner(surface) else { return };
        self.windows.picture_shows(surface);
        self.learn(id);
        if self.windows.get(id).is_some_and(|window| !window.is_open()) {
            self.open_window(id);
        }
    }

    fn open_window(&mut self, id: u64) {
        let fixed_size = self.windows.get(id).is_some_and(|window| window.has_fixed_size());
        let number = self.world.open(id, self.mouse.at().into(), fixed_size);
        self.windows.renumber(id, number);
        self.layers.leave();
        if let Some(deal) = self.world.deal(number) {
            let in_use = self.in_use() == Some(number);
            self.windows.tell_new(number, Now { deal, in_use, resizing: false, awake: true });
        }
    }

    /// Where a window is follows what its app has really drawn, and not what we asked it. So the world has to know. Returns whether that's
    /// news.
    pub(super) fn learn(&mut self, id: u64) -> bool {
        let window = self.windows.get(id);
        window.is_some_and(|window| self.world.learn(id, window.needs(), window.drawn()))
    }

    /// The app says that a window belongs to another one, like a dialog.
    pub(super) fn learn_owner(&mut self, toplevel: &ToplevelSurface) {
        let owner = toplevel.parent().and_then(|owner| self.windows.of(&owner)).map(|owner| owner.id());
        if let Some(window) = self.windows.of(toplevel.wl_surface()) {
            self.world.happens(Event::HasOwner(window.id(), owner));
        }
    }

    /// The app told us its name or a new title.
    pub(super) fn learn_names(&mut self, surface: &WlSurface) {
        if let Some(window) = self.windows.of(surface) {
            self.world.set_app(window.id(), window.app());
            self.world.set_title(window.id(), window.title());
        }
    }

    /// Tell the apps what changed. Returns whether we learned something from it, so that there can be more to tell.
    pub(super) fn tell_apps_their_state(&mut self) -> bool {
        let (world, in_use, awake) = (&self.world, self.in_use(), self.world.awake());
        let resizing = world.holding().filter(|grip| grip.edges().is_some()).map(|grip| grip.window());
        let now = |id| {
            let (in_use, resizing) = (in_use == Some(id), resizing == Some(id));
            Some(Now { deal: world.deal(id)?, in_use, resizing, awake: awake.contains(&id) })
        };
        let mut news = false;
        for (id, deal) in self.windows.tell(now) {
            if self.world.has_ready(id, deal) {
                news |= self.together.wait_without_picture(id, deal);
            } else {
                self.windows.keep_picture_for(id, deal);
                news |= self.learn(id);
            }
        }
        news
    }
}
