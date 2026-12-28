use oblio_world::Shape;
use smithay::{
    desktop::{PopupKeyboardGrab, PopupKind, PopupPointerGrab, find_popup_root_surface},
    input::{Seat, pointer::Focus},
    reexports::wayland_server::protocol::{wl_seat::WlSeat, wl_surface::WlSurface},
    utils::{Logical, Point, SERIAL_COUNTER, Serial},
    wayland::shell::xdg::{PopupSurface, PositionerState},
};

use super::Oblio;
use crate::{
    layer::Layer,
    popup::{MadeFor, Owner, place, popups_of},
    screen::Drawing,
    window::AppWindow,
};

// Where popups go. The folder `popup` knows how; here it hears what they belong to, and where that is.
impl Oblio {
    /// A new popup asks where it goes.
    pub(super) fn popup_has_news(&mut self, surface: &WlSurface) {
        if let Some(popup) = self.popups.learn(surface) {
            self.place_popup(&popup);
            // The first answer is always allowed.
            let _ = popup.send_configure();
        }
    }

    /// The app wants its popup somewhere else.
    pub(super) fn move_popup(&mut self, popup: &PopupSurface, wish: PositionerState, token: u32) {
        popup.with_pending_state(|state| state.positioner = wish);
        self.place_popup(popup);
        popup.send_repositioned(token);
    }

    fn place_popup(&self, popup: &PopupSurface) {
        // The owner first: it's only found when everything in between is still there.
        let root = find_popup_root_surface(&PopupKind::from(popup.clone())).ok();
        let Some(owner) = root.and_then(|root| self.owner(&root)) else { return };
        // A window's menu would be behind a bar, so it stays out of that room.
        let room = match owner {
            Owner::Window(id) if self.world.shape(id) != Shape::Fullscreen => self.world.window_space(),
            _ => self.world.screen(),
        };
        self.corner(&owner).into_iter().for_each(|corner| place(popup, corner, room));
    }

    /// Where its picture starts on the screen.
    fn corner(&self, owner: &Owner) -> Option<Point<i32, Logical>> {
        let fit = match owner {
            Owner::Window(id) => self.world.fit(*id)?,
            Owner::Layer(surface) => self.layers.find(surface)?.fit(),
        };
        Some(Point::from(fit.corner) + Point::from(fit.start))
    }

    pub(super) fn window_popups(&self, window: &AppWindow) -> Vec<Drawing> {
        self.corner(&Owner::Window(window.id())).map_or(Vec::new(), |corner| popups_of(window.surface(), corner))
    }

    pub(super) fn layer_popups(&self, layer: &Layer) -> Vec<Drawing> {
        let surface = layer.surface();
        self.corner(&Owner::Layer(surface.clone())).map_or(Vec::new(), |corner| popups_of(surface, corner))
    }
}

// A menu that's open has the keyboard and the mouse.
impl Oblio {
    /// The app says that this popup is a menu, opened by this click or key.
    pub(super) fn open_menu(&mut self, popup: PopupSurface, seat: &WlSeat, by: Serial) {
        // The one that's open can be closed already, a moment ago.
        self.close_old_menu();
        let (kind, pointer) = (PopupKind::from(popup.clone()), self.wayland.pointer.clone());
        let owned = find_popup_root_surface(&kind).ok().and_then(|root| Some((self.owner(&root)?, root)));
        let free = !pointer.is_grabbed() || pointer.has_grab(by);
        let owned = owned.filter(|(owner, _)| self.popups.may_open_menu(&popup, owner, self.in_use(), free));
        let (Some((owner, root)), Some(seat)) = (owned, Seat::from_resource(seat)) else {
            return popup.send_popup_done();
        };
        let made_for = self.menus_are_made_for();
        let Some(grab) = self.popups.open_menu(kind, (root, owner), made_for, &seat, by) else { return };
        let (for_keyboard, for_pointer) = (PopupKeyboardGrab::new(grab), PopupPointerGrab::new(grab));
        self.wayland.keyboard.clone().set_grab(self, for_keyboard, by);
        pointer.set_grab(self, for_pointer, by, Focus::Keep);
    }

    fn menus_are_made_for(&self) -> MadeFor {
        (self.world.screen(), self.world.last_used().map(|id| (id, self.world.shape(id))))
    }

    pub(super) fn close_old_menu(&mut self) {
        if self.popups.menu_is_old(self.menus_are_made_for()) {
            self.close_menu();
        }
    }

    pub(super) fn close_menu(&mut self) {
        if self.popups.close_menu() {
            let (keyboard, pointer) = (self.wayland.keyboard.clone(), self.wayland.pointer.clone());
            keyboard.unset_grab(self);
            pointer.unset_grab(self, SERIAL_COUNTER.next_serial(), 0);
        }
    }
}
