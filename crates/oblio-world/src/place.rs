/// How much of a window always stays on the screen, so you can grab it and pull it back.
const REACH_WIDTH: i32 = 100;
const REACH_HEIGHT: i32 = 40;

/// Where a window is and how big, in pixels. x and y are its top left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Place {
    /// The nearest place where enough of the window is on the screen. Its top edge never goes above the screen.
    pub fn reachable(self, screen: (i32, i32)) -> Self {
        let x = self.x.min(screen.0 - REACH_WIDTH).max(REACH_WIDTH - self.width);
        let y = self.y.min(screen.1 - REACH_HEIGHT).max(0);
        Self { x, y, ..self }
    }
}
