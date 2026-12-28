use std::iter;

use oblio_world::Fit;
use smithay::{
    desktop::{PopupKind, PopupManager},
    reexports::{
        wayland_protocols::xdg::shell::server::xdg_wm_base,
        wayland_server::{Resource, protocol::wl_surface::WlSurface},
    },
    utils::{Logical, Point},
    wayland::{
        compositor::with_states,
        shell::xdg::{PopupSurface, XdgPopupSurfaceData},
    },
};

use super::menu::{HasSeat, Menu};
use crate::screen::Drawing;

/// What a popup belongs to, in the end: one can come out of another one.
#[derive(Clone, Debug, PartialEq)]
pub enum Owner {
    Window(u64),
    /// Something on a layer, like a bar.
    Layer(WlSurface),
}

/// Which popups there are.
pub struct Popups<D: HasSeat> {
    /// Smithay remembers them all, and which belongs to which.
    pub(super) all: PopupManager,
    /// The menu that's open, if there is one.
    pub(super) menu: Option<Menu<D>>,
}

impl<D: HasSeat> Popups<D> {
    pub fn new() -> Self {
        Self { all: PopupManager::default(), menu: None }
    }

    /// An app wants a popup. Where it goes, the app hears when it asks, like for a window.
    ///
    /// It can't belong to itself, also not in a circle: looking for the window it belongs to would never end. That app is broken, so it ends.
    pub fn open(&mut self, popup: PopupSurface) {
        let itself = popup.wl_surface();
        if iter::successors(popup.get_parent_surface(), parent).any(|parent| parent == *itself) {
            let wrong = xdg_wm_base::Error::InvalidPopupParent;
            return popup.xdg_popup().post_error(wrong, "a popup can't belong to itself");
        }
        // This only fails when what it belongs to is already gone, and then the app is closing it anyway.
        let _ = self.all.track_popup(popup.into());
    }

    /// The app closed one of its popups.
    pub fn closed(&mut self) {
        self.all.cleanup();
    }

    /// The app has something new for this surface. If it's a new popup, that's the question where it goes, and you get it.
    pub fn learn(&mut self, surface: &WlSurface) -> Option<PopupSurface> {
        self.all.commit(surface);
        match self.find(surface)? {
            PopupKind::Xdg(popup) => Some(popup).filter(|popup| !popup.is_initial_configure_sent()),
            PopupKind::InputMethod(_) => None,
        }
    }

    /// The popup that has this surface.
    pub fn find(&self, surface: &WlSurface) -> Option<PopupKind> {
        self.all.find_popup(surface)
    }
}

/// What this popup belongs to: a window, or another popup. Nothing if it isn't one.
fn parent(popup: &WlSurface) -> Option<WlSurface> {
    with_states(popup, |states| {
        states.data_map.get::<XdgPopupSurfaceData>().and_then(|about| about.lock().ok()?.parent.clone())
    })
}

/// The popups of something, the one in front first. Its own picture starts here on the screen: apps count from there.
pub fn popups_of(surface: &WlSurface, corner: Point<i32, Logical>) -> Vec<Drawing> {
    PopupManager::popups_for_surface(surface)
        .map(|(popup, at)| {
            let start = corner + at - popup.geometry().loc;
            Drawing { surface: popup.wl_surface().clone(), fit: Fit::exact(start.into()) }
        })
        .collect()
}
