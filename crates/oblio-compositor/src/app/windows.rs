use std::time::Duration;

use smithay::{
    desktop::{
        WindowSurfaceType,
        utils::{send_frames_surface_tree, under_from_surface_tree},
    },
    reexports::{
        wayland_protocols::xdg::shell::server::xdg_toplevel::State, wayland_server::protocol::wl_surface::WlSurface,
    },
    utils::{Logical, Point},
    wayland::{
        compositor::with_states,
        shell::xdg::{SurfaceCachedState, ToplevelSurface},
    },
};

use super::Oblio;
use crate::screen::Picture;

/// Between the world, which only knows numbers, and the real windows of apps.
impl Oblio {
    /// The windows you can see, the one in front first.
    fn on_screen(&self) -> Vec<&(u64, ToplevelSurface)> {
        let real = |id| self.windows.iter().find(|(open, _)| *open == id);
        self.world.on_screen().into_iter().filter_map(real).collect()
    }

    /// The window in front, if this desktop has one.
    pub fn front(&self) -> Option<&ToplevelSurface> {
        self.on_screen().first().map(|(_, window)| window)
    }

    /// The window under the pointer, which part of it (a surface), and where that part starts.
    pub fn under_mouse(&self) -> Option<(u64, WlSurface, Point<f64, Logical>)> {
        self.on_screen().into_iter().find_map(|(id, window)| {
            let corner = self.corner(*id, window);
            let (surface, start) =
                under_from_surface_tree(window.wl_surface(), self.mouse, corner, WindowSurfaceType::ALL)?;
            Some((*id, surface, start.to_f64()))
        })
    }

    /// What there is to draw, the window in front first.
    pub fn pictures(&self) -> Vec<Picture> {
        let picture = |(id, window): &(u64, ToplevelSurface)| Picture {
            surface: window.wl_surface().clone(),
            corner: self.corner(*id, window),
        };
        self.on_screen().into_iter().map(picture).collect()
    }

    /// Apps look different when they're the one in use.
    pub fn tell_apps_which_is_in_use(&self) {
        let front = self.front();
        for (_, window) in &self.windows {
            window.with_pending_state(|state| {
                if front == Some(window) {
                    state.states.set(State::Activated);
                } else {
                    state.states.unset(State::Activated);
                }
            });
            window.send_pending_configure();
        }
    }

    /// The apps you can see may draw their next picture.
    pub fn tell_apps_drawn(&self, time: Duration) {
        let output = &self.wayland.output;
        for (_, window) in self.on_screen() {
            send_frames_surface_tree(window.wl_surface(), output, time, None, |_, _| Some(output.clone()));
        }
    }

    /// Where to put an app's picture so that the window itself is at its place. Some apps draw their title bar or a shadow
    /// outside of it, and say so in the window's "geometry".
    fn corner(&self, id: u64, window: &ToplevelSurface) -> Point<i32, Logical> {
        let geometry = with_states(window.wl_surface(), |states| {
            states.cached_state.get::<SurfaceCachedState>().current().geometry
        });
        let place = self.world.place(id).map(|place| Point::from((place.x, place.y))).unwrap_or_default();
        place - geometry.unwrap_or_default().loc
    }
}
