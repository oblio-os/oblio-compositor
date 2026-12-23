use crate::{Place, Window};

pub struct World {
    pub windows: Vec<Window>,
    pub next_id: u64,
    /// Window numbers in the order they were used. The last one is in use now.
    pub recent: Vec<u64>,
    /// The desktop on screen now.
    pub desktop: u64,
    /// The width and height of the screen.
    pub screen: (i32, i32),
}

impl World {
    pub fn new() -> Self {
        Self { windows: Vec::new(), next_id: 1, recent: Vec::new(), desktop: 1, screen: (1280, 800) }
    }

    /// Open window on the desktop on screen -> return window id
    pub fn open(&mut self, app: String) -> u64 {
        let id = self.next_id;
        self.next_id += 1;

        self.windows.push(Window { id, app, desktop: self.desktop, place: self.new_place() });
        self.recent.push(id);

        id
    }

    /// In the middle, 60% x 65% of the screen. Each next one a little lower and to the right, starting over after six.
    fn new_place(&self) -> Place {
        let (width, height) = (self.screen.0 * 60 / 100, self.screen.1 * 65 / 100);
        let step = 30 * (self.on_screen().len() % 6) as i32;
        Place { x: (self.screen.0 - width) / 2 + step, y: (self.screen.1 - height) / 2 + step, width, height }
    }

    /// Put a window's top left corner here. A number that isn't open does nothing.
    pub fn move_window(&mut self, id: u64, x: i32, y: i32) {
        if let Some(window) = self.windows.iter_mut().find(|window| window.id == id) {
            window.place.x = x;
            window.place.y = y;
            window.place = window.place.reachable(self.screen);
        }
    }

    /// Where to show a window. On a smaller screen that can differ from its real place, which is kept.
    pub fn place(&self, id: u64) -> Option<Place> {
        self.windows.iter().find(|window| window.id == id).map(|window| window.place.reachable(self.screen))
    }

    /// The windows on this desktop, the one in front first.
    pub fn on_screen(&self) -> Vec<u64> {
        self.recent.iter().rev().copied().filter(|id| self.desktop_of(*id) == Some(self.desktop)).collect()
    }

    /// A window is gone. A number that isn't open does nothing.
    pub fn close(&mut self, id: u64) {
        self.windows.retain(|window| window.id != id);
        self.recent.retain(|used| *used != id);
    }

    /// Use this window: it gets the keyboard and comes to the front. If it's on another desktop, we go there.
    /// A number that isn't open does nothing.
    pub fn use_window(&mut self, id: u64) {
        if let Some(desktop) = self.desktop_of(id) {
            self.desktop = desktop;
            self.recent.retain(|used| *used != id);
            self.recent.push(id);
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
        self.windows.iter().find(|window| window.id == id).map(|window| window.desktop)
    }

    /// The window that has the keyboard: the last used one on this desktop, if there is any.
    pub fn keyboard(&self) -> Option<u64> {
        self.on_screen().first().copied()
    }
}
