use std::{mem, time::Duration};

use oblio_world::{Edges, Place};
use smithay::{
    desktop::{
        WindowSurfaceType,
        utils::{bbox_from_surface_tree, send_frames_surface_tree, under_from_surface_tree},
    },
    reexports::{
        wayland_protocols::xdg::shell::server::xdg_toplevel::State, wayland_server::protocol::wl_surface::WlSurface,
    },
    utils::{Logical, Point, Rectangle},
    wayland::{
        compositor::with_states,
        shell::xdg::{SurfaceCachedState, ToplevelSurface, XdgToplevelSurfaceData},
    },
};

use super::{AppWindow, Frame, Oblio};
use crate::screen::{Border, Picture};

/// No window gets smaller than this, in pixels.
const SMALLEST: (i32, i32) = (160, 100);

/// Between the world, which only knows numbers, and the real windows of apps.
impl Oblio {
    /// The windows you can see, the one in front first.
    fn on_screen(&self) -> Vec<&AppWindow> {
        self.world.on_screen().into_iter().filter_map(|id| self.window(id)).collect()
    }

    pub fn window(&self, id: u64) -> Option<&AppWindow> {
        self.windows.iter().find(|window| window.id == id)
    }

    /// The window in front, if this desktop has one.
    pub fn front(&self) -> Option<&AppWindow> {
        self.on_screen().first().copied()
    }

    /// The window under the pointer, which part of it (a surface), and where that part starts.
    pub fn under_mouse(&self) -> Option<(u64, WlSurface, Point<f64, Logical>)> {
        self.on_screen().into_iter().find_map(|window| {
            let corner = self.corner(window);
            let (surface, start) =
                under_from_surface_tree(window.surface.wl_surface(), self.mouse, corner, WindowSurfaceType::ALL)?;
            Some((window.id, surface, start.to_f64()))
        })
    }

    /// The edge you'd pull by clicking now. You can grab it from just as far on both sides of the border. Only the buttons on a
    /// title bar come first.
    pub fn edge_under_mouse(&self) -> Option<(u64, Edges)> {
        let mouse = self.mouse.to_i32_floor::<i32>();
        let area = self.window_settings.resize_area;
        if let Some((_, Some(_))) = self.title_bar_under_mouse() {
            return None;
        }
        for window in self.on_screen() {
            let Some(place) = self.shown(window.id) else { continue };
            if let Some(edges) = place.edges_at(mouse.x, mouse.y, window.frame.border + area, area) {
                return Some((window.id, edges));
            }
            if place.contains(mouse.x, mouse.y) {
                return None;
            }
        }
        None
    }

    /// What there is to draw, the one in front first: the pointer, if we draw it, and then the windows.
    pub fn pictures(&self) -> Vec<Picture> {
        let in_use = self.world.keyboard();
        let look = &self.window_settings;
        let picture = |window: &AppWindow| {
            // Until the app has drawn something, there's nothing to put a border around.
            let place = self.shown(window.id).filter(|_| !geometry(&window.surface).is_empty());
            Picture {
                surface: window.surface.wl_surface().clone(),
                corner: self.corner(window),
                border: place.map(|place| Border {
                    place,
                    width: window.frame.border,
                    radius: look.corner_radius,
                    color: if in_use == Some(window.id) { look.accent_color } else { look.inactive_color },
                }),
                bar: place.and_then(|_| self.title_bar(window)),
            }
        };
        self.cursor_picture().into_iter().chain(self.on_screen().into_iter().map(picture)).collect()
    }

    /// Tell the apps what changed about their windows. An app that hasn't answered yet gets the newest state later, instead of
    /// a pile of old ones.
    pub fn tell_apps_their_state(&mut self) {
        let mut windows = mem::take(&mut self.windows);
        for window in &mut windows {
            if window.surface.is_initial_configure_sent() && has_answered(&window.surface) {
                let frame = self.set_state(window);
                window.ask(window.surface.send_pending_configure(), frame);
            }
        }
        self.windows = windows;
    }

    /// A new window waits for its first state before it draws anything.
    pub fn tell_app_its_first_state(&mut self, surface: &WlSurface) {
        let new = |window: &AppWindow| window.surface.wl_surface() == surface;
        if let Some(at) = self.windows.iter().position(new)
            && !self.windows[at].surface.is_initial_configure_sent()
        {
            let frame = self.set_state(&self.windows[at]);
            let window = &mut self.windows[at];
            window.ask(Some(window.surface.send_configure()), frame);
        }
    }

    /// How big its window is, whether it's the one in use, and whether you're resizing it. Returns the frame it makes room for.
    fn set_state(&self, window: &AppWindow) -> Frame {
        // Apps draw no shadow, round corners or edges of their own when all four sides are taken.
        const TAKEN: [State; 4] = [State::TiledLeft, State::TiledRight, State::TiledTop, State::TiledBottom];

        let (id, frame) = (window.id, self.wanted_frame(window.id));
        window.surface.with_pending_state(|state| {
            let place = self.world.place(id).map(|place| place.inside(frame.border, frame.bar));
            state.size = place.map(|place| (place.width, place.height).into());
            state.states.unset(State::Activated);
            state.states.unset(State::Resizing);
            if self.world.keyboard() == Some(id) {
                state.states.set(State::Activated);
            }
            if self.is_resizing(id) {
                state.states.set(State::Resizing);
            }
            for side in TAKEN {
                state.states.set(side);
            }
        });
        frame
    }

    /// The apps you can see may draw their next picture.
    pub fn tell_apps_drawn(&self, time: Duration) {
        let output = &self.wayland.output;
        for Picture { surface, .. } in self.pictures() {
            send_frames_surface_tree(&surface, output, time, None, |_, _| Some(output.clone()));
        }
    }

    /// Where a window is on the screen, with its border and title bar, in the size its app really drew.
    pub fn shown(&self, id: u64) -> Option<Place> {
        let window = self.window(id)?;
        let size = geometry(&window.surface).size;
        let Frame { border, bar } = window.frame;
        // An app that hasn't drawn anything yet has no size.
        if size.is_empty() {
            self.world.place(id)
        } else {
            self.world.shown(id, size.w + 2 * border, size.h + 2 * border + bar)
        }
    }

    /// The frame this window should have. It gets it as soon as the app has made room.
    fn wanted_frame(&self, id: u64) -> Frame {
        let bar = if self.world.has_title_bar(id) { self.theme.bar_height } else { 0 };
        Frame { border: self.window_settings.border_width, bar }
    }

    /// The smallest a window may get: what the app needs, and never too small to grab.
    pub fn smallest(&self, id: u64) -> (i32, i32) {
        let app = self.window(id).map(|window| cached(&window.surface).min_size);
        let app = app.unwrap_or_default();
        let frame = self.wanted_frame(id);
        let borders = 2 * frame.border;
        ((app.w + borders).max(SMALLEST.0), (app.h + borders + frame.bar).max(SMALLEST.1))
    }

    /// Where to put an app's picture so that the window itself is at its place.
    fn corner(&self, window: &AppWindow) -> Point<i32, Logical> {
        let place = self.shown(window.id).map(|place| place.inside(window.frame.border, window.frame.bar));
        let place = place.map(|place| Point::from((place.x, place.y))).unwrap_or_default();
        place - geometry(&window.surface).loc
    }
}

/// Which part of an app's picture is the window. Some apps draw their title bar or a shadow outside of it, and say so.
fn geometry(window: &ToplevelSurface) -> Rectangle<i32, Logical> {
    cached(window).geometry.unwrap_or_else(|| bbox_from_surface_tree(window.wl_surface(), (0, 0)))
}

/// What the app said about its window with its last picture.
fn cached(window: &ToplevelSurface) -> SurfaceCachedState {
    with_states(window.wl_surface(), |states| *states.cached_state.get::<SurfaceCachedState>().current())
}

/// Has the app answered the last thing we told it?
fn has_answered(window: &ToplevelSurface) -> bool {
    with_states(window.wl_surface(), |states| {
        let about = states.data_map.get::<XdgToplevelSurfaceData>();
        about.and_then(|about| about.lock().ok()).is_none_or(|about| about.pending_configures().is_empty())
    })
}
