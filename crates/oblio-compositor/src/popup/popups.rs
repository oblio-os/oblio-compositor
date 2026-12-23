use oblio_world::Fit;
use smithay::{
    desktop::{PopupKind, PopupManager},
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Point},
};

use super::menu::Menu;
use crate::{
    app::{AppWindow, Oblio, Owner},
    layer::Layer,
    screen::Drawing,
};

/// Which popups there are.
#[derive(Default)]
pub struct Popups {
    /// Smithay remembers them all, and which belongs to which.
    pub(super) all: PopupManager,
    /// The menu that's open, if there is one.
    pub(super) menu: Option<Menu>,
}

impl Popups {
    /// The popup that has this surface.
    pub fn find(&self, surface: &WlSurface) -> Option<PopupKind> {
        self.all.find_popup(surface)
    }

    /// What the open menu belongs to.
    pub fn menu_of(&self) -> Option<&Owner> {
        self.menu.as_ref().map(|menu| &menu.owner)
    }

    /// Did another window come in front since the menu opened?
    pub fn menu_is_old(&self, in_front: Option<u64>) -> bool {
        self.menu.as_ref().is_some_and(|menu| menu.in_front != in_front)
    }
}

// The popups of something, the one in front first.
impl Oblio {
    pub fn window_popups(&self, window: &AppWindow) -> Vec<Drawing> {
        self.popups_of(&Owner::Window(window.id), window.surface.wl_surface())
    }

    pub fn layer_popups(&self, layer: &Layer) -> Vec<Drawing> {
        self.popups_of(&Owner::Layer(layer.surface().clone()), layer.surface())
    }

    fn popups_of(&self, owner: &Owner, surface: &WlSurface) -> Vec<Drawing> {
        let Some(corner) = self.corner(owner) else { return Vec::new() };
        PopupManager::popups_for_surface(surface)
            .map(|(popup, at)| {
                let start = corner + at - popup.geometry().loc;
                Drawing { surface: popup.wl_surface().clone(), fit: Fit::exact(start.into()) }
            })
            .collect()
    }

    /// Where its picture starts on the screen. Programs count from there when they say where a popup goes.
    pub(super) fn corner(&self, owner: &Owner) -> Option<Point<i32, Logical>> {
        let fit = match owner {
            Owner::Window(id) => self.fit(self.window(*id)?)?,
            Owner::Layer(surface) => self.layers.find(surface)?.fit(),
        };
        Some(Point::from(fit.corner) + Point::from(fit.start))
    }
}
