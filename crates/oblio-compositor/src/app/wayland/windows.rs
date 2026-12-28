// Windows open, close, and ask to be moved or resized.

use oblio_world::{Action, Edges};
use smithay::{
    delegate_xdg_shell,
    reexports::{
        wayland_protocols::xdg::shell::server::xdg_toplevel::ResizeEdge,
        wayland_server::protocol::{wl_output::WlOutput, wl_seat::WlSeat, wl_surface::WlSurface},
    },
    utils::Serial,
    wayland::shell::xdg::{Configure, PopupSurface, PositionerState, ToplevelSurface, XdgShellHandler, XdgShellState},
};

use crate::app::Oblio;

impl XdgShellHandler for Oblio {
    fn xdg_shell_state(&mut self) -> &mut XdgShellState {
        &mut self.wayland.shell
    }

    fn new_toplevel(&mut self, window: ToplevelSurface) {
        self.new_window(window);
    }
    fn toplevel_destroyed(&mut self, window: ToplevelSurface) {
        self.window_closed(window.wl_surface());
    }

    /// The app says you're dragging its title bar.
    fn move_request(&mut self, window: ToplevelSurface, _seat: WlSeat, serial: Serial) {
        if let Some(id) = self.held(&window, serial) {
            self.move_for_app(id, serial);
        }
    }

    /// The app says you're dragging an edge or a corner.
    fn resize_request(&mut self, window: ToplevelSurface, _seat: WlSeat, serial: Serial, edge: ResizeEdge) {
        use ResizeEdge::*;
        let edges = Edges {
            left: matches!(edge, Left | TopLeft | BottomLeft),
            right: matches!(edge, Right | TopRight | BottomRight),
            top: matches!(edge, Top | TopLeft | TopRight),
            bottom: matches!(edge, Bottom | BottomLeft | BottomRight),
        };
        if let Some(id) = self.held(&window, serial) {
            self.resize_for_app(id, edges, serial);
        }
    }

    // The app's own buttons, or a key like F11.
    fn minimize_request(&mut self, window: ToplevelSurface) {
        if let Some(id) = self.windows.asks(window.wl_surface()) {
            self.act(Action::Minimise(id));
        }
    }
    fn maximize_request(&mut self, window: ToplevelSurface) {
        self.app_wants_maximised(&window, true);
    }
    fn unmaximize_request(&mut self, window: ToplevelSurface) {
        self.app_wants_maximised(&window, false);
    }
    // Games may start fullscreen.
    fn fullscreen_request(&mut self, window: ToplevelSurface, _screen: Option<WlOutput>) {
        self.app_wants_fullscreen(&window, true);
    }
    fn unfullscreen_request(&mut self, window: ToplevelSurface) {
        self.app_wants_fullscreen(&window, false);
    }

    fn parent_changed(&mut self, window: ToplevelSurface) {
        self.learn_owner(&window);
    }
    fn app_id_changed(&mut self, window: ToplevelSurface) {
        self.learn_names(window.wl_surface());
    }
    fn title_changed(&mut self, window: ToplevelSurface) {
        self.learn_names(window.wl_surface());
    }

    /// The app got our message, so it may get the next one.
    fn ack_configure(&mut self, surface: WlSurface, message: Configure) {
        if let Configure::Toplevel(message) = message {
            self.windows.answered(&surface, message.serial);
        }
    }

    // Menus, tooltips and the like.
    fn new_popup(&mut self, popup: PopupSurface, _wish: PositionerState) {
        self.popups.open(popup);
    }
    fn grab(&mut self, menu: PopupSurface, seat: WlSeat, serial: Serial) {
        self.open_menu(menu, &seat, serial);
    }
    fn reposition_request(&mut self, popup: PopupSurface, wish: PositionerState, token: u32) {
        self.move_popup(&popup, wish, token);
    }
    fn popup_destroyed(&mut self, _popup: PopupSurface) {
        self.popups.closed();
    }
}
delegate_xdg_shell!(Oblio);

impl Oblio {
    /// The window's number, but only while you really hold a mouse button on it. An app can't drag things by itself.
    fn held(&self, window: &ToplevelSurface, serial: Serial) -> Option<u64> {
        let id = self.windows.of(window.wl_surface())?.id();
        self.wayland.pointer.has_grab(serial).then_some(id)
    }

    fn app_wants_fullscreen(&mut self, window: &ToplevelSurface, on: bool) {
        if let Some(id) = self.windows.asks(window.wl_surface()) {
            self.act(Action::Fullscreen(id, on));
        }
    }

    /// An app can't open maximised by itself: that only works once its window is there.
    fn app_wants_maximised(&mut self, window: &ToplevelSurface, on: bool) {
        if let Some(id) = self.windows.asks(window.wl_surface()).filter(|id| self.world.shown(*id).is_some()) {
            self.act(Action::Maximise(id, on));
        }
    }
}
