use crate::{Place, Shape, state::State};

// A dialog belongs to another window: its owner. It's in front of it, and goes away and comes back with it.
impl State {
    /// The app says which window this one belongs to, if any.
    pub(crate) fn set_owner(&mut self, id: u64, owner: Option<u64>) {
        self.windows.set_owner(id, owner);
    }

    /// The window that this one belongs to in the end. Without an owner, that's the window itself.
    pub(crate) fn main_window(&self, id: u64) -> u64 {
        self.windows.owners(id).last().copied().unwrap_or(id)
    }

    /// A new dialog comes in the middle of its owner. How big it is, its app decides.
    pub(crate) fn place_over_owner(&self, id: u64, size: Place) -> Option<Place> {
        let owner = self.window(id)?.owner()?;
        Some(size.around(self.shown(owner).or(self.place(owner))?.middle()))
    }

    /// The same windows, but with every dialog that floats in front of its owner.
    pub(crate) fn dialogs_first(&self, windows: &[u64]) -> Vec<u64> {
        let mut sorted = Vec::new();
        windows.iter().for_each(|id| self.add_with_dialogs(*id, windows, &mut sorted));
        sorted
    }

    fn add_with_dialogs(&self, id: u64, windows: &[u64], sorted: &mut Vec<u64>) {
        if sorted.contains(&id) {
            return;
        }
        let is_dialog = |other: &&u64| self.window(**other).is_some_and(|window| window.owner() == Some(id));
        for dialog in windows.iter().filter(is_dialog).filter(|dialog| self.shape(**dialog) == Shape::Normal) {
            self.add_with_dialogs(*dialog, windows, sorted);
        }
        sorted.push(id);
    }
}
