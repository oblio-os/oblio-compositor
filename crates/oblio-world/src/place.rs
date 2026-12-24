use serde::{Deserialize, Serialize};

use crate::{Edges, Side};

/// How much of a window always stays in the room for windows, so you can grab it and pull it back.
const REACH_WIDTH: i32 = 100;
const REACH_HEIGHT: i32 = 40;

/// This close to a corner, you get the corner.
const CORNER: i32 = 30;

/// Where a window is and how big, in pixels, with its border and title bar. x and y are its top left corner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Place {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Place {
    /// The nearest place where enough of the window is in this room. Its top edge never goes above it.
    pub fn reachable(self, room: Self) -> Self {
        let x = self.x.min(room.x + room.width - REACH_WIDTH).max(room.x + REACH_WIDTH - self.width);
        let y = self.y.min(room.y + room.height - REACH_HEIGHT).max(room.y);
        Self { x, y, ..self }
    }

    /// What's left without this much on every side.
    pub fn inside(self, edge: i32) -> Self {
        let left = |length: i32| (length - 2 * edge).max(0);
        Self { x: self.x + edge, y: self.y + edge, width: left(self.width), height: left(self.height) }
    }

    /// Two parts of it next to each other, or one above the other, with a gap between them. The first gets this share: 0.5 is
    /// half.
    pub fn split(self, side_by_side: bool, share: f64, gap: i32) -> (Self, Self) {
        let parts = |length: i32| {
            let both = (length - gap).max(0);
            let first = (f64::from(both) * share).round() as i32;
            (first, both - first)
        };
        if side_by_side {
            let (left, right) = parts(self.width);
            (Self { width: left, ..self }, Self { x: self.x + left + gap, width: right, ..self })
        } else {
            let (upper, lower) = parts(self.height);
            (Self { height: upper, ..self }, Self { y: self.y + upper + gap, height: lower, ..self })
        }
    }

    pub fn middle(self) -> (i32, i32) {
        (self.x + self.width / 2, self.y + self.height / 2)
    }

    /// How it looks when you turn everything until this side is on the right. Good for comparing places, not for drawing.
    pub fn turned(self, side: Side) -> Self {
        let Self { x, y, width, height } = self;
        match side {
            Side::Right => self,
            Side::Left => Self { x: -(x + width), ..self },
            Side::Bottom => Self { x: y, y: x, width: height, height: width },
            Side::Top => Self { x: -(y + height), y: x, width: height, height: width },
        }
    }

    /// The same size, with this point in the middle.
    pub fn around(self, (x, y): (i32, i32)) -> Self {
        Self { x: x - self.width / 2, y: y - self.height / 2, ..self }
    }

    /// Moved over until all of it is in this room. If it's bigger than that, its top left corner is.
    pub fn within(self, room: Self) -> Self {
        let x = self.x.min(room.x + room.width - self.width).max(room.x);
        let y = self.y.min(room.y + room.height - self.height).max(room.y);
        Self { x, y, ..self }
    }

    /// Every edge that's on the edge of this room goes to the edge of this bigger one. The others stay.
    pub fn stretched(self, room: Self, bigger: Self) -> Self {
        let edges = |(at, length): (i32, i32), (start, all): (i32, i32), (big_start, big_all): (i32, i32)| {
            let near = if at == start { big_start } else { at };
            let far = if at + length == start + all { big_start + big_all } else { at + length };
            (near, far - near)
        };
        let (x, width) = edges((self.x, self.width), (room.x, room.width), (bigger.x, bigger.width));
        let (y, height) = edges((self.y, self.height), (room.y, room.height), (bigger.y, bigger.height));
        Self { x, y, width, height }
    }

    /// How far this point is from it, as a number to compare with. 0 is inside it.
    pub fn distance(self, (x, y): (i32, i32)) -> i64 {
        let past = |at: i32, start: i32, length: i32| i64::from((start - at).max(at - start - length).max(0));
        past(x, self.x, self.width).pow(2) + past(y, self.y, self.height).pow(2)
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

    /// The same when only some edges can be pulled: of left and right the nearest one that can, and of top and bottom too.
    pub fn nearest_of(self, can: Edges, x: i32, y: i32) -> Edges {
        let (on_left, on_top) = (x - self.x < self.width / 2, y - self.y < self.height / 2);
        Edges {
            left: can.left && (on_left || !can.right),
            right: can.right && (!on_left || !can.left),
            top: can.top && (on_top || !can.bottom),
            bottom: can.bottom && (!on_top || !can.top),
        }
    }

    /// Pull some edges by this much. The opposite edges never move: a pulled edge stops when the window gets too small, or
    /// when the window would go out of reach.
    pub fn pulled(self, edges: Edges, by: (i32, i32), smallest: (i32, i32), room: Self) -> Self {
        let (mut left, mut top) = (self.x, self.y);
        let (mut right, mut bottom) = (self.x + self.width, self.y + self.height);

        if edges.left {
            left = (left + by.0).min(right - smallest.0).min(room.x + room.width - REACH_WIDTH);
        } else if edges.right {
            right = (right + by.0).max(left + smallest.0).max(room.x + REACH_WIDTH);
        }
        if edges.top {
            top = (top + by.1).min(bottom - smallest.1).min(room.y + room.height - REACH_HEIGHT).max(room.y);
        } else if edges.bottom {
            bottom = (bottom + by.1).max(top + smallest.1);
        }
        Self { x: left, y: top, width: right - left, height: bottom - top }
    }

    /// The same place for a window that has another size than we asked for. The edges you didn't pull stay still.
    pub fn with_size(self, (width, height): (i32, i32), pulled: Edges) -> Self {
        let x = if pulled.left { self.x + self.width - width } else { self.x };
        let y = if pulled.top { self.y + self.height - height } else { self.y };
        Self { x, y, width, height }
    }
}
