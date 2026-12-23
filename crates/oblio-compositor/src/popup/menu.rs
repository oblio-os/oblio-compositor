use smithay::{
    desktop::{
        PopupGrab, PopupKeyboardGrab, PopupKind, PopupPointerGrab, PopupUngrabStrategy, find_popup_root_surface,
    },
    input::{Seat, pointer::Focus},
    reexports::wayland_server::protocol::wl_seat::WlSeat,
    utils::{SERIAL_COUNTER, Serial},
    wayland::shell::xdg::PopupSurface,
};

use crate::app::Oblio;

/// An open menu, with all menus that opened from it. It has the keyboard, and it closes when you click anywhere else. A tooltip
/// isn't one of these: it only shows something.
pub(super) struct Menu {
    pub window: u64,
    grab: PopupGrab<Oblio>,
}

impl Oblio {
    /// The app says that this popup is a menu, opened by this click or key.
    pub fn open_menu(&mut self, popup: PopupSurface, seat: &WlSeat, by: Serial) {
        let (kind, pointer) = (PopupKind::from(popup.clone()), self.wayland.pointer.clone());
        let root = find_popup_root_surface(&kind).ok();
        let window = root.as_ref().and_then(|root| self.window_of(root)).map(|window| window.id);
        // Only the window in use may take the keyboard. And while you drag something, the mouse isn't free.
        let in_use = window.is_some() && window == self.world.keyboard();
        let free = self.popups.menu.is_some() || !pointer.is_grabbed() || pointer.has_grab(by);
        let (Some(root), Some(window), Some(seat), true) = (root, window, Seat::from_resource(seat), in_use && free)
        else {
            return popup.send_popup_done();
        };
        // When this fails, Smithay has told the app.
        let Ok(grab) = self.popups.all.grab_popup(root, kind, &seat, by) else { return };

        let keyboard = self.wayland.keyboard.clone();
        keyboard.set_focus(self, grab.current_grab(), by);
        keyboard.set_grab(self, PopupKeyboardGrab::new(&grab), by);
        pointer.set_grab(self, PopupPointerGrab::new(&grab), by, Focus::Keep);
        self.popups.menu = Some(Menu { window, grab });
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
        self.tell_pointer(0);
        self.changed = true;
    }

    /// The keyboard and the mouse work as always again.
    fn menu_is_gone(&mut self) {
        let (keyboard, pointer) = (self.wayland.keyboard.clone(), self.wayland.pointer.clone());
        keyboard.unset_grab(self);
        pointer.unset_grab(self, SERIAL_COUNTER.next_serial(), 0);
        self.world_changed();
    }
}
