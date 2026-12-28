// Bars, docks, wallpapers and the like open and close.

use smithay::{
    delegate_layer_shell,
    reexports::wayland_server::protocol::{wl_output::WlOutput, wl_surface::WlSurface},
    wayland::shell::wlr_layer::{Layer, LayerSurface, LayerSurfaceConfigure, WlrLayerShellHandler, WlrLayerShellState},
};

use crate::app::Oblio;

impl WlrLayerShellHandler for Oblio {
    fn shell_state(&mut self) -> &mut WlrLayerShellState {
        &mut self.wayland.layers
    }

    fn new_layer_surface(&mut self, surface: LayerSurface, _screen: Option<WlOutput>, _on: Layer, _name: String) {
        self.layers.open(surface);
    }

    fn ack_configure(&mut self, surface: WlSurface, message: LayerSurfaceConfigure) {
        self.layers.answered(&surface, message.serial);
    }

    fn layer_destroyed(&mut self, surface: LayerSurface) {
        self.layers.close(surface.wl_surface());
    }
}
delegate_layer_shell!(Oblio);
