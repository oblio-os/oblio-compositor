use oblio_world::Shape;
use smithay::{
    desktop::{PopupKind, find_popup_root_surface, get_popup_toplevel_coords},
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Point, Rectangle},
    wayland::shell::xdg::{PopupSurface, PositionerState},
};

use crate::{
    app::{Oblio, Owner},
    wayland::limited,
};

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
        popup.with_pending_state(|state| state.positioner = wish);
        self.place(popup);
        popup.send_repositioned(token);
    }

    /// The app says where it would like the popup, and what may change when that doesn't fit: open to the other side, move over,
    /// or get smaller. This makes it fit on the screen.
    fn place(&self, popup: &PopupSurface) {
        let kind = PopupKind::from(popup.clone());
        // The owner first: it's only found when everything in between is still there.
        let Some(owner) = find_popup_root_surface(&kind).ok().and_then(|root| self.owner(&root)) else { return };
        let Some(corner) = self.corner(&owner) else { return };
        // A window's menu would be behind a bar, so it stays out of that room.
        let room = match owner {
            Owner::Window(id) if self.world.shape(id) != Shape::Fullscreen => self.world.window_space(),
            _ => self.world.screen(),
        };
        // The positioner counts from what the popup belongs to.
        let parent = corner + get_popup_toplevel_coords(&kind);
        let room = Rectangle::new(Point::from((room.x, room.y)) - parent, (room.width, room.height).into());
        popup.with_pending_state(|state| {
            let wish = &mut state.positioner;
            wish.rect_size = limited(wish.rect_size).into();
            wish.offset = limited(wish.offset).into();
            wish.anchor_rect =
                Rectangle::new(limited(wish.anchor_rect.loc).into(), limited(wish.anchor_rect.size).into());
            state.geometry = wish.get_unconstrained_geometry(room);
        });
    }
}
