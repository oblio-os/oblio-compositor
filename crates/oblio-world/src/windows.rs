use serde::{Deserialize, Serialize};

use crate::{Deal, DesktopNumber, Drawn, Edges, Place, Shape, returning::Returning};

/// What the world knows about a window. Whether it's tiled isn't here: the tiles know that.
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Window {
    id: u64,
    /// The number that the system gave its app. It keeps that when we restart.
    pub process: i32,
    /// The name of its app. Empty until the app has said it.
    pub app: String,
    /// What it's called now. After a restart, this says which one it is.
    pub title: String,
    /// The window it belongs to, if it's a dialog. Only `Windows::set_owner` writes this.
    owner: Option<u64>,
    /// Some apps draw a title bar themselves.
    pub draws_its_own_bar: bool,
    /// The smallest size its app can still use.
    pub needs: (i32, i32),
    /// Nothing until its app has drawn something.
    pub drawn: Option<Drawn>,
    /// Its app has a new picture for this, and it waits until others are ready too.
    pub ready: Option<Deal>,
    /// Others waited for its app in vain. They don't wait again until it draws.
    pub late: bool,
    /// It was there before a restart, and its app hasn't drawn it again yet.
    pub returning: Option<Returning>,
    /// The one it's on.
    pub desktop: DesktopNumber,
    /// Its place and size when it floats. It's kept while the window is tiled, maximised or fullscreen, and while you drag it.
    pub floats_at: Place,
    /// It got another shape when you let go of it here. You keep seeing it here until its app has drawn that.
    pub let_go_at: Option<Place>,
    /// The edges you pulled last. The opposite ones stay still.
    pub pulled: Edges,
    /// When it's tiled: its tile was empty before it came, so it takes that room from the start. Nobody else should grow into it first.
    pub was_empty: bool,
    pub maximised: bool,
    /// Goes before maximised. After it, the window is what it was.
    pub fullscreen: bool,
}

impl Window {
    pub fn new(id: u64) -> Self {
        Self {
            id,
            process: 0,
            app: String::new(),
            title: String::new(),
            owner: None,
            // Until the app lets us draw the bar, we take it that it draws its own.
            draws_its_own_bar: true,
            needs: (0, 0),
            drawn: None,
            ready: None,
            late: false,
            returning: None,
            desktop: DesktopNumber(1),
            floats_at: Place::default(),
            let_go_at: None,
            pulled: Edges::default(),
            was_empty: false,
            maximised: false,
            fullscreen: false,
        }
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn owner(&self) -> Option<u64> {
        self.owner
    }

    /// The shape you see now.
    pub fn drawn_shape(&self) -> Option<Shape> {
        self.drawn.map(|drawn| drawn.deal.frame.shape)
    }
}

/// All windows, also the ones that didn't open yet.
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Windows {
    all: Vec<Window>,
    /// No number is ever used twice.
    next_id: u64,
}

impl Windows {
    pub fn new() -> Self {
        Self { all: Vec::new(), next_id: 1 }
    }

    /// The number that the next one gets.
    pub fn next_id(&self) -> u64 {
        self.next_id
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut Window> {
        self.all.iter_mut()
    }

    /// The ones from before a restart. Whatever was written down, no two of them belong to each other after this.
    pub fn from_before(all: Vec<(Window, Option<u64>)>, next_id: u64) -> Self {
        let owners: Vec<_> = all.iter().map(|(window, owner)| (window.id, *owner)).collect();
        let mut windows = Self { all: all.into_iter().map(|(window, _)| window).collect(), next_id };
        owners.into_iter().for_each(|(id, owner)| windows.set_owner(id, owner));
        windows
    }

    pub fn create(&mut self, process: i32, desktop: DesktopNumber) {
        self.all.push(Window { process, desktop, ..Window::new(self.next_id) });
        self.next_id += 1;
    }

    pub fn get(&self, id: u64) -> Option<&Window> {
        self.all.iter().find(|window| window.id == id)
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut Window> {
        self.all.iter_mut().find(|window| window.id == id)
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &Window> {
        self.all.iter()
    }

    /// It's gone. Its dialogs belong to this one from now on.
    pub fn remove(&mut self, id: u64, heir: Option<u64>) -> Option<Window> {
        let dialogs: Vec<u64> = self.all.iter().filter(|window| window.owner == Some(id)).map(Window::id).collect();
        dialogs.into_iter().for_each(|dialog| self.set_owner(dialog, heir));
        let at = self.all.iter().position(|window| window.id == id)?;
        Some(self.all.remove(at))
    }

    /// Two windows can't belong to each other, also not with others in between. Then it belongs to nobody.
    pub fn set_owner(&mut self, id: u64, owner: Option<u64>) {
        let owner = owner.filter(|owner| self.get(*owner).is_some() && !self.owners(*owner).contains(&id));
        self.get_mut(id).into_iter().for_each(|window| window.owner = owner);
    }

    /// This window, the one it belongs to, the one that belongs to, and so on.
    pub fn owners(&self, id: u64) -> Vec<u64> {
        std::iter::successors(Some(id), |id| self.get(*id)?.owner).collect()
    }
}
