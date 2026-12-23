use crate::Place;

/// Where an app's picture goes in the room it has.
///
/// An app draws for the room it had at that moment. When the screen changes, the room is different at once, and the app needs
/// a moment to draw again. Until then its last picture is stretched along, so the room is always filled.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    /// The top left corner of the room, on the screen.
    pub corner: (i32, i32),
    /// Where the picture starts in the room, before stretching.
    pub start: (i32, i32),
    /// How much it's stretched, sideways and up and down. 1 is not at all.
    pub stretch: (f64, f64),
}

impl Fit {
    /// The picture starts here, just as the app drew it.
    pub fn exact(corner: (i32, i32)) -> Self {
        Self { corner, start: (0, 0), stretch: (1.0, 1.0) }
    }

    pub fn new(room: Place, drawn_for: (i32, i32), picture: (i32, i32)) -> Self {
        // Some games are smaller than their room: they go in the middle. What's too big is cut off on the right and below.
        let start = |room: i32, picture: i32| ((room - picture) / 2).max(0);
        let stretch = |now: i32, then: i32| f64::from(now.max(1)) / f64::from(then.max(1));
        Self {
            corner: (room.x, room.y),
            start: (start(drawn_for.0, picture.0), start(drawn_for.1, picture.1)),
            stretch: (stretch(room.width, drawn_for.0), stretch(room.height, drawn_for.1)),
        }
    }

    /// Which point of the app's picture is at this point of the screen.
    pub fn in_picture(self, (x, y): (f64, f64)) -> (f64, f64) {
        let back =
            |at: f64, corner: i32, stretch: f64, start: i32| (at - f64::from(corner)) / stretch - f64::from(start);
        (back(x, self.corner.0, self.stretch.0, self.start.0), back(y, self.corner.1, self.stretch.1, self.start.1))
    }
}
