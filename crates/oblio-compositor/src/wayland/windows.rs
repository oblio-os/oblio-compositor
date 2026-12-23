// Windows open, close, and ask to be dragged.

use smithay::{
    delegate_xdg_shell,
    reexports::wayland_server::protocol::wl_seat::WlSeat,
    utils::Serial,
    wayland::shell::xdg::{PopupSurface, PositionerState, ToplevelSurface, XdgShellHandler, XdgShellState},
};

use crate::app::Oblio;

impl XdgShellHandler for Oblio {
    fn xdg_shell_state(&mut self) -> &mut XdgShellState {
        &mut self.wayland.shell
    }

    /// An app opened a window: put it in the world, and tell the app how big it is.
    fn new_toplevel(&mut self, window: ToplevelSurface) {
        // The app hasn't told us its name yet.
        let id = self.world.open(String::new());
        let size = self.world.place(id).map(|place| (place.width, place.height).into());
        window.with_pending_state(|state| state.size = size);
        window.send_configure();
        self.windows.push((id, window));
        self.world_changed();
    }

    fn toplevel_destroyed(&mut self, window: ToplevelSurface) {
        if let Some(at) = self.windows.iter().position(|(_, open)| *open == window) {
            let (id, _) = self.windows.remove(at);
            self.world.close(id);
            self.world_changed();
        }
    }

    /// The app says you're dragging its title bar. That only counts while you really hold the button on that window.
    fn move_request(&mut self, window: ToplevelSurface, _seat: WlSeat, serial: Serial) {
        let id = self.windows.iter().find(|(_, open)| *open == window).map(|(id, _)| *id);
        if let Some(id) = id
            && self.wayland.pointer.has_grab(serial)
        {
            self.start_drag(id);
        }
    }

    // Menus: not yet. The app is told that its menu closed, so it doesn't wait for it.
    fn new_popup(&mut self, menu: PopupSurface, _place: PositionerState) {
        menu.send_popup_done();
    }
    fn grab(&mut self, _menu: PopupSurface, _seat: WlSeat, _serial: Serial) {}
    fn reposition_request(&mut self, _menu: PopupSurface, _place: PositionerState, _token: u32) {}
}
delegate_xdg_shell!(Oblio);
