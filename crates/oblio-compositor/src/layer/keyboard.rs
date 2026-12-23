use smithay::{reexports::wayland_server::protocol::wl_surface::WlSurface, wayland::shell::wlr_layer::Layer as Level};

use super::Layer;
use crate::app::Oblio;

// When something on a layer has the keyboard, no window is in use.
impl Oblio {
    /// The one that has the keyboard: it takes it, or you clicked it.
    pub fn keyboard_layer(&self) -> Option<&Layer> {
        let mut in_front = self.layers.on(Level::Overlay).chain(self.layers.on(Level::Top));
        let used = || self.layers.find(self.layers.used.as_ref()?).filter(|layer| layer.wants_keyboard());
        in_front.find(|layer| layer.takes_keyboard()).or_else(used)
    }

    /// You clicked it.
    pub fn use_layer(&mut self, surface: &WlSurface) {
        if self.layers.find(surface).is_some_and(Layer::wants_keyboard) {
            self.layers.used = Some(surface.clone());
            self.world_changed();
        }
    }

    /// Back to the windows.
    pub fn leave_layers(&mut self) {
        self.layers.used = None;
    }
}
