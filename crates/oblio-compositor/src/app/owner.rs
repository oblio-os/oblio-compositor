use smithay::{
    desktop::find_popup_root_surface, reexports::wayland_server::protocol::wl_surface::WlSurface,
    wayland::compositor::get_parent,
};

use super::Oblio;

/// What a surface or a popup belongs to.
#[derive(Clone, Debug, PartialEq)]
pub enum Owner {
    Window(u64),
    /// Something on a layer, like a bar.
    Layer(WlSurface),
}

impl Oblio {
    /// This is it itself, a part of it, or one of its popups.
    pub fn owner(&self, surface: &WlSurface) -> Option<Owner> {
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
        self.windows.iter().find(|window| *window.surface.wl_surface() == root).map(|window| Owner::Window(window.id))
    }

    /// Does this belong to something that you can't see now?
    pub fn is_hidden(&self, surface: &WlSurface) -> bool {
        match self.owner(surface) {
            Some(Owner::Window(id)) => self.visible().iter().all(|window| window.id != id),
            Some(Owner::Layer(root)) => {
                let (front, back) = self.visible_layers();
                front.iter().chain(&back).all(|layer| *layer.surface() != root)
            }
            None => false,
        }
    }
}
