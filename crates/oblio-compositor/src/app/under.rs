use oblio_world::Fit;
use smithay::{
    desktop::{WindowSurfaceType, utils::under_from_surface_tree},
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Point},
};

use super::{AppWindow, Oblio, Owner};
use crate::{layer::Layer, screen::Drawing};

/// What's under the mouse: whose it is, which part of it (a surface), and where that part starts.
pub struct Under {
    pub owner: Owner,
    pub part: WlSurface,
    pub start: Point<f64, Logical>,
}

// What you see in front, you click.
impl Oblio {
    pub fn under_mouse(&self) -> Option<Under> {
        let window = |window: &AppWindow| {
            let (fit, skip) = (self.fit(window)?, window.geometry().loc);
            self.under(Owner::Window(window.id), window.surface.wl_surface(), fit, skip)
        };
        self.over_windows_under_mouse()
            .or_else(|| self.visible().into_iter().find_map(window))
            .or_else(|| self.visible_layers().1.into_iter().find_map(|layer| self.layer_under(layer)))
    }

    /// Something in front of the window here, also of its border and title bar: a popup, or something on a layer.
    pub fn over_windows_under_mouse(&self) -> Option<Under> {
        let (front, back) = self.visible_layers();
        let popups = |owner: Owner, popups: Vec<Drawing>| {
            popups.into_iter().find_map(|popup| self.under(owner.clone(), &popup.surface, popup.fit, Point::default()))
        };
        let of_layer = |layer: &&Layer| popups(Owner::Layer(layer.surface().clone()), self.layer_popups(layer));
        let on_layer = front.iter().chain(&back).find_map(of_layer);
        if let Some(found) = on_layer.or_else(|| front.into_iter().find_map(|layer| self.layer_under(layer))) {
            return Some(found);
        }
        let mouse = self.mouse.at.to_i32_floor::<i32>();
        for window in self.visible() {
            let found = popups(Owner::Window(window.id), self.window_popups(window));
            // A popup of a window further back is behind this window.
            if found.is_some() || self.shown(window).is_some_and(|place| place.contains(mouse.x, mouse.y)) {
                return found;
            }
        }
        None
    }

    fn layer_under(&self, layer: &Layer) -> Option<Under> {
        self.under(Owner::Layer(layer.surface().clone()), layer.surface(), layer.fit(), Point::default())
    }

    /// Is the mouse on this picture? Not where the app says that clicks go through.
    fn under(&self, owner: Owner, surface: &WlSurface, fit: Fit, skip: Point<i32, Logical>) -> Option<Under> {
        let at = Point::from(fit.in_picture(self.mouse.at.into())) + skip.to_f64();
        let (part, start) = under_from_surface_tree(surface, at, (0, 0), WindowSurfaceType::ALL)?;
        Some(Under { owner, part, start: self.mouse.at - (at - start.to_f64()) })
    }
}
