use std::time::{Duration, Instant};

use oblio_world::Deal;
use smithay::{
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    wayland::compositor::{Barrier, add_blocker},
};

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
    /// Its new picture. Without one, the picture that's there now is also right for the deal.
    picture: Option<Held>,
}

/// A new picture that nobody sees yet, on this surface. The last one stays until this one may go.
#[derive(Clone)]
pub struct Held {
    barrier: Barrier,
    surface: WlSurface,
}

impl Held {
    /// This only works for a picture that just comes.
    pub fn back(surface: &WlSurface) -> Self {
        let barrier = Barrier::new(false);
        add_blocker(surface, barrier.clone());
        Self { barrier, surface: surface.clone() }
    }

    /// It may go. Smithay has to hear that too: it looks which pictures of this app can go now.
    pub fn let_go(self) -> WlSurface {
        self.barrier.signal();
        self.surface
    }
}

/// It doesn't have to wait any longer.
pub enum Shows {
    /// This new picture.
    New(Held),
    /// The one that was there, for this deal.
    Kept(u64, Deal),
}

impl Together {
    /// Now a change starts, or there's none any more.
    pub fn change(&mut self, since: Option<Instant>) {
        self.since = since;
    }

    /// When we stop waiting for the change that's going on now.
    pub fn time_is_up(&self) -> Option<Instant> {
        Some(self.since? + LONGEST_WAIT)
    }

    /// This app has a picture for the deal. You don't see it yet.
    pub fn wait_with(&mut self, window: u64, deal: Deal, picture: Held) {
        self.waiting.push(Waiting { window, deal, picture: Some(picture) });
    }

    /// This app needs no new picture for the deal, but the others may. Returns whether that's news.
    pub fn wait_without_picture(&mut self, window: u64, deal: Deal) -> bool {
        let known = self.waiting.iter().any(|waiting| waiting.window == window && waiting.deal == deal);
        if !known {
            self.waiting.push(Waiting { window, deal, picture: None });
        }
        !known
    }

    /// The windows that wait with something like this.
    pub fn waiting(&self, with: impl Fn(u64, Deal) -> bool) -> Vec<u64> {
        let waiting = self.waiting.iter().filter(|waiting| with(waiting.window, waiting.deal));
        waiting.map(|waiting| waiting.window).collect()
    }

    /// These don't have to wait any longer.
    pub fn show(&mut self, which: impl Fn(u64) -> bool) -> Vec<Shows> {
        let ready: Vec<Waiting> = self.waiting.extract_if(.., |waiting| which(waiting.window)).collect();
        let shows = |waiting: Waiting| match waiting.picture {
            Some(picture) => Shows::New(picture),
            None => Shows::Kept(waiting.window, waiting.deal),
        };
        ready.into_iter().map(shows).collect()
    }
}
