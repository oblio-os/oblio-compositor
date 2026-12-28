use crate::{DesktopNumber, Shape, state::State, windows::Window};

// What's always true, whatever you do. `World` runs this after every change, so nothing that you add has to think of it. An action only
// says what you want, and never calls a rule itself.
impl State {
    /// Running it twice is the same as once.
    pub(crate) fn settle(&mut self) {
        self.rules_about_windows();
        // Letting go changes things too.
        if self.you_only_hold_whats_there() {
            self.rules_about_windows();
        }
        self.all_desktops().for_each(|desktop| self.tiles_are_clean(desktop));
        self.a_window_you_let_go_of_settles();
        self.arrows_know_the_tiles_they_made();
        self.your_hand_knows_the_tiles_it_made();
        self.another_screen_shows_at_once();
    }

    fn rules_about_windows(&mut self) {
        self.every_window_has_a_desktop();
        self.only_whole_windows_are_minimised();
        self.all_desktops().for_each(|desktop| self.what_you_use_is_never_hidden(desktop));
    }

    /// What's on a desktop that's gone moves to the last one that's still there.
    fn every_window_has_a_desktop(&mut self) {
        let last = self.last_desktop();
        self.go_to(self.desktop().min(last));
        let is_open = |id: &u64| self.used.is_open(*id);
        // In the order of use, and after them the ones that didn't open yet.
        let unopened = self.windows.iter().map(Window::id).filter(|id| !is_open(id));
        let mut windows: Vec<u64> = self.used.last_first().collect();
        windows.reverse();
        windows.extend(unopened);
        windows.retain(|id| self.desktop_of(*id).is_some_and(|desktop| !self.has_desktop(desktop)));
        windows.into_iter().for_each(|id| self.put_on(id, last));
    }

    /// Not one that's gone. And a dialog is away with the window that it belongs to, so only that one is written down.
    fn only_whole_windows_are_minimised(&mut self) {
        let windows = &self.windows;
        self.minimised.keep_only(|id| windows.get(id).is_some_and(|window| window.owner().is_none()));
    }

    /// The windows that you used before it make way. A fullscreen one gets maximised, whatever comes. A maximised one goes back to its own
    /// place for a tile, because that's behind it, and for the next one that you maximise.
    fn what_you_use_is_never_hidden(&mut self, desktop: DesktopNumber) {
        let mut needs_the_tiled_space = false;
        for (at, id) in self.on_desktop(desktop).into_iter().enumerate() {
            if let Some(window) = self.window_mut(id) {
                if window.fullscreen && at > 0 {
                    (window.fullscreen, window.maximised) = (false, true);
                }
                window.maximised &= !needs_the_tiled_space;
            }
            needs_the_tiled_space |= matches!(self.shape(id), Shape::Tiled | Shape::Maximised);
        }
    }

    /// Empty places next to each other are one, and one that's too small for any window goes to its neighbour. While you still hold
    /// something here, it isn't finished: a strip can grow, and a tile that you lifted goes back to what it left.
    fn tiles_are_clean(&mut self, desktop: DesktopNumber) {
        if !self.desktops.get(desktop).has_new_tiles() {
            return;
        }
        let (is_busy, sharing) = (self.is_busy_on(desktop), self.sharing(desktop, None));
        self.desktops.get_mut(desktop).clean(&sharing, is_busy);
    }

    /// Once you see it where it belongs, it doesn't matter any more where you let go of it.
    fn a_window_you_let_go_of_settles(&mut self) {
        let windows = self.windows.iter().filter(|window| window.let_go_at.is_some());
        let is_there = |id: &u64| match self.shape(*id) {
            Shape::Normal => true,
            Shape::Tiled if self.tile_shown(*id).is_none() => false,
            shape => self.window(*id).and_then(Window::drawn_shape) == Some(shape),
        };
        let done: Vec<u64> = windows.map(Window::id).filter(is_there).collect();
        for id in done {
            self.window_mut(id).into_iter().for_each(|window| window.let_go_at = None);
        }
    }
}
