use serde::{Deserialize, Serialize};

use crate::{state::State, windows::Window};

/// How far a window is with coming back after a restart.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) enum Returning {
    /// Its app isn't here yet. Nobody sees the window, but its place is kept.
    Awaited,
    /// Its app is here, and still has to draw it.
    Here,
}

// After a restart, the world is what it was, but every window waits for its app.
impl State {
    /// A new window can be one from before the restart: then this is the number that it had.
    ///
    /// It's the one of its app with the same title, and of those a dialog for a dialog. Several can be left, or none: then it's the
    /// newest, because that one Qt makes first, and only apps made with Qt come back.
    pub(crate) fn was_here_as(&self, id: u64) -> Option<u64> {
        let new = self.window(id).filter(|_| !self.used.is_open(id))?;
        let awaited = self.windows.iter().filter(|old| old.process == new.process && self.is_awaited(old.id()));
        let same = |old: &&Window| (old.title == new.title, old.owner().is_some() == new.owner().is_some());
        awaited.max_by_key(same).map(Window::id)
    }

    /// This window is that one again.
    pub(crate) fn welcome_back(&mut self, id: u64, old: u64) {
        let Some(new) = self.windows.remove(id, Some(old)) else { return };
        if new.owner().is_some() {
            self.windows.set_owner(old, new.owner());
        }
        if let Some(window) = self.window_mut(old) {
            window.returning = Some(Returning::Here);
            (window.app, window.title, window.draws_its_own_bar) = (new.app, new.title, new.draws_its_own_bar);
        }
    }

    pub(crate) fn is_awaited(&self, id: u64) -> bool {
        self.window(id).is_some_and(|window| window.returning == Some(Returning::Awaited))
    }

    /// The apps that we still wait for.
    pub fn awaited(&self) -> Vec<i32> {
        self.windows.iter().filter(|window| self.is_awaited(window.id())).map(|window| window.process).collect()
    }

    /// This app won't bring back the rest of its windows.
    pub(crate) fn stop_waiting_for(&mut self, process: i32) {
        let its_windows = self.windows.iter().filter(|window| window.process == process).map(|window| window.id());
        let gone: Vec<u64> = its_windows.filter(|id| self.is_awaited(*id)).collect();
        gone.into_iter().for_each(|id| self.close(id));
    }
}
