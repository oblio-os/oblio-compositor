use smithay::{
    desktop::{PopupKind, find_popup_root_surface, get_popup_toplevel_coords},
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::Rectangle,
    wayland::shell::xdg::{PopupSurface, PositionerState},
};

use crate::app::Oblio;

impl Oblio {
    /// An app wants a popup. Where it goes, the app hears when it asks, like for a window.
    pub fn new_popup(&mut self, popup: PopupSurface) {
        // This only fails when what it belongs to is already gone, and then the app is closing it anyway.
        let _ = self.popups.all.track_popup(popup.into());
    }

    /// The app has something new for this surface. If it's a new popup, that's the question where it goes.
    pub fn tell_popup_its_place(&mut self, surface: &WlSurface) {
        self.popups.all.commit(surface);
        if let Some(PopupKind::Xdg(popup)) = self.popups.find(surface)
            && !popup.is_initial_configure_sent()
        {
            self.place(&popup);
            // The first answer is always allowed.
            let _ = popup.send_configure();
        }
    }

    /// The app wants its popup somewhere else.
    pub fn move_popup(&mut self, popup: &PopupSurface, wish: PositionerState, token: u32) {
        popup.with_pending_state(|state| (state.geometry, state.positioner) = (wish.get_geometry(), wish));
        self.place(popup);
        popup.send_repositioned(token);
    }

    /// The app says where it would like the popup, and what may change when that doesn't fit: open to the other side, move over,
    /// or get smaller. This makes it fit on the screen.
    fn place(&self, popup: &PopupSurface) {
        let kind = PopupKind::from(popup.clone());
        // The window first: it's only found when everything in between is still there.
        let window = find_popup_root_surface(&kind).ok().and_then(|root| self.window_of(&root));
        let Some(app) = window.and_then(|window| self.app_corner(window)) else { return };
        let parent = app + get_popup_toplevel_coords(&kind);
        // The screen, counted from what the popup belongs to.
        let screen = Rectangle::new(parent.upscale(-1), self.world.screen.into());
        popup.with_pending_state(|state| state.geometry = state.positioner.get_unconstrained_geometry(screen));
    }
}
