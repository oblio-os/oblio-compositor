use oblio_world::{Place, Shape};
use smithay::{
    desktop::{PopupGrab, PopupKind, PopupUngrabStrategy},
    input::{Seat, SeatHandler},
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::Serial,
    wayland::shell::xdg::PopupSurface,
};

use super::{Owner, Popups};

/// What Smithay gives the keyboard and the mouse to. That's everything together, so here we know only this much of it: a surface gets
/// them.
pub trait HasSeat: SeatHandler<KeyboardFocus = WlSurface, PointerFocus = WlSurface> + 'static {}
impl<D: SeatHandler<KeyboardFocus = WlSurface, PointerFocus = WlSurface> + 'static> HasSeat for D {}

/// An open menu, with all menus that opened from it. It has the keyboard, and it closes when you click anywhere else. A tooltip
/// isn't one of these: it only shows something.
pub(super) struct Menu<D: HasSeat> {
    owner: Owner,
    /// What it was made for. When that's different, you're done with it, and it would be in the wrong place.
    made_for: MadeFor,
    grab: PopupGrab<D>,
}

/// The screen, and the window that you used last, with its shape.
pub type MadeFor = (Place, Option<(u64, Shape)>);

impl<D: HasSeat> Popups<D> {
    /// Only the window in use may take the keyboard, or something like a bar. And while you drag something, the mouse isn't free.
    ///
    /// With a menu open already, the next one can only come out of that one. An app that was slow can still ask for its own.
    pub fn may_open_menu(&self, popup: &PopupSurface, owner: &Owner, in_use: Option<u64>, mouse_is_free: bool) -> bool {
        let may = !matches!(owner, Owner::Window(id) if in_use != Some(*id));
        may && if self.menu.is_some() { popup.get_parent_surface() == self.typing_in() } else { mouse_is_free }
    }

    /// This popup is a menu, opened by this click or key. It gets the keyboard and the mouse with what you get back. Without that,
    /// Smithay has told its app that it can't be.
    pub fn open_menu(
        &mut self,
        popup: PopupKind,
        (root, owner): (WlSurface, Owner),
        made_for: MadeFor,
        seat: &Seat<D>,
        by: Serial,
    ) -> Option<&PopupGrab<D>> {
        let grab = self.all.grab_popup(root, popup, seat, by).ok()?;
        Some(&self.menu.insert(Menu { owner, made_for, grab }).grab)
    }

    /// Its app closed it, or it's no use any more.
    pub fn menu_is_old(&self, now: MadeFor) -> bool {
        self.menu.as_ref().is_some_and(|menu| menu.grab.has_ended() || menu.made_for != now)
    }

    /// Close the menu that's open, with everything that opened from it. Returns whether there was one: then the keyboard and the mouse
    /// have to work as always again.
    pub fn close_menu(&mut self) -> bool {
        let menu = self.menu.take();
        menu.map(|mut menu| menu.grab.ungrab(PopupUngrabStrategy::All)).is_some()
    }

    /// What the open menu belongs to.
    pub fn menu_of(&self) -> Option<&Owner> {
        self.menu.as_ref().map(|menu| &menu.owner)
    }

    /// The menu that has the keyboard: of all that are open, the one that opened last.
    pub fn typing_in(&self) -> Option<WlSurface> {
        self.menu.as_ref()?.grab.current_grab()
    }
}
