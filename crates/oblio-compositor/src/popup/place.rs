use oblio_world::Place;
use smithay::{
    desktop::{PopupKind, get_popup_toplevel_coords},
    utils::{Logical, Point, Rectangle},
    wayland::shell::xdg::PopupSurface,
};

use crate::surface::limited;

/// The app says where it would like the popup, and what may change when that doesn't fit: open to the other side, move over, or get
/// smaller. This makes it fit in the room. What it belongs to has its picture starting in this corner.
pub fn place(popup: &PopupSurface, corner: Point<i32, Logical>, room: Place) {
    // The positioner counts from what the popup belongs to.
    let parent = corner + get_popup_toplevel_coords(&PopupKind::from(popup.clone()));
    let room = Rectangle::new(Point::from((room.x, room.y)) - parent, (room.width, room.height).into());
    popup.with_pending_state(|state| {
        let wish = &mut state.positioner;
        wish.rect_size = limited(wish.rect_size).into();
        wish.offset = limited(wish.offset).into();
        wish.anchor_rect = Rectangle::new(limited(wish.anchor_rect.loc).into(), limited(wish.anchor_rect.size).into());
        state.geometry = wish.get_unconstrained_geometry(room);
    });
}
