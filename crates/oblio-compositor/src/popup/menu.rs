use oblio_world::Shape;
use smithay::{
    desktop::{
        PopupGrab, PopupKeyboardGrab, PopupKind, PopupPointerGrab, PopupUngrabStrategy, find_popup_root_surface,
    },
    input::{Seat, pointer::Focus},
    reexports::wayland_server::protocol::wl_seat::WlSeat,
    utils::{SERIAL_COUNTER, Serial},
    wayland::shell::xdg::PopupSurface,
};

use crate::app::{Oblio, Owner};

/// An open menu, with all menus that opened from it. It has the keyboard, and it closes when you click anywhere else. A tooltip
/// isn't one of these: it only shows something.
pub(super) struct Menu {
    pub owner: Owner,
    /// The window that you used last when it opened, and its shape.
    last_used: Option<(u64, Shape)>,
    grab: PopupGrab<Oblio>,
}

impl Oblio {
    /// The app says that this popup is a menu, opened by this click or key.
    pub fn open_menu(&mut self, popup: PopupSurface, seat: &WlSeat, by: Serial) {
        let (kind, pointer) = (PopupKind::from(popup.clone()), self.wayland.pointer.clone());
        let root = find_popup_root_surface(&kind).ok();
        let owner = root.as_ref().and_then(|root| self.owner(root));
        // Only the window in use may take the keyboard, or something like a bar. And while you drag something, the mouse isn't free.
        let may = !matches!(owner, Some(Owner::Window(id)) if self.in_use() != Some(id));
        let free = self.popups.menu.is_some() || !pointer.is_grabbed() || pointer.has_grab(by);
        let (Some(root), Some(owner), Some(seat), true) = (root, owner, Seat::from_resource(seat), may && free) else {
            return popup.send_popup_done();
        };
        // When this fails, Smithay has told the app.
        let Ok(grab) = self.popups.all.grab_popup(root, kind, &seat, by) else { return };

        let keyboard = self.wayland.keyboard.clone();
        keyboard.set_focus(self, grab.current_grab(), by);
        keyboard.set_grab(self, PopupKeyboardGrab::new(&grab), by);
        pointer.set_grab(self, PopupPointerGrab::new(&grab), by, Focus::Keep);
        self.popups.menu = Some(Menu { owner, last_used: self.last_used(), grab });
    }

    fn last_used(&self) -> Option<(u64, Shape)> {
        self.world.last_used().map(|id| (id, self.world.shape(id)))
    }

    /// Did you use another window since the menu opened, or did that one get another shape? Then you're done with it, and it
    /// would be in the wrong place.
    pub fn menu_is_old(&self) -> bool {
        self.popups.menu.as_ref().is_some_and(|menu| menu.last_used != self.last_used())
    }

    /// Close the menu that's open, with everything that opened from it.
    pub fn close_menu(&mut self) {
        if let Some(mut menu) = self.popups.menu.take() {
            menu.grab.ungrab(PopupUngrabStrategy::All);
            self.menu_is_gone();
        }
    }

    /// The app closed one of its popups. If that was a menu inside another one, the keyboard goes back to that one.
    pub fn popup_closed(&mut self) {
        self.popups.all.cleanup();
        match &self.popups.menu {
            Some(menu) if menu.grab.has_ended() => {
                self.popups.menu = None;
                self.menu_is_gone();
            }
            Some(menu) => {
                let focus = menu.grab.current_grab();
                let keyboard = self.wayland.keyboard.clone();
                keyboard.set_focus(self, focus, SERIAL_COUNTER.next_serial());
            }
            None => {}
        }
        self.look_again();
    }

    /// The keyboard and the mouse work as always again.
    fn menu_is_gone(&mut self) {
        let (keyboard, pointer) = (self.wayland.keyboard.clone(), self.wayland.pointer.clone());
        keyboard.unset_grab(self);
        pointer.unset_grab(self, SERIAL_COUNTER.next_serial(), 0);
        self.world_changed();
    }
}
