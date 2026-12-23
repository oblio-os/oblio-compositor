use crate::Edges;

/// How much of a window always stays on the screen, so you can grab it and pull it back.
const REACH_WIDTH: i32 = 100;
const REACH_HEIGHT: i32 = 40;

/// This close to a corner, you get the corner.
const CORNER: i32 = 30;

/// Where a window is and how big, in pixels, with its border and title bar. x and y are its top left corner.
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

    pub fn contains(self, x: i32, y: i32) -> bool {
        (self.x..self.x + self.width).contains(&x) && (self.y..self.y + self.height).contains(&y)
    }

    /// The edge or corner you'd grab at this point: at most this many pixels inside the window, or outside of it.
    pub fn edges_at(self, x: i32, y: i32, inside: i32, outside: i32) -> Option<Edges> {
        // How far the point is inside each edge. Outside of it, that's less than zero.
        let (left, right) = (x - self.x, self.x + self.width - 1 - x);
        let (top, bottom) = (y - self.y, self.y + self.height - 1 - y);
        let nearest = left.min(right).min(top).min(bottom);
        if nearest < -outside || nearest >= inside {
            return None;
        }
        // On the left or right edge, the last bit up and down is the corner. The same the other way around.
        let up_down = if left.min(right) < inside { CORNER } else { inside };
        let sideways = if top.min(bottom) < inside { CORNER } else { inside };
        Some(Edges {
            left: left < sideways,
            right: right < sideways && left >= sideways,
            top: top < up_down,
            bottom: bottom < up_down && top >= up_down,
        })
    }

    /// The edge or corner to pull from anywhere on the window. The nine parts of a grid: a corner in the corners, one edge
    /// between them, and in the middle the nearest edge.
    pub fn nearest_edges(self, x: i32, y: i32) -> Edges {
        let (left, right) = (x - self.x, self.x + self.width - 1 - x);
        let (top, bottom) = (y - self.y, self.y + self.height - 1 - y);
        let (sideways, up_down) = (self.width / 3, self.height / 3);
        let edges =
            Edges { left: left < sideways, right: right < sideways, top: top < up_down, bottom: bottom < up_down };
        if edges != Edges::default() {
            return edges;
        }
        let nearest = left.min(right).min(top).min(bottom);
        match nearest {
            _ if nearest == left => Edges { left: true, ..edges },
            _ if nearest == right => Edges { right: true, ..edges },
            _ if nearest == top => Edges { top: true, ..edges },
            _ => Edges { bottom: true, ..edges },
        }
    }

    /// The part inside the border and under the title bar, where the app is.
    pub fn inside(self, border: i32, title_bar: i32) -> Self {
        let (width, height) = (self.width - 2 * border, self.height - 2 * border - title_bar);
        Self { x: self.x + border, y: self.y + border + title_bar, width, height }
    }

    /// Pull some edges by this much. The opposite edges never move: a pulled edge stops when the window gets too small, or
    /// when the window would go out of reach.
    pub fn pulled(self, edges: Edges, by: (i32, i32), smallest: (i32, i32), screen: (i32, i32)) -> Self {
        let (mut left, mut top) = (self.x, self.y);
        let (mut right, mut bottom) = (self.x + self.width, self.y + self.height);

        if edges.left {
            left = (left + by.0).min(right - smallest.0).min(screen.0 - REACH_WIDTH);
        } else if edges.right {
            right = (right + by.0).max(left + smallest.0).max(REACH_WIDTH);
        }
        if edges.top {
            top = (top + by.1).min(bottom - smallest.1).min(screen.1 - REACH_HEIGHT).max(0);
        } else if edges.bottom {
            bottom = (bottom + by.1).max(top + smallest.1);
        }
        Self { x: left, y: top, width: right - left, height: bottom - top }
    }

    /// The same place for a window that has another size than we asked for. The edges you didn't pull stay still.
    pub fn with_size(self, width: i32, height: i32, pulled: Edges) -> Self {
        let x = if pulled.left { self.x + self.width - width } else { self.x };
        let y = if pulled.top { self.y + self.height - height } else { self.y };
        Self { x, y, width, height }
    }
}
