use smithay::utils::{Logical, Point};

use crate::app::Oblio;

/// A window that follows the pointer until you let go.
pub struct Drag {
    window: u64,
    /// Where on the window you hold it.
    hold: Point<f64, Logical>,
}

impl Oblio {
    pub fn start_drag(&mut self, window: u64) {
        if let Some(place) = self.world.place(window) {
            let corner = Point::from((place.x, place.y)).to_f64();
            self.drag = Some(Drag { window, hold: self.mouse - corner });
        }
    }

    /// The pointer moved, so the window you hold does too.
    pub(super) fn drag_along(&mut self) {
        if let Some(drag) = &self.drag {
            let corner = (self.mouse - drag.hold).to_i32_round::<i32>();
            self.world.move_window(drag.window, corner.x, corner.y);
            self.changed = true;
        }
    }
}
