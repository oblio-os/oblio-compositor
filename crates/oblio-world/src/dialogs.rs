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
        // This is asked all the time, and mostly there are none.
        let owner = |id: u64| self.window(id)?.owner().filter(|_| self.shape(id) == Shape::Normal);
        let dialogs: Vec<Dialog> =
            windows.iter().filter_map(|id| Some(Dialog { id: *id, owner: owner(*id)? })).collect();
        if dialogs.is_empty() {
            return windows.to_vec();
        }
        let mut sorted = Vec::new();
        windows.iter().for_each(|id| add_with_dialogs(*id, &dialogs, &mut sorted));
        sorted
    }
}

/// A window that floats in front of the one it belongs to.
struct Dialog {
    id: u64,
    owner: u64,
}

fn add_with_dialogs(id: u64, dialogs: &[Dialog], sorted: &mut Vec<u64>) {
    if sorted.contains(&id) {
        return;
    }
    dialogs.iter().filter(|dialog| dialog.owner == id).for_each(|dialog| add_with_dialogs(dialog.id, dialogs, sorted));
    sorted.push(id);
}
