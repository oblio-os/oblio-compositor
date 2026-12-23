use std::time::Duration;

use smithay::desktop::utils::send_frames_surface_tree;

use super::{AppWindow, Oblio};
use crate::screen::{Border, Picture};

// What there is to draw.
impl Oblio {
    /// The one in front first: the pointer, if we draw it, and then the windows.
    pub fn pictures(&self) -> Vec<Picture> {
        let windows = self.visible().into_iter().filter_map(|window| self.picture(window));
        self.cursor_picture().into_iter().chain(windows).collect()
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
            border: Some(border),
            bar: self.title_bar(window),
        })
    }

    /// The apps you can see may draw their next picture.
    pub fn tell_apps_drawn(&self, time: Duration) {
        let output = &self.wayland.output;
        let windows = self.visible().into_iter().map(|window| window.surface.wl_surface().clone());
        for surface in self.cursor_picture().map(|cursor| cursor.surface).into_iter().chain(windows) {
            send_frames_surface_tree(&surface, output, time, None, |_, _| Some(output.clone()));
        }
    }
}
