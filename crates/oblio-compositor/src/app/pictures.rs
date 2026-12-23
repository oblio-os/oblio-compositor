use std::time::Duration;

use smithay::{
    desktop::utils::send_frames_surface_tree, input::pointer::CursorImageStatus,
    reexports::wayland_server::protocol::wl_surface::WlSurface,
};

use super::{AppWindow, Oblio};
use crate::screen::{Border, Picture};

// What there is to draw.
impl Oblio {
    /// The windows, the one in front first.
    pub fn pictures(&self) -> Vec<Picture> {
        self.visible().into_iter().filter_map(|window| self.picture(window)).collect()
    }

    /// Until the app has drawn something, there's nothing to put a border around.
    fn picture(&self, window: &AppWindow) -> Option<Picture> {
        let place = self.shown(window).filter(|_| window.is_drawn())?;
        let (look, frame) = (&self.window_settings, window.frame());
        let in_use = self.world.keyboard() == Some(window.id);
        let border = Border {
            outer: place,
            inner: frame.inside(place),
            // In the corners of the screen there's nothing to round.
            radius: if frame.shape.fills_the_screen() { 0 } else { look.corner_radius },
            color: if in_use { look.accent_color } else { look.inactive_color },
        };
        Some(Picture {
            surface: window.surface.wl_surface().clone(),
            skip: window.geometry().loc,
            fit: self.fit(window)?,
            border,
            bar: self.title_bar(window),
            popups: self.popups(window),
        })
    }

    /// Everything apps draw that you can see now: their windows and popups.
    pub fn surfaces(&self) -> Vec<WlSurface> {
        let of = |window: &AppWindow| {
            let popups = self.popups(window).into_iter().map(|(popup, _)| popup);
            popups.chain([window.surface.wl_surface().clone()]).collect::<Vec<_>>()
        };
        self.visible().into_iter().flat_map(of).collect()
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
