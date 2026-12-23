use super::{AppWindow, Oblio};
use oblio_world::{Edges, Fit, Place};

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
        Some(if frame.shape.has_its_own_size() {
            // The window is made around the app's picture, so that always fits.
            Fit::exact((room.x, room.y))
        } else {
            Fit::new(room, window.drawn_for(), window.size())
        })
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
            if frame.shape.has_its_own_size()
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
