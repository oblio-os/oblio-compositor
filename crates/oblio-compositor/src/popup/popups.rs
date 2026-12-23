use smithay::{
    desktop::{PopupKind, PopupManager, WindowSurfaceType, utils::under_from_surface_tree},
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Point},
};

use super::menu::Menu;
use crate::app::{AppWindow, Oblio};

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

    /// The window whose menu is open.
    pub fn menu_of(&self) -> Option<u64> {
        self.menu.as_ref().map(|menu| menu.window)
    }
}

impl Oblio {
    /// The popups of a window, the one in front first, and where the picture of each starts on the screen.
    pub fn popups(&self, window: &AppWindow) -> Vec<(WlSurface, Point<i32, Logical>)> {
        let Some(app) = self.app_corner(window) else { return Vec::new() };
        PopupManager::popups_for_surface(window.surface.wl_surface())
            .map(|(popup, at)| (popup.wl_surface().clone(), app + at - popup.geometry().loc))
            .collect()
    }

    /// Where the app's picture starts on the screen. Apps count from there when they say where a popup goes.
    pub(super) fn app_corner(&self, window: &AppWindow) -> Option<Point<i32, Logical>> {
        let fit = self.fit(window)?;
        Some(Point::from(fit.corner) + Point::from(fit.start))
    }

    /// The popup under the mouse: its window, which part of it, and where that part starts.
    pub fn popup_under_mouse(&self) -> Option<(u64, WlSurface, Point<f64, Logical>)> {
        let mouse = self.mouse.at.to_i32_floor::<i32>();
        for window in self.visible() {
            let on = self.popups(window).into_iter().find_map(|(popup, start)| {
                let (part, at) = under_from_surface_tree(&popup, self.mouse.at, start, WindowSurfaceType::ALL)?;
                Some((window.id, part, at.to_f64()))
            });
            // A popup of a window further back is behind this window.
            if on.is_some() || self.shown(window).is_some_and(|place| place.contains(mouse.x, mouse.y)) {
                return on;
            }
        }
        None
    }
}
