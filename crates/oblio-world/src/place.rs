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
        let both = (if side_by_side { self.width } else { self.height } - gap).max(0);
        let first = (f64::from(both) * share).round() as i32;
        self.cut(side_by_side, first, both - first, gap)
    }

    /// The same, when you know how long both are.
    pub fn cut(self, side_by_side: bool, first: i32, second: i32, gap: i32) -> (Self, Self) {
        if side_by_side {
            (Self { width: first, ..self }, Self { x: self.x + first + gap, width: second, ..self })
        } else {
            (Self { height: first, ..self }, Self { y: self.y + first + gap, height: second, ..self })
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

    /// This much further to that side.
    pub fn moved(self, side: Side, by: i32) -> Self {
        match side {
            Side::Left => Self { x: self.x - by, ..self },
            Side::Right => Self { x: self.x + by, ..self },
            Side::Top => Self { y: self.y - by, ..self },
            Side::Bottom => Self { y: self.y + by, ..self },
        }
    }

    /// Its size, as far as that fits in this room.
    pub fn shrunk_to(self, room: Self) -> Self {
        Self { width: self.width.min(room.width), height: self.height.min(room.height), ..self }
    }

    /// How much there is to the right of it in this room.
    pub fn left_until(self, room: Self) -> i32 {
        room.x + room.width - self.x - self.width
    }

    pub fn has_all_of(self, other: Self) -> bool {
        other.x >= self.x
            && other.y >= self.y
            && other.x + other.width <= self.x + self.width
            && other.y + other.height <= self.y + self.height
    }

    /// Is there at least this gap between them?
    pub fn is_apart(self, other: Self, gap: i32) -> bool {
        self.x + self.width + gap <= other.x
            || other.x + other.width + gap <= self.x
            || self.y + self.height + gap <= other.y
            || other.y + other.height + gap <= self.y
    }

    /// The point in it that's nearest to this one.
    pub fn nearest(self, (x, y): (i32, i32)) -> (i32, i32) {
        (x.min(self.x + self.width - 1).max(self.x), y.min(self.y + self.height - 1).max(self.y))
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

    /// Every edge that's this near to the edge of this room goes to it. Nothing fits in what was between them.
    pub fn filling(self, room: Self, near: i32) -> Self {
        let edges = |(at, length): (i32, i32), (start, all): (i32, i32)| {
            let (end, room_end) = (at + length, start + all);
            let first = if at - start <= near { start } else { at };
            (first, if room_end - end <= near { room_end } else { end } - first)
        };
        let (x, width) = edges((self.x, self.width), (room.x, room.width));
        let (y, height) = edges((self.y, self.height), (room.y, room.height));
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

    /// What you pull from anywhere on it. It's three by three parts, however big it is, and each has its own way:
    ///
    /// ```text
    /// \ | /
    /// - - -
    /// / | \
    /// ```
    ///
    /// A corner in the corners, and one edge between them. In the middle it's left or right, the one on your side.
    pub fn edges_from(self, x: i32, y: i32) -> Edges {
        let (left, right) = (x - self.x, self.x + self.width - 1 - x);
        let (top, bottom) = (y - self.y, self.y + self.height - 1 - y);
        let edges = Edges {
            left: left < self.width / 3,
            right: right < self.width / 3,
            top: top < self.height / 3,
            bottom: bottom < self.height / 3,
        };
        if edges == Edges::default() { Edges { left: left <= right, right: left > right, ..edges } } else { edges }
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
