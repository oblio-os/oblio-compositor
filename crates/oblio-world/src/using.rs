use crate::{DesktopNumber, Shape, state::State};

// Which window is in use, which ones are away, and which ones you see.
impl State {
    /// Use this window: it comes in front of the others like it. If it's minimised it comes back, and if it's on another desktop,
    /// we go there.
    pub(crate) fn use_window(&mut self, id: u64) {
        if let Some(desktop) = self.desktop_of(id) {
            self.desktops.show(desktop);
            self.used.now(id);
            self.minimised.bring_back(self.main_window(id));
            self.path = None;
        }
    }

    /// Go back to the window used before this one, on this desktop. Without another window it does nothing.
    pub(crate) fn use_previous(&mut self) {
        if let Some(id) = self.on_screen().get(1) {
            self.use_window(*id);
        }
    }

    /// Put a window away, and everything that belongs with it. It keeps everything: its desktop, place and shape.
    pub(crate) fn minimise(&mut self, id: u64) {
        if self.window(id).is_some() {
            self.minimised.put_away(self.main_window(id), false);
        }
    }

    /// Bring back the window that was minimised last. If it's on another desktop, we go there.
    pub(crate) fn bring_back_last(&mut self) {
        // Its dialog, if you used that last.
        let last_of =
            |main: u64| self.used.last_first().find(|id| self.main_window(*id) == main && !self.is_awaited(*id));
        let last = self.minimised.last_first().find_map(last_of);
        last.into_iter().for_each(|id| self.use_window(id));
    }

    pub(crate) fn is_minimised(&self, id: u64) -> bool {
        !self.minimised.is_empty() && self.minimised.has(self.main_window(id))
    }

    /// The windows on this desktop that aren't minimised, the one you used last first.
    pub fn on_screen(&self) -> Vec<u64> {
        self.on_desktop(self.desktop())
    }

    /// The same for any desktop.
    pub(crate) fn on_desktop(&self, desktop: DesktopNumber) -> Vec<u64> {
        self.last_first_on(desktop).collect()
    }

    fn last_first_on(&self, desktop: DesktopNumber) -> impl Iterator<Item = u64> {
        let here =
            move |id: &u64| self.desktop_of(*id) == Some(desktop) && !self.is_minimised(*id) && !self.is_awaited(*id);
        self.used.last_first().filter(here)
    }

    /// The one you used last, if there is any. That's the one in use.
    pub fn last_used(&self) -> Option<u64> {
        // This is asked for each window, so it doesn't look at all of them.
        self.last_first_on(self.desktop()).next()
    }

    /// The ones you can see, the one in front first. What kind of place they have says who that is, and of the same kind the one you
    /// used last. What you see of a window decides, until its app has drawn the next shape. Only one that covers others steps back
    /// at once, or a slow app would hide what you use.
    pub fn visible(&self) -> Vec<u64> {
        let depth = |id: &u64| {
            let next = self.shape(*id);
            let seen = self.shape_shown(*id).unwrap_or(next);
            if seen.covers() { seen.depth().max(next.depth()) } else { seen.depth() }
        };
        let mut windows = self.on_screen();
        windows.sort_by_key(depth);
        windows = self.dialogs_first(&windows);
        // Without a picture there's nothing to hide the others with.
        let hides = |id: &u64| self.shape_shown(*id).is_some_and(Shape::covers) && self.shape(*id).covers();
        if let Some(front) = windows.iter().position(hides) {
            windows.truncate(front + 1);
        }
        windows
    }

    /// The ones whose app should draw. One that you can't see rests, but first it draws what it should: then it's right when you
    /// see it again.
    pub fn awake(&self) -> Vec<u64> {
        let visible = self.visible();
        let windows = self.windows.iter().map(|window| (window.id(), window.drawn.map(|drawn| drawn.deal)));
        windows.filter(|(id, drawn)| visible.contains(id) || *drawn != self.deal(*id)).map(|(id, _)| id).collect()
    }

    /// Do you see a fullscreen window now? Then panels are behind it too.
    pub fn shows_fullscreen(&self) -> bool {
        self.visible().into_iter().any(|id| self.shape_shown(id) == Some(Shape::Fullscreen))
    }

    fn shape_shown(&self, id: u64) -> Option<Shape> {
        self.window(id)?.drawn_shape()
    }
}
