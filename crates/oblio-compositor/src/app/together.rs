// Tiles change in one picture. The world says which and when, and `window/together.rs` holds back the pictures until then.

use std::time::Instant;

use oblio_world::Deal;
use smithay::{
    reexports::wayland_server::{Resource, protocol::wl_surface::WlSurface},
    wayland::compositor::CompositorHandler,
};

use super::{Oblio, wayland::still_drawing};
use crate::window::{Held, Shows};

impl Oblio {
    /// An app has a new picture, and nobody has seen it yet. This is where it's held back, for as long as it has to.
    pub(super) fn app_draws(&mut self, surface: &WlSurface) {
        let (is_for, picture) = (self.windows.picture_comes(surface), Held::back(surface));
        // The graphics card may not be done with it. You keep seeing the last one until it is: otherwise everything on the screen would have
        // to wait for this one app.
        if let Some(drawing) = still_drawing(surface) {
            let finished = picture.clone();
            let hears = self.wayland.events.insert_source(drawing, move |(), _, oblio| {
                let goes = oblio.is_finished(is_for, finished.clone());
                goes.into_iter().for_each(|picture| oblio.shows(picture));
                Ok(())
            });
            if hears.is_ok() {
                return;
            }
            // Then the card waits for it while it draws the screen. That looks right too.
        }
        // Smithay is about to look at it, so it doesn't have to hear that this one may go.
        self.is_finished(is_for, picture).into_iter().for_each(|picture| _ = picture.let_go());
    }

    /// Only a finished picture makes a window ready. Returns it when it doesn't have to wait for others.
    fn is_finished(&mut self, is_for: Option<(u64, Deal)>, picture: Held) -> Option<Held> {
        match is_for {
            Some((id, deal)) if self.world.has_ready(id, deal) => {
                self.together.wait_with(id, deal, picture);
                None
            }
            _ => Some(picture),
        }
    }

    /// From now on you see it, unless one before it still has to wait.
    fn shows(&mut self, picture: Held) {
        if let Some(client) = picture.let_go().client() {
            let display = self.wayland.display.clone();
            self.client_compositor_state(&client).blocker_cleared(self, &display);
        }
    }

    /// Show the tiles that everyone is ready for, and start the next change if there is one.
    pub(super) fn change_tiles(&mut self) {
        loop {
            if self.together.time_is_up().is_some_and(|end| Instant::now() < end) && !self.world.change_is_ready() {
                return;
            }
            let changed = self.world.show_change();
            self.show_waiting(|window| changed.contains(&window));
            let starts = self.world.start_change();
            self.together.change(starts.then(Instant::now));
            if !starts {
                break;
            }
            // What was drawn for something else is no use any more, and the app may be waiting for us to take it.
            let world = &self.world;
            let useless = self.together.waiting(|id, deal| !(world.is_changing(id) && world.deal(id) == Some(deal)));
            self.show_waiting(|window| useless.contains(&window));
        }
        self.show_waiting(|_| true);
    }

    /// These windows don't have to wait any longer.
    pub(super) fn show_waiting(&mut self, which: impl Fn(u64) -> bool) {
        for shows in self.together.show(which) {
            match shows {
                Shows::New(picture) => self.shows(picture),
                Shows::Kept(id, deal) => {
                    self.windows.keep_picture_for(id, deal);
                    self.learn(id);
                }
            }
        }
    }
}
