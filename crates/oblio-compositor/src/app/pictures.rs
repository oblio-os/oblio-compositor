use std::time::Duration;

use smithay::{
    desktop::utils::send_frames_surface_tree, input::pointer::CursorImageStatus,
    reexports::wayland_server::protocol::wl_surface::WlSurface,
};

use super::Oblio;
use crate::{
    layer::Layer,
    screen::{Border, Drawing, Picture, Scene},
    window::AppWindow,
};

// What there is to draw.
impl Oblio {
    /// Everything, from front to back. A menu of something behind the windows is still in front of them.
    pub fn scene(&self) -> Scene {
        let (front, back) = self.visible_layers();
        let drawing = |layer: &&Layer| Drawing { surface: layer.surface().clone(), fit: layer.fit() };
        let popups = front.iter().chain(&back).flat_map(|layer| self.layer_popups(layer));
        Scene {
            front: popups.chain(front.iter().map(drawing)).collect(),
            windows: self.visible_windows().filter_map(|window| self.picture(window)).collect(),
            back: back.iter().map(drawing).collect(),
        }
    }

    fn visible_windows(&self) -> impl Iterator<Item = &AppWindow> {
        self.world.visible().into_iter().filter_map(|id| self.window(id))
    }

    /// Until the app has drawn something, there's nothing to put a border around.
    fn picture(&self, window: &AppWindow) -> Option<Picture> {
        let (place, frame) = (self.world.shown(window.id)?, self.world.frame_shown(window.id)?);
        let look = &self.window_settings;
        let in_use = self.in_use() == Some(window.id);
        let border = Border {
            outer: place,
            inner: frame.inside(place),
            // In the corners of the screen there's nothing to round.
            radius: if frame.shape.fills_the_screen() { 0 } else { look.corner_radius },
            color: if in_use { self.theme.accent } else { look.inactive_color },
        };
        Some(Picture {
            surface: window.surface().clone(),
            skip: window.geometry().loc,
            fit: self.world.fit(window.id)?,
            border,
            bar: self.title_bar(window),
            popups: self.window_popups(window),
        })
    }

    /// Everything that programs draw and you can see now.
    pub fn surfaces(&self) -> Vec<WlSurface> {
        let (front, back) = self.visible_layers();
        let of_layer = |layer: &Layer| (layer.surface().clone(), self.layer_popups(layer));
        let of_window = |window: &AppWindow| (window.surface().clone(), self.window_popups(window));
        let layers = front.into_iter().chain(back).map(of_layer);
        let with_popups = |(surface, popups): (WlSurface, Vec<Drawing>)| {
            popups.into_iter().map(|popup| popup.surface).chain([surface])
        };
        layers.chain(self.visible_windows().map(of_window)).flat_map(with_popups).collect()
    }

    /// The apps you can see may draw their next picture.
    pub fn tell_apps_drawn(&self, time: Duration) {
        let output = &self.wayland.output;
        let cursor = if let CursorImageStatus::Surface(surface) = self.cursor_status() { Some(surface) } else { None };
        for surface in self.surfaces().into_iter().chain(cursor) {
            send_frames_surface_tree(&surface, output, time, None, |_, _| Some(output.clone()));
        }
    }
}
