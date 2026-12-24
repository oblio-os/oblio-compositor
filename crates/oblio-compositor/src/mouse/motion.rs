use smithay::{
    backend::input::{AbsolutePositionEvent, Axis, InputBackend, PointerAxisEvent, PointerMotionEvent},
    input::pointer::{AxisFrame, CursorImageStatus, MotionEvent},
    utils::{Logical, Point, SERIAL_COUNTER},
};

use super::{Held, Over};
use crate::app::{Oblio, Under};

impl Oblio {
    /// A mouse only knows how far it went. It stops at the edge of the screen.
    pub fn moved_by<I: InputBackend>(&mut self, event: I::PointerMotionEvent) {
        let (screen, to) = (self.world.screen(), self.mouse.at + event.delta());
        let within = |at: f64, length: i32| at.clamp(0.0, f64::from((length - 1).max(0)));
        self.moved((within(to.x, screen.width), within(to.y, screen.height)).into());
    }

    /// A window knows where the mouse is, and so does a drawing tablet.
    pub fn moved_to<I: InputBackend>(&mut self, event: I::PointerMotionAbsoluteEvent) {
        let screen = self.world.screen();
        self.moved(event.position_transformed((screen.width, screen.height).into()));
    }

    fn moved(&mut self, to: Point<f64, Logical>) {
        self.mouse.at = to;
        self.changed |= self.cursor_status() != CursorImageStatus::Hidden;
        self.tell_pointer();
    }

    /// Look again at what the mouse is on, and tell the app there. The mouse moved, or something under it did.
    pub fn tell_pointer(&mut self) {
        self.let_go_of_what_changed();
        let pointer = self.wayland.pointer.clone();
        let (free, on_a_button) = (self.mouse.down.is_empty(), matches!(self.mouse.held, Some(Held::Button(..))));
        let Under { over, part, .. } = self.under_mouse(free);
        // During a click, only what you clicked can be lit.
        let over = if free || on_a_button { over } else { Over::Else };
        self.changed |= over != self.mouse.over;
        self.mouse.over = over;

        let event = MotionEvent { location: self.mouse.at, serial: SERIAL_COUNTER.next_serial(), time: self.time };
        pointer.motion(self, part, &event);
        pointer.frame(self);
    }

    /// Something on the screen changed, so it has to be drawn, and something else can be under the pointer.
    pub fn look_again(&mut self) {
        self.changed = true;
        self.tell_pointer();
    }

    pub fn scrolled<I: InputBackend>(&mut self, event: I::PointerAxisEvent) {
        let mut scroll = AxisFrame::new(self.time).source(event.source());
        for axis in [Axis::Horizontal, Axis::Vertical] {
            // A wheel counts in steps of 120; a touchpad gives the distance itself.
            let steps = event.amount_v120(axis);
            let distance = event.amount(axis).or(steps.map(|steps| steps / 8.0)).unwrap_or(0.0);
            if distance != 0.0 {
                scroll = scroll.value(axis, distance);
                if let Some(steps) = steps {
                    scroll = scroll.v120(axis, steps as i32);
                }
            }
        }
        let pointer = self.wayland.pointer.clone();
        pointer.axis(self, scroll);
        pointer.frame(self);
    }
}
