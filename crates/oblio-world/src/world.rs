use std::{collections::BTreeMap, mem};

use serde::{Deserialize, Serialize};

use crate::{
    Drawn, Edges, Place, Shape, Sizes, TitleBars,
    desktop::{Desktop, DesktopNumber},
    neighbours::Path,
    tiles::Tiles,
    together::{Change, TilePlaces},
    window::Window,
};

/// Everything the desktop is made of. You ask it something, or tell it what happened. A window number that isn't open does
/// nothing.
///
/// It can be written down and read again, for after a restart. What's skipped, we hear again anyway.
#[derive(Serialize, Deserialize)]
pub struct World {
    #[serde(skip)]
    pub sizes: Sizes,
    #[serde(skip)]
    pub title_bars: TitleBars,
    windows: Vec<Window>,
    next_id: u64,
    /// Window numbers in the order they were used, the last one at the end.
    pub(crate) recent: Vec<u64>,
    /// The minimised windows, the last one at the end. Their dialogs are away too, but only the window they belong to is in here.
    minimised: Vec<u64>,
    /// The way you're going with the arrows.
    #[serde(skip)]
    pub(crate) path: Option<Path>,
    /// The desktop on screen now.
    pub(crate) desktop: DesktopNumber,
    /// What each desktop remembers. One that isn't here yet is empty.
    pub(crate) desktops: BTreeMap<DesktopNumber, Desktop>,
    /// The tiles as you see them now.
    #[serde(skip)]
    pub(crate) tiles_shown: TilePlaces,
    /// What they're changing into, while that's going on.
    #[serde(skip)]
    pub(crate) change: Option<Change>,
    /// The width and height of the screen.
    #[serde(skip)]
    pub(crate) screen: (i32, i32),
    /// The part of it that panels leave for windows.
    #[serde(skip)]
    pub(crate) window_space: Place,
}

// The windows and the desktops.
impl World {
    pub fn new() -> Self {
        let screen = (1280, 800);
        Self {
            sizes: Sizes::default(),
            title_bars: TitleBars::default(),
            windows: Vec::new(),
            next_id: 1,
            recent: Vec::new(),
            minimised: Vec::new(),
            path: None,
            desktop: DesktopNumber(1),
            desktops: BTreeMap::new(),
            tiles_shown: BTreeMap::new(),
            change: None,
            screen,
            window_space: Place { x: 0, y: 0, width: screen.0, height: screen.1 },
        }
    }

    /// An app is making a window. You get its number, but it isn't anywhere yet: first the app says what kind of window it is.
    pub fn create(&mut self, process: i32) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.windows.push(Window {
            id,
            process,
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
            desktop: self.desktop,
            floats_at: Place::default(),
            pulled: Edges::default(),
            tiled: false,
            maximised: false,
            fullscreen: false,
        });
        id
    }

    /// Now the window opens. A normal one comes on this desktop, where the mouse is, tiled or floating: whichever this desktop does
    /// with new windows. A dialog always floats, over the window it belongs to. One that can't change its size floats too.
    ///
    /// Returns its number from now on. After a restart, a window that was there before gets its old number back, and its place.
    pub fn open(&mut self, id: u64, mouse: (f64, f64), fixed_size: bool) -> u64 {
        let mouse = (mouse.0.round() as i32, mouse.1.round() as i32);
        let Some(owner) = self.window(id).filter(|_| !self.recent.contains(&id)).map(|window| window.owner) else {
            return id;
        };
        if let Some(old) = self.welcome_back(id) {
            return old;
        }
        let desktop = owner.and_then(|owner| self.desktop_of(owner)).unwrap_or(self.desktop);
        let place = self.new_place(mouse);
        let place = self.place_over_owner(id, place).unwrap_or(place);
        if let Some(window) = self.window_mut(id) {
            (window.desktop, window.floats_at) = (desktop, place);
        }
        let floats = owner.is_some() || fixed_size;
        if !floats && self.desktops.get(&desktop).is_some_and(|desktop| desktop.tiles_new_windows) {
            self.tile_new_window(id, mouse);
        }
        // When its owner is minimised or on another desktop, a dialog waits there with it.
        self.recent.push(id);
        self.make_way(desktop);
        id
    }

    /// A window is gone.
    pub fn close(&mut self, id: u64) {
        self.desktops.values_mut().for_each(|desktop| desktop.tiles.remove(id));
        // Its dialogs belong to the next one up.
        let owner = self.window(id).and_then(|window| window.owner);
        self.dialogs_of_mut(id).for_each(|dialog| dialog.owner = owner);
        self.take(id);
        self.recent.retain(|used| *used != id);
        self.minimised.retain(|away| *away != id);
    }

    /// Use this window: it comes in front of the others like it. If it's minimised it comes back, and if it's on another desktop,
    /// we go there.
    pub fn use_window(&mut self, id: u64) {
        if let Some(desktop) = self.desktop_of(id) {
            (self.desktop, self.path) = (desktop, None);
            self.recent.retain(|used| *used != id);
            self.recent.push(id);
            let main = self.main_window(id);
            self.minimised.retain(|away| *away != main);
            self.make_way(desktop);
        }
    }

    /// Go back to the window used before this one, on this desktop. Without another window it does nothing.
    pub fn use_previous(&mut self) {
        if let Some(id) = self.on_screen().get(1) {
            self.use_window(*id);
        }
    }

    /// Put a window away, and everything that belongs with it. It keeps everything: its desktop, place and shape.
    pub fn minimise(&mut self, id: u64) {
        if self.window(id).is_some() && !self.is_minimised(id) {
            self.minimised.push(self.main_window(id));
        }
    }

    /// Bring back the window that was minimised last. If it's on another desktop, we go there.
    pub fn bring_back_last(&mut self) {
        // Its dialog, if you used that last.
        let last_of = |main: &u64| {
            self.recent.iter().rev().find(|id| self.main_window(**id) == *main && !self.is_awaited(**id)).copied()
        };
        if let Some(id) = self.minimised.iter().rev().find_map(last_of) {
            self.use_window(id);
        }
    }

    pub(crate) fn is_minimised(&self, id: u64) -> bool {
        self.minimised.contains(&self.main_window(id))
    }

    /// The desktop on screen now.
    pub fn desktop(&self) -> DesktopNumber {
        self.desktop
    }

    /// How the desktop of this window is divided.
    pub(crate) fn tiles_of(&self, id: u64) -> Option<&Tiles> {
        Some(&self.desktops.get(&self.desktop_of(id)?)?.tiles)
    }

    pub(crate) fn tiles_of_mut(&mut self, id: u64) -> Option<&mut Tiles> {
        let desktop = self.desktop_of(id)?;
        Some(&mut self.desktops.get_mut(&desktop)?.tiles)
    }

    /// Show another desktop. Its windows stay as they were.
    pub fn go_to(&mut self, desktop: DesktopNumber) {
        self.desktop = desktop;
    }

    /// The desktop a window is on, if it's open.
    pub fn desktop_of(&self, id: u64) -> Option<DesktopNumber> {
        self.window(id).map(|window| window.desktop)
    }

    /// The windows on this desktop that aren't minimised, the one you used last first.
    pub fn on_screen(&self) -> Vec<u64> {
        self.on_desktop(self.desktop)
    }

    /// The same for any desktop.
    pub(crate) fn on_desktop(&self, desktop: DesktopNumber) -> Vec<u64> {
        let here = |id: &u64| self.desktop_of(*id) == Some(desktop) && !self.is_minimised(*id) && !self.is_awaited(*id);
        self.recent.iter().rev().copied().filter(here).collect()
    }

    /// The one you used last, if there is any. That's the one in use.
    pub fn last_used(&self) -> Option<u64> {
        self.on_screen().first().copied()
    }

    /// The ones you can see, the one in front first. What kind of place they have says who that is, and of the same kind the one you
    /// used last. What you see of a window decides, until its app has drawn the next shape. Only one that covers others steps back
    /// at once, or a slow app would hide what you use.
    pub fn visible(&self) -> Vec<u64> {
        let seen = |id: &u64| self.window(*id).and_then(Window::drawn_shape).unwrap_or(self.shape(*id));
        let depth = |id: &u64| {
            let (seen, next) = (seen(id), self.shape(*id));
            if seen.covers() { seen.depth().max(next.depth()) } else { seen.depth() }
        };
        let mut windows = self.on_screen();
        windows.sort_by_key(depth);
        windows = self.dialogs_first(&windows);
        if let Some(front) = windows.iter().position(|id| seen(id).covers() && self.shape(*id).covers()) {
            windows.truncate(front + 1);
        }
        windows
    }

    /// The ones whose app should draw. One that you can't see rests, but first it draws what it should: then it's right when you
    /// see it again.
    pub fn awake(&self) -> Vec<u64> {
        let visible = self.visible();
        let should_draw = |window: &&Window| {
            visible.contains(&window.id) || window.drawn.map(|drawn| drawn.deal) != self.deal(window.id)
        };
        self.windows().iter().filter(should_draw).map(|window| window.id).collect()
    }

    /// Do you see a fullscreen window now? Then panels are behind it too.
    pub fn shows_fullscreen(&self) -> bool {
        let fullscreen = |id| self.window(id).and_then(Window::drawn_shape) == Some(Shape::Fullscreen);
        self.visible().into_iter().any(fullscreen)
    }

    /// An app told us its name. That can be after its window opened.
    pub fn set_app(&mut self, id: u64, app: String) {
        if let Some(window) = self.window_mut(id) {
            window.app = app;
        }
    }

    pub fn set_title(&mut self, id: u64, title: String) {
        if let Some(window) = self.window_mut(id) {
            window.title = title;
        }
    }

    pub fn draws_its_own_bar(&mut self, id: u64, its_own: bool) {
        if let Some(window) = self.window_mut(id) {
            window.draws_its_own_bar = its_own;
        }
    }

    /// What an app said with its last picture: the smallest size it can still use, and what you see now, if it drew anything.
    /// Returns whether that's news.
    pub fn learn(&mut self, id: u64, needs: (i32, i32), drawn: Option<Drawn>) -> bool {
        let space = self.window_space;
        let Some(window) = self.window_mut(id) else { return false };
        // Its first picture can have another size than we thought. Then it's still around the same middle, and never bigger than
        // the space for windows, or you couldn't reach its buttons. One that comes back has its place already.
        if let (None, Some(Drawn { deal, size })) = (window.drawn, drawn)
            && window.returning.is_none()
            && deal.frame.shape == Shape::Normal
        {
            let (width, height) = deal.frame.around(size);
            let (width, height) = (width.min(space.width), height.min(space.height));
            let middle = window.floats_at.middle();
            window.floats_at = Place { width, height, ..window.floats_at }.around(middle).within(space);
        }
        if drawn.is_some() {
            window.returning = None;
        }
        let before = (mem::replace(&mut window.needs, needs), mem::replace(&mut window.drawn, drawn));
        before != (needs, drawn)
    }

    pub fn has_title_bar(&self, id: u64) -> bool {
        self.window(id).is_some_and(|window| self.title_bars.shown(&window.app, window.draws_its_own_bar))
    }

    /// Title bar on or off for all windows of this one's app, now and later. Returns the app and its new choice. An app without a
    /// name can't be remembered.
    pub fn switch_title_bar(&mut self, id: u64) -> Option<(String, bool)> {
        let shown = !self.has_title_bar(id);
        let app = self.window(id).map(|window| window.app.clone()).filter(|app| !app.is_empty())?;
        self.title_bars.apps.insert(app.clone(), shown);
        Some((app, shown))
    }

    /// Title bars on or off for every app without a choice of its own. Returns what it is now.
    pub fn switch_all_title_bars(&mut self) -> bool {
        self.title_bars.all = !self.title_bars.all;
        self.title_bars.all
    }

    pub(crate) fn windows(&self) -> &[Window] {
        &self.windows
    }

    pub(crate) fn window(&self, id: u64) -> Option<&Window> {
        self.windows.iter().find(|window| window.id == id)
    }

    pub(crate) fn take(&mut self, id: u64) -> Option<Window> {
        let at = self.windows.iter().position(|window| window.id == id)?;
        Some(self.windows.remove(at))
    }

    pub(crate) fn dialogs_of_mut(&mut self, id: u64) -> impl Iterator<Item = &mut Window> {
        self.windows.iter_mut().filter(move |window| window.owner == Some(id))
    }

    pub(crate) fn window_mut(&mut self, id: u64) -> Option<&mut Window> {
        self.windows.iter_mut().find(|window| window.id == id)
    }
}
