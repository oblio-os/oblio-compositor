use crate::{World, window::Window};

/// How far a window is with coming back after a restart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Returning {
    /// Its app isn't here yet. Nobody sees the window, but its place is kept.
    Awaited,
    /// Its app is here, and still has to draw it.
    Here,
}

impl Returning {
    /// Every window that was written down starts like this.
    pub fn at_first() -> Option<Self> {
        Some(Self::Awaited)
    }
}

// After a restart, the world is what it was, but every window waits for its app.
impl World {
    /// This window opens. If its app had it before the restart, it's that one again: you get the number it had.
    pub(crate) fn welcome_back(&mut self, id: u64) -> Option<u64> {
        let new = self.window(id)?;
        // The one with the same title. Several can have that, or none: then it's the newest, because that one Qt makes first, and
        // only apps made with Qt come back.
        let awaited = |window: &&Window| window.process == new.process && self.is_awaited(window.id);
        let same = |window: &&Window| awaited(window) && window.title == new.title;
        let old = self.windows().iter().rfind(same).or_else(|| self.windows().iter().rfind(awaited))?.id;

        let new = self.take(id)?;
        for dialog in self.dialogs_of_mut(id) {
            dialog.owner = Some(old);
        }
        let window = self.window_mut(old)?;
        window.returning = Some(Returning::Here);
        (window.app, window.title, window.draws_its_own_bar) = (new.app, new.title, new.draws_its_own_bar);
        window.owner = new.owner.or(window.owner);
        // You may have opened something else already.
        let desktop = window.desktop;
        self.make_way(desktop);
        Some(old)
    }

    pub(crate) fn is_awaited(&self, id: u64) -> bool {
        self.window(id).is_some_and(|window| window.returning == Some(Returning::Awaited))
    }

    /// The apps that we still wait for.
    pub fn awaited(&self) -> Vec<i32> {
        self.windows().iter().filter(|window| self.is_awaited(window.id)).map(|window| window.process).collect()
    }

    /// This app won't bring back the rest of its windows.
    pub fn stop_waiting_for(&mut self, process: i32) {
        let its_windows = self.windows().iter().filter(|window| window.process == process).map(|window| window.id);
        let gone: Vec<u64> = its_windows.filter(|id| self.is_awaited(*id)).collect();
        gone.into_iter().for_each(|id| self.close(id));
    }
}
