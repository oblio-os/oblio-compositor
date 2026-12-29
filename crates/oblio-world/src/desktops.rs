use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    state::State,
    tiles::{Sharing, Tiles},
};

/// Which desktop: 1, 2, 3... Windows have numbers too, and like this you can't mix them up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct DesktopNumber(pub u64);

/// What a desktop remembers. Its windows know themselves where they float.
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Desktop {
    /// New windows come in tiled, and not floating.
    pub tiles_new_windows: bool,
    tiles: Tiles,
    /// Something changed them since they were cleaned.
    new_tiles: bool,
}

/// One where nothing ever happened.
static EMPTY: Desktop = Desktop { tiles_new_windows: false, tiles: Tiles::NONE, new_tiles: false };

impl Desktop {
    /// From before a restart. They were clean then, and we don't know the screen yet.
    pub fn from_before(tiles_new_windows: bool, tiles: Tiles) -> Self {
        Self { tiles_new_windows, tiles, new_tiles: false }
    }

    pub fn tiles(&self) -> &Tiles {
        &self.tiles
    }

    /// To change them. After that they get cleaned.
    pub fn tiles_mut(&mut self) -> &mut Tiles {
        self.new_tiles = true;
        &mut self.tiles
    }

    pub fn has_new_tiles(&self) -> bool {
        self.new_tiles
    }

    /// While you're still busy with them, they get cleaned again after it.
    pub fn clean(&mut self, sharing: &Sharing, is_busy: bool) {
        self.tiles.clean(sharing.space(), is_busy);
        self.new_tiles = is_busy;
    }
}

/// All desktops. There's always one with every number, also when nothing ever happened on it.
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Desktops {
    on_screen: DesktopNumber,
    /// The ones that something happened on.
    used: BTreeMap<DesktopNumber, Desktop>,
}

impl Desktops {
    pub fn from_before(on_screen: DesktopNumber, used: BTreeMap<DesktopNumber, Desktop>) -> Self {
        Self { on_screen, used }
    }

    pub fn into_parts(self) -> (DesktopNumber, BTreeMap<DesktopNumber, Desktop>) {
        (self.on_screen, self.used)
    }

    pub fn on_screen(&self) -> DesktopNumber {
        self.on_screen
    }

    pub fn show(&mut self, desktop: DesktopNumber) {
        self.on_screen = desktop;
    }

    pub fn get(&self, desktop: DesktopNumber) -> &Desktop {
        self.used.get(&desktop).unwrap_or(&EMPTY)
    }

    pub fn get_mut(&mut self, desktop: DesktopNumber) -> &mut Desktop {
        self.used.entry(desktop).or_insert_with(|| EMPTY.clone())
    }
}

// Going to a desktop, sending a window to one, and how many there are.
impl State {
    /// The desktop on screen now.
    pub fn desktop(&self) -> DesktopNumber {
        self.desktops.on_screen()
    }

    /// Are new windows tiles on this desktop? Otherwise they float, and so does a tile that you pull loose.
    pub fn tiles_new_windows(&self, desktop: DesktopNumber) -> bool {
        self.desktops.get(desktop).tiles_new_windows
    }

    /// All of them, from the first to the last.
    pub(crate) fn all_desktops(&self) -> impl Iterator<Item = DesktopNumber> + use<> {
        (1..=self.last_desktop().0).map(DesktopNumber)
    }

    /// The one with the highest number, so this is also how many there are.
    pub fn last_desktop(&self) -> DesktopNumber {
        DesktopNumber(self.choices.desktops.max(1).unsigned_abs().into())
    }

    pub(crate) fn has_desktop(&self, desktop: DesktopNumber) -> bool {
        (DesktopNumber(1)..=self.last_desktop()).contains(&desktop)
    }

    /// Show another desktop, if there is one with this number. Its windows stay as they were.
    pub(crate) fn go_to(&mut self, desktop: DesktopNumber) {
        if self.has_desktop(desktop) {
            self.desktops.show(desktop);
        }
    }

    /// After the last one there's nothing, so there it stays.
    pub(crate) fn go_to_next(&mut self) {
        self.go_to(DesktopNumber(self.desktop().0 + 1));
    }

    pub(crate) fn go_to_previous(&mut self) {
        self.go_to(DesktopNumber(self.desktop().0.saturating_sub(1)));
    }

    /// The first desktop without any window, also no minimised one. If you're on one, or there is none, you stay.
    pub(crate) fn go_to_empty(&mut self) {
        let is_empty =
            |desktop: &DesktopNumber| !self.used.last_first().any(|id| self.desktop_of(id) == Some(*desktop));
        if !is_empty(&self.desktop())
            && let Some(empty) = self.all_desktops().find(is_empty)
        {
            self.go_to(empty);
        }
    }

    /// Everything on this desktop goes away, so that you see the desktop itself. When there's nothing to see any more, what went
    /// away like that comes back as it was. What you minimised yourself stays minimised.
    pub(crate) fn show_desktop(&mut self) {
        let (desktop, showing) = (self.desktop(), self.on_screen());
        if showing.is_empty() {
            let windows = &self.windows;
            self.minimised.bring_back_all(|id| windows.get(id).is_some_and(|window| window.desktop == desktop));
        }
        // The one you used last goes last, so it's also the first that you can bring back alone.
        for id in showing.into_iter().rev() {
            self.minimised.put_away(self.main_window(id), true);
        }
        self.path = None;
    }

    /// The window goes to another desktop with everything that belongs to it, and you stay here. There it's in front, in the shape
    /// that it had.
    pub(crate) fn send_to(&mut self, id: u64, desktop: DesktopNumber) {
        if !self.has_desktop(desktop) || self.desktop_of(id).is_none_or(|now| now == desktop) {
            return;
        }
        let main = self.main_window(id);
        let mut family: Vec<u64> = self.used.last_first().filter(|other| self.main_window(*other) == main).collect();
        family.reverse();
        for id in family {
            self.put_on(id, desktop);
            self.used.now(id);
        }
        self.path = None;
    }

    /// Only this window. A tile leaves the others here, and gets a new place there.
    pub(crate) fn put_on(&mut self, id: u64, desktop: DesktopNumber) {
        let tiled = self.is_tiled(id);
        self.untile(id);
        self.window_mut(id).into_iter().for_each(|window| window.desktop = desktop);
        if tiled {
            self.tile_after_last_used(id);
        }
    }
}
