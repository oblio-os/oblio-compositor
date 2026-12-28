use std::mem;

use crate::{Drawn, Place, Shape, state::State, windows::Window};

// Windows that come and go, and what their apps say about them.
impl State {
    pub(crate) fn create(&mut self, process: i32) {
        self.windows.create(process, self.desktop());
    }

    /// Now the window opens. A normal one comes on this desktop, where the mouse is, tiled or floating: whichever this desktop does
    /// with new windows. A dialog always floats, over the window it belongs to. One that can't change its size floats too.
    pub(crate) fn open(&mut self, id: u64, mouse: (f64, f64), fixed_size: bool) {
        let mouse = (mouse.0.round() as i32, mouse.1.round() as i32);
        let Some(owner) = self.window(id).filter(|_| !self.used.is_open(id)).map(Window::owner) else {
            return;
        };
        if let Some(old) = self.was_here_as(id) {
            return self.welcome_back(id, old);
        }
        // When its owner is minimised or on another desktop, a dialog waits there with it.
        let desktop = owner.and_then(|owner| self.desktop_of(owner)).unwrap_or(self.desktop());
        let place = self.new_place(mouse);
        let place = self.place_over_owner(id, place).unwrap_or(place);
        if let Some(window) = self.window_mut(id) {
            (window.desktop, window.floats_at) = (desktop, place);
        }
        let floats = owner.is_some() || fixed_size;
        if !floats && self.desktops.get(desktop).tiles_new_windows {
            self.tile_new_window(id, mouse);
        }
        self.used.now(id);
    }

    /// A window is gone. Its dialogs belong to the next one up.
    pub(crate) fn close(&mut self, id: u64) {
        self.untile(id);
        let owner = self.window(id).and_then(Window::owner);
        self.windows.remove(id, owner);
        self.used.forget(id);
    }

    /// An app told us its name. That can be after its window opened.
    pub(crate) fn set_app(&mut self, id: u64, app: String) {
        self.window_mut(id).into_iter().for_each(|window| window.app = app.clone());
    }

    pub(crate) fn set_title(&mut self, id: u64, title: String) {
        self.window_mut(id).into_iter().for_each(|window| window.title = title.clone());
    }

    pub(crate) fn draws_its_own_bar(&mut self, id: u64, its_own: bool) {
        self.window_mut(id).into_iter().for_each(|window| window.draws_its_own_bar = its_own);
    }

    pub(crate) fn learn(&mut self, id: u64, needs: (i32, i32), drawn: Option<Drawn>) {
        let space = self.window_space;
        let Some(window) = self.window_mut(id) else { return };
        let floats = drawn.filter(|drawn| drawn.deal.frame.shape == Shape::Normal);
        let returning = if drawn.is_some() { window.returning.take() } else { window.returning };
        window.needs = needs;
        match (mem::replace(&mut window.drawn, drawn), floats) {
            // Its first picture can have another size than we thought. Then it's still around the same middle, and never bigger than
            // the space for windows, or you couldn't reach its buttons. One that comes back has its place already.
            (None, Some(Drawn { deal, size })) if returning.is_none() => {
                let (width, height) = deal.frame.around(size);
                let (width, height) = (width.min(space.width), height.min(space.height));
                let middle = window.floats_at.middle();
                window.floats_at = Place { width, height, ..window.floats_at }.around(middle).within(space);
            }
            // The first picture for what we asked can be a bit off, because the app rounds its size. But when it draws another size
            // after that, it wants to have that one.
            (Some(last), Some(now)) if last.deal == now.deal && last.size != now.size => {
                window.floats_at = window.floats_at.with_size(now.deal.frame.around(now.size), window.pulled);
            }
            _ => {}
        }
    }
}
