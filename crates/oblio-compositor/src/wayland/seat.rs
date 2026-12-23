// The keyboard and the pointer, as apps see them.

use smithay::{
    delegate_cursor_shape, delegate_seat,
    input::{Seat, SeatHandler, SeatState, pointer::CursorImageStatus},
    reexports::wayland_server::{Resource, protocol::wl_surface::WlSurface},
    wayland::{selection::data_device::set_data_device_focus, tablet_manager::TabletSeatHandler},
};

use crate::app::Oblio;

impl SeatHandler for Oblio {
    type KeyboardFocus = WlSurface;
    type PointerFocus = WlSurface;
    type TouchFocus = WlSurface;

    fn seat_state(&mut self) -> &mut SeatState<Self> {
        &mut self.wayland.seats
    }

    /// The app with the keyboard is the one that may paste.
    fn focus_changed(&mut self, seat: &Seat<Self>, focused: Option<&WlSurface>) {
        let client = focused.and_then(|surface| self.wayland.display.get_client(surface.id()).ok());
        set_data_device_focus(&self.wayland.display, seat, client);
    }

    /// The app under the pointer wants it to look like this.
    fn cursor_image(&mut self, _seat: &Seat<Self>, image: CursorImageStatus) {
        self.mouse.app_cursor = image;
        self.changed = true;
    }
}
delegate_seat!(Oblio);

// Apps can ask for a pointer by its name, like "text" or "hand".
impl TabletSeatHandler for Oblio {}
delegate_cursor_shape!(Oblio);
