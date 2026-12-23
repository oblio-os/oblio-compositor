use std::mem;

use oblio_world::{Frame, Shape};
use smithay::reexports::{
    wayland_protocols::xdg::shell::server::xdg_toplevel::State, wayland_server::protocol::wl_surface::WlSurface,
};

use super::{AppWindow, Deal, Oblio};

/// No window gets smaller than this, in pixels.
const SMALLEST: (i32, i32) = (160, 100);

/// Apps draw no shadow, round corners or edges of their own when all four sides are taken.
const TAKEN: [State; 4] = [State::TiledLeft, State::TiledRight, State::TiledTop, State::TiledBottom];

// What we tell apps about their windows.
impl Oblio {
    /// Tell the apps what changed. An app that hasn't answered yet gets the newest state later, instead of a pile of old ones.
    pub fn tell_apps_their_state(&mut self) {
        let visible: Vec<u64> = self.visible().iter().map(|window| window.id).collect();
        let mut windows = mem::take(&mut self.windows);
        for window in &mut windows {
            if window.surface.is_initial_configure_sent() && window.has_answered() {
                let deal = self.set_state(window, visible.contains(&window.id));
                let message = if mem::take(&mut window.wants_answer) {
                    Some(window.surface.send_configure())
                } else {
                    window.surface.send_pending_configure()
                };
                window.ask(message, deal);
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
            let deal = self.set_state(&self.windows[at], true);
            let window = &mut self.windows[at];
            window.ask(Some(window.surface.send_configure()), deal);
        }
    }

    /// How big its window is, its shape, whether it's the one in use, and so on. Returns what the app will draw for.
    fn set_state(&self, window: &AppWindow, visible: bool) -> Deal {
        let (id, frame) = (window.id, self.wanted_frame(window.id));
        let room =
            self.world.place(id).map(|place| frame.room(place, window.needs())).map(|room| (room.width, room.height));
        window.surface.with_pending_state(|state| {
            state.size = room.map(Into::into);
            let about = [
                (State::Activated, self.world.keyboard() == Some(id)),
                (State::Resizing, self.is_resizing(id)),
                (State::Maximized, frame.shape == Shape::Maximised),
                (State::Fullscreen, frame.shape == Shape::Fullscreen),
                // Nobody sees it, so the app needn't draw.
                (State::Suspended, !visible),
            ];
            for (what, is) in about.into_iter().chain(TAKEN.map(|side| (side, true))) {
                if is {
                    state.states.set(what);
                } else {
                    state.states.unset(what);
                }
            }
        });
        Deal { frame, room: room.unwrap_or_default() }
    }

    /// The frame this window should have. It gets it as soon as the app has made room.
    fn wanted_frame(&self, id: u64) -> Frame {
        let shape = self.world.shape(id);
        if shape == Shape::Fullscreen {
            return Frame { shape, border: 0, bar: 0 };
        }
        let bar = if self.world.has_title_bar(id) { self.title_bar_settings.height } else { 0 };
        Frame { shape, border: self.window_settings.border_width, bar }
    }

    /// The smallest a window may get: what the app needs, and never too small to grab.
    pub fn smallest(&self, id: u64) -> (i32, i32) {
        let app = self.window(id).map(AppWindow::needs).unwrap_or_default();
        let (width, height) = self.wanted_frame(id).around(app);
        (width.max(SMALLEST.0), height.max(SMALLEST.1))
    }
}
