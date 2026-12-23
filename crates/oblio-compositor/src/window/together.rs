use std::time::{Duration, Instant};

use oblio_world::Deal;
use smithay::{
    reexports::wayland_server::{Resource, protocol::wl_surface::WlSurface},
    wayland::compositor::{Barrier, BufferAssignment, CompositorHandler, SurfaceAttributes, add_blocker, with_states},
};

use crate::{app::Oblio, wayland::drawn_size};

/// An app that's slower than this doesn't hold up the others. Its last picture is stretched until it's ready.
const LONGEST_WAIT: Duration = Duration::from_millis(150);

/// Tiles that change together. The world decides what changes and when everyone is ready. Here the pictures wait for that.
#[derive(Default)]
pub struct Together {
    /// When the change that's going on now started.
    since: Option<Instant>,
    waiting: Vec<Waiting>,
}

/// An app that's ready, and waits for the others.
struct Waiting {
    window: u64,
    deal: Deal,
    /// This holds its new picture back. Without one, the picture that's there now is also right for the deal.
    picture: Option<(Barrier, WlSurface)>,
}

impl Together {
    /// When we stop waiting for the change that's going on now.
    pub fn time_is_up(&self) -> Option<Instant> {
        Some(self.since? + LONGEST_WAIT)
    }

    /// This app needs no new picture for the deal, but the others may. Returns whether that's news.
    pub fn wait_without_picture(&mut self, window: u64, deal: Deal) -> bool {
        let known = self.waiting.iter().any(|waiting| waiting.window == window && waiting.deal == deal);
        if !known {
            self.waiting.push(Waiting { window, deal, picture: None });
        }
        !known
    }
}

impl Oblio {
    /// An app has a new picture for its window, and nobody has seen it yet. This is where it can be held back.
    pub fn window_draws(&mut self, surface: &WlSurface) {
        let Some(window) = self.window_of_mut(surface) else { return };
        let (id, deal) = (window.id, window.agreement.picture_comes());
        let new = with_states(surface, |states| {
            let mut said = states.cached_state.get::<SurfaceAttributes>();
            said.pending().buffer.as_ref().map(|buffer| matches!(buffer, BufferAssignment::NewBuffer(_)))
        });
        // Without anything to see, there's nothing to wait for either.
        if let Some(deal) = deal
            && new.unwrap_or(drawn_size(surface).is_some())
            && self.world.has_ready(id, deal)
        {
            let barrier = Barrier::new(false);
            add_blocker(surface, barrier.clone());
            self.together.waiting.push(Waiting { window: id, deal, picture: Some((barrier, surface.clone())) });
            self.changed = true;
        }
    }

    /// Show the tiles that everyone is ready for, and start the next change if there is one.
    pub fn change_tiles(&mut self) {
        loop {
            if self.together.time_is_up().is_some_and(|end| Instant::now() < end) && !self.world.change_is_ready() {
                return;
            }
            let changed = self.world.show_change();
            self.show_waiting(|waiting| changed.contains(&waiting.window));
            self.together.since = None;
            if !self.world.start_change() {
                break;
            }
            self.together.since = Some(Instant::now());
            // What was drawn for something else is no use any more, and the app may be waiting for us to take it.
            let world = &self.world;
            let useful = |waiting: &Waiting| {
                world.is_changing(waiting.window) && world.deal(waiting.window) == Some(waiting.deal)
            };
            let useless: Vec<u64> =
                self.together.waiting.iter().filter(|waiting| !useful(waiting)).map(|waiting| waiting.window).collect();
            self.show_waiting(|waiting| useless.contains(&waiting.window));
        }
        self.show_waiting(|_| true);
    }

    /// This window is gone. Its app can still be waiting for us to take its last picture.
    pub(super) fn stop_waiting(&mut self, id: u64) {
        self.show_waiting(|waiting| waiting.window == id);
    }

    /// These don't have to wait any longer.
    fn show_waiting(&mut self, which: impl Fn(&Waiting) -> bool) {
        let ready: Vec<Waiting> = self.together.waiting.extract_if(.., |waiting| which(waiting)).collect();
        ready.iter().flat_map(|waiting| &waiting.picture).for_each(|(barrier, _)| barrier.signal());
        for Waiting { window, deal, picture } in ready {
            self.changed = true;
            if let Some((_, surface)) = picture {
                if let Some(client) = surface.client() {
                    let display = self.wayland.display.clone();
                    self.client_compositor_state(&client).blocker_cleared(self, &display);
                }
            } else if let Some(window) = self.windows.iter_mut().find(|known| known.id == window) {
                window.agreement.keep_picture_for(deal);
                if self.world.learn(window.id, window.needs(), window.drawn()) {
                    self.look_again();
                }
            }
        }
    }
}
