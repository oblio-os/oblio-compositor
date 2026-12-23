// Windows open, close, and ask to be moved or resized.

use oblio_world::{Edges, Shape};
use smithay::{
    delegate_xdg_shell,
    reexports::{
        wayland_protocols::xdg::shell::server::xdg_toplevel::ResizeEdge,
        wayland_server::protocol::{wl_output::WlOutput, wl_seat::WlSeat, wl_surface::WlSurface},
    },
    utils::Serial,
    wayland::shell::xdg::{Configure, PopupSurface, PositionerState, ToplevelSurface, XdgShellHandler, XdgShellState},
};

use crate::app::{AppWindow, Oblio};

impl XdgShellHandler for Oblio {
    fn xdg_shell_state(&mut self) -> &mut XdgShellState {
        &mut self.wayland.shell
    }

    /// An app opened a window: put it in the world. What it should look like, the app hears when it asks.
    fn new_toplevel(&mut self, window: ToplevelSurface) {
        // The app hasn't told us its name yet.
        let id = self.world.open(String::new());
        self.windows.push(AppWindow::new(id, window));
        self.leave_layers();
        self.world_changed();
    }

    fn toplevel_destroyed(&mut self, window: ToplevelSurface) {
        if let Some(at) = self.windows.iter().position(|open| open.surface == window) {
            let gone = self.windows.remove(at);
            self.world.close(gone.id);
            self.mouse.held = self.mouse.held.filter(|held| held.window() != gone.id);
            self.world_changed();
        }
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
        if let Some(id) = self.id_of(&window) {
            self.minimise(id);
        }
    }
    fn maximize_request(&mut self, window: ToplevelSurface) {
        self.app_wants(&window, Shape::Maximised, true);
    }
    fn unmaximize_request(&mut self, window: ToplevelSurface) {
        self.app_wants(&window, Shape::Maximised, false);
    }
    fn fullscreen_request(&mut self, window: ToplevelSurface, _screen: Option<WlOutput>) {
        self.app_wants(&window, Shape::Fullscreen, true);
    }
    fn unfullscreen_request(&mut self, window: ToplevelSurface) {
        self.app_wants(&window, Shape::Fullscreen, false);
    }

    fn app_id_changed(&mut self, window: ToplevelSurface) {
        self.learn_about(&window);
    }
    fn title_changed(&mut self, window: ToplevelSurface) {
        self.learn_about(&window);
    }

    /// The app got our message, so it may get the next one.
    fn ack_configure(&mut self, surface: WlSurface, message: Configure) {
        if let Configure::Toplevel(message) = message
            && let Some(window) = self.windows.iter_mut().find(|window| *window.surface.wl_surface() == surface)
        {
            window.answered(message.serial);
        }
        self.changed = true;
    }

    // Menus, tooltips and the like.
    fn new_popup(&mut self, popup: PopupSurface, _wish: PositionerState) {
        self.new_popup(popup);
    }
    fn grab(&mut self, menu: PopupSurface, seat: WlSeat, serial: Serial) {
        self.open_menu(menu, &seat, serial);
    }
    fn reposition_request(&mut self, popup: PopupSurface, wish: PositionerState, token: u32) {
        self.move_popup(&popup, wish, token);
    }
    fn popup_destroyed(&mut self, _popup: PopupSurface) {
        self.popup_closed();
    }
}
delegate_xdg_shell!(Oblio);

impl Oblio {
    /// The window's number, but only while you really hold a mouse button on it. An app can't drag things by itself.
    fn held(&self, window: &ToplevelSurface, serial: Serial) -> Option<u64> {
        let id = self.id_of(window)?;
        self.wayland.pointer.has_grab(serial).then_some(id)
    }

    fn id_of(&self, window: &ToplevelSurface) -> Option<u64> {
        self.windows.iter().find(|open| open.surface == *window).map(|open| open.id)
    }

    /// Games may start fullscreen. But an app can't open maximised by itself: that only works once its window is there.
    fn app_wants(&mut self, window: &ToplevelSurface, shape: Shape, on: bool) {
        let Some(id) = self.id_of(window) else { return };
        match shape {
            Shape::Fullscreen => self.world.fullscreen(id, on),
            Shape::Maximised if self.window(id).is_some_and(AppWindow::is_drawn) => self.world.maximise(id, on),
            _ => {}
        }
        if let Some(window) = self.windows.iter_mut().find(|open| open.id == id) {
            window.wants_answer = true;
        }
        self.world_changed();
    }
}
