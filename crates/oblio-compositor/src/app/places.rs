use oblio_world::{Edges, Fit, Place};
use smithay::{
    desktop::{WindowSurfaceType, utils::under_from_surface_tree},
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Point},
};

use super::{AppWindow, Oblio};

// Where everything is on the screen, and what is under the pointer.
impl Oblio {
    /// Where a window is, with its border and title bar.
    pub fn shown(&self, window: &AppWindow) -> Option<Place> {
        if window.is_drawn() {
            self.world.shown(window.id, window.frame(), window.size())
        } else {
            self.world.place(window.id)
        }
    }

    /// Where the app's picture goes inside its window.
    pub fn fit(&self, window: &AppWindow) -> Option<Fit> {
        let (frame, place) = (window.frame(), self.shown(window)?);
        let room = frame.room(place, window.needs());
        // Any other window is made around the app's picture, so that always fits.
        let filled = frame.shape.fills_the_screen();
        Some(if filled { Fit::new(room, window.drawn_for(), window.size()) } else { Fit::exact((room.x, room.y)) })
    }

    /// The window under the pointer, which part of it or its popups (a surface), and where that part starts.
    pub fn under_mouse(&self) -> Option<(u64, WlSurface, Point<f64, Logical>)> {
        let window = |window: &AppWindow| {
            let in_picture = Point::from(self.fit(window)?.in_picture(self.mouse.at.into()));
            let at = in_picture + window.geometry().loc.to_f64();
            let surface = window.surface.wl_surface();
            let (part, start) = under_from_surface_tree(surface, at, (0, 0), WindowSurfaceType::ALL)?;
            Some((window.id, part, self.mouse.at - (at - start.to_f64())))
        };
        self.popup_under_mouse().or_else(|| self.visible().into_iter().find_map(window))
    }

    /// The edge you'd pull by clicking now. You can grab it from just as far on both sides of the border. Only the buttons on a
    /// title bar come first.
    pub fn edge_under_mouse(&self) -> Option<(u64, Edges)> {
        let mouse = self.mouse.at.to_i32_floor::<i32>();
        let area = self.window_settings.resize_area;
        if let Some((_, Some(_))) = self.title_bar_under_mouse() {
            return None;
        }
        for window in self.visible() {
            let Some(place) = self.shown(window) else { continue };
            let frame = window.frame();
            if !frame.shape.fills_the_screen()
                && let Some(edges) = place.edges_at(mouse.x, mouse.y, frame.border + area, area)
            {
                return Some((window.id, edges));
            }
            if place.contains(mouse.x, mouse.y) {
                return None;
            }
        }
        None
    }
}
