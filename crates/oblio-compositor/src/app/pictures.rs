use std::time::Duration;

use oblio_world::Shape;
use smithay::{
    desktop::utils::send_frames_surface_tree, input::pointer::CursorImageStatus,
    reexports::wayland_server::protocol::wl_surface::WlSurface,
};

use super::Oblio;
use crate::{
    layer::Layer,
    screen::{Border, Drawing, Outline, Picture, Scene},
    theme::{drawn, soft_accent},
    window::AppWindow,
};

// What there is to draw.
impl Oblio {
    /// Everything, from front to back. A menu of something behind the windows is still in front of them.
    pub(super) fn scene(&self) -> Scene {
        let (front, back) = self.visible_layers();
        let drawing = |layer: &&Layer| Drawing { surface: layer.surface().clone(), fit: layer.fit() };
        // Where the arrows would take you. Not while you drag something: then you hold the key for that.
        let guides = self.direction_guide.is_shown() && !self.holds_something();
        let guided = if guides { self.world.within_reach() } else { Vec::new() };
        let picture = |id| self.picture(self.windows.get(id)?, guided.contains(&id));
        let popups = front.iter().chain(&back).flat_map(|layer| self.layer_popups(layer));
        Scene {
            front: popups.chain(front.iter().map(drawing)).collect(),
            windows: self.world.visible().into_iter().filter_map(picture).collect(),
            leaving: self.world.leaving(),
            outline: self.outline(),
            back: back.iter().map(drawing).collect(),
        }
    }

    /// You hold a window against an edge of the screen.
    fn outline(&self) -> Option<Outline> {
        let (grip, place) = (self.world.holding()?, self.world.landing()?);
        let radius = self.settings.windows.corner_radius;
        // As thick as a border, but you also see it when windows have none.
        let inner = place.inside(self.world.choices().sizes.border.max(2));
        let border = Border { outer: place, inner, radius, color: drawn(self.settings.theme.accent) };
        Some(Outline { window: grip.window(), border })
    }

    /// Until the app has drawn something, there's nothing to put a border around.
    fn picture(&self, window: &AppWindow, guided: bool) -> Option<Picture> {
        let (place, frame) = (self.world.shown(window.id())?, self.world.frame_shown(window.id())?);
        let look = &self.settings.windows;
        let color = match self.in_use() {
            Some(id) if id == window.id() => drawn(self.settings.theme.accent),
            _ if guided => soft_accent(&self.settings.theme, look.inactive_color),
            _ => drawn(look.inactive_color),
        };
        let border = Border {
            outer: place,
            inner: frame.inside(place),
            // Nothing to round in the corners of the screen.
            radius: if frame.shape == Shape::Fullscreen { 0 } else { look.corner_radius },
            color,
        };
        Some(Picture {
            window: window.id(),
            surface: window.surface().clone(),
            skip: window.geometry().loc,
            fit: self.world.fit(window.id())?,
            border,
            bar: self.title_bar(window),
            popups: self.window_popups(window),
        })
    }

    /// Everything that programs should draw now.
    pub(super) fn surfaces(&self) -> Vec<WlSurface> {
        let (front, back) = self.visible_layers();
        let of_layer = |layer: &Layer| (layer.surface().clone(), self.layer_popups(layer));
        let of_window = |window: &AppWindow| (window.surface().clone(), self.window_popups(window));
        let layers = front.into_iter().chain(back).map(of_layer);
        let with_popups = |(surface, popups): (WlSurface, Vec<Drawing>)| {
            popups.into_iter().map(|popup| popup.surface).chain([surface])
        };
        let windows = self.world.awake().into_iter().filter_map(|id| self.windows.get(id));
        layers.chain(windows.map(of_window)).flat_map(with_popups).collect()
    }

    /// The apps that are awake may draw their next picture. And each one hears whether you see it.
    pub fn tell_apps_drawn(&self, time: Duration) {
        let output = &self.wayland.output;
        let cursor = if let CursorImageStatus::Surface(surface) = self.mouse.status(self.world.holding()) {
            Some(surface)
        } else {
            None
        };
        let shown: Vec<WlSurface> = self.surfaces().into_iter().chain(cursor).collect();
        let windows = self.windows.iter().map(AppWindow::surface);
        windows.filter(|window| !shown.contains(window)).for_each(|window| self.wayland.tell_its_screen(window, false));
        for surface in shown {
            self.wayland.tell_its_screen(&surface, true);
            send_frames_surface_tree(&surface, output, time, None, |_, _| Some(output.clone()));
        }
    }
}
