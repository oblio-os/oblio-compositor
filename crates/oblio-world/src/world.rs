use std::{collections::BTreeMap, mem};

use crate::{Desktop, Edges, Frame, Gaps, Panel, Place, Shape, TitleBars, Window, panel};

pub struct World {
    pub windows: Vec<Window>,
    pub next_id: u64,
    /// Window numbers in the order they were used. The last one is in use now.
    pub recent: Vec<u64>,
    /// The minimised windows, the last one at the end.
    pub minimised: Vec<u64>,
    /// The desktop on screen now.
    pub desktop: u64,
    /// What each desktop remembers. One that isn't here yet is empty.
    pub desktops: BTreeMap<u64, Desktop>,
    /// The width and height of the screen.
    pub screen: (i32, i32),
    /// The part of it that panels leave for windows.
    pub room: Place,
    pub gaps: Gaps,
    pub title_bars: TitleBars,
}

impl World {
    pub fn new() -> Self {
        Self {
            windows: Vec::new(),
            next_id: 1,
            recent: Vec::new(),
            minimised: Vec::new(),
            desktop: 1,
            desktops: BTreeMap::new(),
            screen: (1280, 800),
            room: Place { x: 0, y: 0, width: 1280, height: 800 },
            gaps: Gaps::default(),
            title_bars: TitleBars::default(),
        }
    }

    /// The screen has this size, and these panels are on it. Returns where each of them goes.
    pub fn arrange(&mut self, screen: (i32, i32), panels: &[Panel]) -> Vec<Place> {
        self.screen = screen;
        let (places, room) = panel::arrange(self.whole_screen(), panels);
        self.room = room;
        places
    }

    /// Open window on the desktop on screen -> return window id. It gets a place to float and a tile, so it's ready for both.
    pub fn open(&mut self, app: String) -> u64 {
        let id = self.next_id;
        self.next_id += 1;

        let place = self.new_place();
        let next_to = self.keyboard();
        let split = next_to.and_then(|id| self.tile(id)).unwrap_or(self.room);
        self.desktops.entry(self.desktop).or_default().tiles.add(id, next_to, split.width >= split.height);
        // Until the app lets us draw the bar, we take it that it draws its own.
        let draws_its_own_bar = true;
        self.windows.push(Window {
            id,
            app,
            draws_its_own_bar,
            drawn: false,
            desktop: self.desktop,
            place,
            pulled: Edges::default(),
            maximised: false,
            fullscreen: false,
        });
        self.recent.push(id);

        id
    }

    /// In the middle, 60% x 65% of the room. Each next one a little lower and to the right, starting over after six.
    fn new_place(&self) -> Place {
        let room = self.room;
        let (width, height) = (room.width * 60 / 100, room.height * 65 / 100);
        let step = 30 * (self.on_screen().len() % 6) as i32;
        let (x, y) = (room.x + (room.width - width) / 2 + step, room.y + (room.height - height) / 2 + step);
        Place { x, y, width, height }
    }

    /// Put a window's top left corner here. A number that isn't open does nothing.
    pub fn move_window(&mut self, id: u64, x: i32, y: i32) {
        let room = self.room;
        if let Some(window) = self.window_mut(id) {
            window.place = Place { x, y, ..window.place }.reachable(room);
        }
    }

    /// Pull a window's edges by this much, counted from where it was when you started.
    pub fn resize_window(&mut self, id: u64, from: Place, edges: Edges, by: (i32, i32), smallest: (i32, i32)) {
        let room = self.room;
        if let Some(window) = self.window_mut(id) {
            window.place = from.pulled(edges, by, smallest, room);
            window.pulled = edges;
        }
    }

    /// Where a window should be. On a smaller screen that can differ from its real place, which is kept.
    pub fn place(&self, id: u64) -> Option<Place> {
        let window = self.window(id)?;
        Some(self.given(id, self.shape(id)).unwrap_or_else(|| window.place.reachable(self.room)))
    }

    /// Where a window is, now that its app drew it in this size, for this frame. A floating window follows its app: apps
    /// are late, or round their size. Any other window is where it should be, whatever its app drew.
    pub fn shown(&self, id: u64, frame: Frame, app: (i32, i32)) -> Option<Place> {
        let window = self.window(id)?;
        let own = || window.place.reachable(self.room).with_size(frame.around(app), window.pulled);
        Some(self.given(id, frame.shape).unwrap_or_else(own))
    }

    /// The place that goes with this shape. A floating window has its own.
    fn given(&self, id: u64, shape: Shape) -> Option<Place> {
        match shape {
            Shape::Normal => None,
            Shape::Tiled => self.tile(id),
            Shape::Maximised => Some(self.room),
            Shape::Fullscreen => Some(self.whole_screen()),
        }
    }

    /// Where a window is when it's tiled. One that's minimised or not drawn yet takes no room from the others, but its own tile
    /// is as if it did: that's the size it needs to have when it appears.
    fn tile(&self, id: u64) -> Option<Place> {
        let takes_room = |other: u64| {
            let drawn = self.window(other).is_some_and(|window| window.drawn);
            other == id || (drawn && !self.minimised.contains(&other))
        };
        let tiles = &self.desktops.get(&self.desktop_of(id)?)?.tiles;
        tiles.place(id, self.room.inside(self.gaps.outer), self.gaps.inner, &takes_room)
    }

    /// Tile the windows on this desktop, or let them float again. Each way, they're where you left them.
    pub fn switch_tiled(&mut self) {
        let desktop = self.desktops.entry(self.desktop).or_default();
        desktop.tiled = !desktop.tiled;
    }

    fn whole_screen(&self) -> Place {
        Place { x: 0, y: 0, width: self.screen.0, height: self.screen.1 }
    }

    pub fn shape(&self, id: u64) -> Shape {
        match self.window(id) {
            Some(window) if window.fullscreen => Shape::Fullscreen,
            Some(window) if window.maximised => Shape::Maximised,
            Some(window) if self.is_tiled(window.desktop) => Shape::Tiled,
            _ => Shape::Normal,
        }
    }

    fn is_tiled(&self, desktop: u64) -> bool {
        self.desktops.get(&desktop).is_some_and(|desktop| desktop.tiled)
    }

    pub fn maximise(&mut self, id: u64, on: bool) {
        if let Some(window) = self.window_mut(id) {
            window.maximised = on;
        }
    }

    /// Pull a maximised window loose with the mouse: it gets its own size back, right under the mouse. Returns where on the window
    /// you hold it now. That's the same part of it as before, so a title bar stays in your hand. On a tiled desktop it
    /// goes back to its tile, and out of your hand.
    pub fn pull_loose(&mut self, id: u64, mouse: (f64, f64)) -> Option<(f64, f64)> {
        if self.shape(id) != Shape::Maximised {
            return None;
        }
        self.maximise(id, false);
        if self.shape(id) == Shape::Tiled {
            return None;
        }
        let (room, window) = (self.room, self.window(id)?);
        let spot = |mouse: f64, start: i32, length: i32, size: i32| {
            (mouse - f64::from(start)) * f64::from(size) / f64::from(length.max(1))
        };
        let x = spot(mouse.0, room.x, room.width, window.place.width);
        let y = spot(mouse.1, room.y, room.height, window.place.height);
        self.move_window(id, (mouse.0 - x).round() as i32, (mouse.1 - y).round() as i32);
        Some((x, y))
    }

    pub fn fullscreen(&mut self, id: u64, on: bool) {
        if let Some(window) = self.window_mut(id) {
            window.fullscreen = on;
        }
    }

    /// Put a window away. It keeps everything: its desktop, place and shape.
    pub fn minimise(&mut self, id: u64) {
        if self.desktop_of(id).is_some() && !self.minimised.contains(&id) {
            self.minimised.push(id);
        }
    }

    /// Bring back the window that was minimised last. If it's on another desktop, we go there.
    pub fn bring_back_last(&mut self) {
        if let Some(id) = self.minimised.last() {
            self.use_window(*id);
        }
    }

    /// An app told us its name. That can be after its window opened.
    pub fn set_app(&mut self, id: u64, app: String) {
        if let Some(window) = self.window_mut(id) {
            window.app = app;
        }
    }

    /// Returns whether that's news.
    pub fn set_drawn(&mut self, id: u64, drawn: bool) -> bool {
        self.window_mut(id).is_some_and(|window| mem::replace(&mut window.drawn, drawn) != drawn)
    }

    pub fn draws_its_own_bar(&mut self, id: u64, its_own: bool) {
        if let Some(window) = self.window_mut(id) {
            window.draws_its_own_bar = its_own;
        }
    }

    pub fn has_title_bar(&self, id: u64) -> bool {
        self.window(id).is_some_and(|window| self.title_bars.shown(&window.app, window.draws_its_own_bar))
    }

    /// Title bar on or off for all windows of this one's app, now and later. An app without a name can't be remembered.
    pub fn switch_title_bar(&mut self, id: u64) {
        let shown = !self.has_title_bar(id);
        let app = self.window(id).map(|window| window.app.clone());
        if let Some(app) = app.filter(|app| !app.is_empty()) {
            self.title_bars.apps.insert(app, shown);
        }
    }

    /// The windows on this desktop that aren't minimised, the one in front first.
    pub fn on_screen(&self) -> Vec<u64> {
        let here = |id: &u64| self.desktop_of(*id) == Some(self.desktop) && !self.minimised.contains(id);
        self.recent.iter().rev().copied().filter(here).collect()
    }

    /// A window is gone. A number that isn't open does nothing.
    pub fn close(&mut self, id: u64) {
        self.desktops.values_mut().for_each(|desktop| desktop.tiles.remove(id));
        self.windows.retain(|window| window.id != id);
        self.recent.retain(|used| *used != id);
        self.minimised.retain(|away| *away != id);
    }

    /// Use this window: it gets the keyboard and comes to the front. If it's minimised it comes back, and if it's on another
    /// desktop, we go there.
    /// A number that isn't open does nothing.
    pub fn use_window(&mut self, id: u64) {
        if let Some(desktop) = self.desktop_of(id) {
            self.desktop = desktop;
            self.recent.retain(|used| *used != id);
            self.recent.push(id);
            self.minimised.retain(|away| *away != id);
        }
    }

    /// Go back to the window used before this one, on this desktop. Without another window it does nothing.
    pub fn use_previous(&mut self) {
        if let Some(id) = self.on_screen().get(1) {
            self.use_window(*id);
        }
    }

    /// Show another desktop. Its windows stay as they were.
    pub fn go_to(&mut self, desktop: u64) {
        self.desktop = desktop;
    }

    /// The desktop a window is on, if it's open.
    pub fn desktop_of(&self, id: u64) -> Option<u64> {
        self.window(id).map(|window| window.desktop)
    }

    /// The window that has the keyboard: the last used one you can see on this desktop, if there is any.
    pub fn keyboard(&self) -> Option<u64> {
        self.on_screen().first().copied()
    }

    fn window(&self, id: u64) -> Option<&Window> {
        self.windows.iter().find(|window| window.id == id)
    }

    fn window_mut(&mut self, id: u64) -> Option<&mut Window> {
        self.windows.iter_mut().find(|window| window.id == id)
    }
}
