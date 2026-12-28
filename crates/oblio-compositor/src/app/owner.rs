use smithay::{
    desktop::find_popup_root_surface, reexports::wayland_server::protocol::wl_surface::WlSurface,
    wayland::compositor::get_parent,
};

use super::Oblio;
use crate::popup::Owner;

// What a surface belongs to.
impl Oblio {
    /// This is it itself, a part of it, or one of its popups.
    pub(super) fn owner(&self, surface: &WlSurface) -> Option<Owner> {
        let mut root = surface.clone();
        while let Some(parent) = get_parent(&root) {
            root = parent;
        }
        if let Some(popup) = self.popups.find(&root) {
            root = find_popup_root_surface(&popup).ok()?;
        }
        if self.layers.find(&root).is_some() {
            return Some(Owner::Layer(root));
        }
        self.windows.of(&root).map(|window| Owner::Window(window.id()))
    }

    /// Does this belong to something that you can't see now?
    pub(super) fn is_hidden(&self, surface: &WlSurface) -> bool {
        match self.owner(surface) {
            Some(Owner::Window(id)) => !self.world.visible().contains(&id),
            Some(Owner::Layer(root)) => {
                let (front, back) = self.visible_layers();
                front.iter().chain(&back).all(|layer| *layer.surface() != root)
            }
            None => false,
        }
    }
}
