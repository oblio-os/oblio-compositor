use oblio_world::Deal;
use smithay::{
    reexports::wayland_server::protocol::wl_surface::WlSurface, utils::Serial, wayland::shell::xdg::ToplevelSurface,
};

use super::{AppWindow, Now};

/// The real window behind each number in the world. The world knows them by their numbers, and apps by their surfaces.
#[derive(Default)]
pub struct Windows {
    all: Vec<AppWindow>,
}

impl Windows {
    pub fn open(&mut self, id: u64, toplevel: ToplevelSurface) {
        self.all.push(AppWindow::new(id, toplevel));
    }

    /// It's gone. Returns the number that it had.
    pub fn close(&mut self, surface: &WlSurface) -> Option<u64> {
        let at = self.all.iter().position(|window| window.surface() == surface)?;
        Some(self.all.remove(at).id())
    }

    /// After a restart, a window gets the number back that it had before.
    pub fn renumber(&mut self, id: u64, number: u64) {
        self.get_mut(id).into_iter().for_each(|window| window.id = number);
    }

    pub fn iter(&self) -> impl Iterator<Item = &AppWindow> {
        self.all.iter()
    }

    pub fn get(&self, id: u64) -> Option<&AppWindow> {
        self.all.iter().find(|window| window.id() == id)
    }

    fn get_mut(&mut self, id: u64) -> Option<&mut AppWindow> {
        self.all.iter_mut().find(|window| window.id() == id)
    }

    /// The window that has this surface.
    pub fn of(&self, surface: &WlSurface) -> Option<&AppWindow> {
        self.all.iter().find(|window| window.surface() == surface)
    }

    fn of_mut(&mut self, surface: &WlSurface) -> Option<&mut AppWindow> {
        self.all.iter_mut().find(|window| window.surface() == surface)
    }
}

// What their apps say.
impl Windows {
    /// The app asks something about its window, and it gets an answer, also when nothing changes. This is the window's number.
    pub fn asks(&mut self, surface: &WlSurface) -> Option<u64> {
        let window = self.of_mut(surface)?;
        window.wants_answer = true;
        Some(window.id())
    }

    /// The app got our message, so it may get the next one.
    pub fn answered(&mut self, surface: &WlSurface, message: Serial) {
        self.of_mut(surface).into_iter().for_each(|window| window.agreement.answered(message));
    }

    /// The app has a new picture, and nobody has seen it yet. Returns the window and what it's for, if that's something new.
    pub fn picture_comes(&mut self, surface: &WlSurface) -> Option<(u64, Deal)> {
        let window = self.of_mut(surface)?;
        Some((window.id(), window.picture_comes()?))
    }

    /// From now on you see it.
    pub fn picture_shows(&mut self, surface: &WlSurface) {
        self.of_mut(surface).into_iter().for_each(|window| window.agreement.picture_shows());
    }

    /// The picture that's there now is also right for this.
    pub fn keep_picture_for(&mut self, id: u64, deal: Deal) {
        self.get_mut(id).into_iter().for_each(|window| window.agreement.keep_picture_for(deal));
    }
}

// What their apps hear.
impl Windows {
    /// Every app hears what's new about its window. One that hasn't answered yet gets the newest state later, instead of a pile of old
    /// ones. Returns the windows that need no new picture for it.
    pub fn tell(&mut self, now: impl Fn(u64) -> Option<Now>) -> Vec<(u64, Deal)> {
        let ready = self.all.iter_mut().filter(|window| window.is_open() && !window.agreement.is_waiting());
        ready
            .filter_map(|window| {
                let (id, now) = (window.id(), now(window.id())?);
                window.tell(now).then_some((id, now.deal))
            })
            .collect()
    }

    /// A new window waits for its first state before it draws anything.
    pub fn tell_new(&mut self, id: u64, now: Now) {
        if let Some(window) = self.get_mut(id) {
            window.wants_answer = true;
            window.tell(now);
        }
    }
}
