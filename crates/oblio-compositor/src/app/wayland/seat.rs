// The keyboard and the pointer, as apps see them.

use smithay::{
    delegate_cursor_shape, delegate_pointer_gestures, delegate_seat,
    input::{Seat, SeatHandler, SeatState, keyboard::LedState, pointer::CursorImageStatus},
    reexports::wayland_server::{Resource, protocol::wl_surface::WlSurface},
    wayland::tablet_manager::TabletSeatHandler,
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
    fn focus_changed(&mut self, _seat: &Seat<Self>, focused: Option<&WlSurface>) {
        let client = focused.and_then(|surface| self.wayland.display.get_client(surface.id()).ok());
        self.wayland.lets_paste(client);
    }

    /// You pressed Caps Lock, or something like it.
    fn led_state_changed(&mut self, _seat: &Seat<Self>, lights: LedState) {
        self.devices.set_lights(lights);
    }

    /// The app under the pointer wants it to look like this.
    fn cursor_image(&mut self, _seat: &Seat<Self>, image: CursorImageStatus) {
        self.mouse.app_wants(image);
    }
}
delegate_seat!(Oblio);
delegate_pointer_gestures!(Oblio);

// Apps can ask for a pointer by its name, like "text" or "hand".
impl TabletSeatHandler for Oblio {}
delegate_cursor_shape!(Oblio);
