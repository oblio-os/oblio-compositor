use crate::{Place, Shape};

/// What we put around an app: a border on every side, and a title bar above it, in pixels. All sums with them are here.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Frame {
    pub shape: Shape,
    pub border: i32,
    pub bar: i32,
}

impl Frame {
    /// The part of a window inside its border: the title bar and the app. Nothing is left of it when the window is too small.
    pub fn inside(self, window: Place) -> Place {
        let Place { x, y, width, height } = window;
        let border = self.border;
        Place { x: x + border, y: y + border, width: (width - 2 * border).max(0), height: (height - 2 * border).max(0) }
    }

    /// The part of a window where its title bar is, if it has one.
    pub fn title_bar(self, window: Place) -> Option<Place> {
        let inside = self.inside(window);
        (self.bar > 0 && inside.width > 0).then_some(Place { height: self.bar, ..inside })
    }

    /// The room for the app in a window. Never less than the app needs, and always something: in a window that's too small, the
    /// app sticks out, and that part is cut off.
    pub fn room(self, window: Place, needs: (i32, i32)) -> Place {
        let inside = self.inside(window);
        let (width, height) = (inside.width.max(needs.0).max(1), (inside.height - self.bar).max(needs.1).max(1));
        Place { x: inside.x, y: inside.y + self.bar, width, height }
    }

    /// The other way around: how big a window is when its app has this size.
    pub fn around(self, (width, height): (i32, i32)) -> (i32, i32) {
        (width + 2 * self.border, height + 2 * self.border + self.bar)
    }
}
