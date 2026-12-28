/// The windows that are open, in the order that you used them. One that an app has only made isn't in here yet.
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Serialize, Deserialize)]
pub(crate) struct Used(Vec<u64>);

impl Used {
    /// You use it now, or it opens.
    pub fn now(&mut self, id: u64) {
        self.forget(id);
        self.0.push(id);
    }

    pub fn forget(&mut self, id: u64) {
        self.0.retain(|used| *used != id);
    }

    pub fn is_open(&self, id: u64) -> bool {
        self.0.contains(&id)
    }

    /// The one you used last first.
    pub fn last_first(&self) -> impl Iterator<Item = u64> {
        self.0.iter().rev().copied()
    }

    /// For what's written down: the one you used last at the end.
    pub fn from_before(all: Vec<u64>, is_there: impl Fn(u64) -> bool) -> Self {
        let mut used = Self::default();
        all.into_iter().filter(|id| is_there(*id)).for_each(|id| used.now(id));
        used
    }

    pub fn into_list(self) -> Vec<u64> {
        self.0
    }
}

/// The windows that you put away, in that order. Their dialogs are away too, but only the window they belong to is in here.
#[derive(Clone, Default, Serialize, Deserialize)]
pub(crate) struct Minimised(Vec<Away>);

#[derive(Clone, Copy, Serialize, Deserialize)]
struct Away {
    window: u64,
    /// It went away with everything else, because you wanted to see the desktop. It comes back like that too.
    with_all: bool,
}

impl Minimised {
    /// One that's away already stays what it was.
    pub fn put_away(&mut self, window: u64, with_all: bool) {
        if !self.has(window) {
            self.0.push(Away { window, with_all });
        }
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn has(&self, id: u64) -> bool {
        self.0.iter().any(|away| away.window == id)
    }

    pub fn bring_back(&mut self, id: u64) {
        self.0.retain(|away| away.window != id);
    }

    /// The ones that went away together, if they're one of these.
    pub fn bring_back_all(&mut self, which: impl Fn(u64) -> bool) {
        self.0.retain(|away| !(away.with_all && which(away.window)));
    }

    /// Only these can be in here.
    pub fn keep_only(&mut self, which: impl Fn(u64) -> bool) {
        self.0.retain(|away| which(away.window));
    }

    /// The one you put away last first.
    pub fn last_first(&self) -> impl Iterator<Item = u64> {
        self.0.iter().rev().map(|away| away.window)
    }

    /// For what's written down: all of them, and which of those went away together.
    pub fn from_before(all: Vec<u64>, together: &[u64]) -> Self {
        let mut minimised = Self::default();
        all.into_iter().for_each(|id| minimised.put_away(id, together.contains(&id)));
        minimised
    }

    pub fn into_lists(self) -> (Vec<u64>, Vec<u64>) {
        let together = self.0.iter().filter(|away| away.with_all).map(|away| away.window).collect();
        (self.0.iter().map(|away| away.window).collect(), together)
    }
}
