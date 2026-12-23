use smithay::{
    backend::input::{AbsolutePositionEvent, Axis, Event, InputBackend, PointerAxisEvent},
    input::pointer::{AxisFrame, CursorImageStatus, MotionEvent},
    utils::SERIAL_COUNTER,
};

use super::{Held, Over};
use crate::app::Oblio;

impl Oblio {
    pub fn moved<I: InputBackend>(&mut self, event: I::PointerMotionAbsoluteEvent) {
        self.mouse.at = event.position_transformed(self.world.screen.into());
        self.changed |= self.cursor_status() != CursorImageStatus::Hidden;
        self.tell_pointer(event.time_msec());
    }

    /// Look again at what the mouse is on, and tell the app there. The mouse moved, or something under it did.
    pub fn tell_pointer(&mut self, time: u32) {
        let pointer = self.wayland.pointer.clone();
        let over = match self.mouse.held {
            Some(Held::Button(..)) => self.bar_under_mouse(),
            // During a click, like when you select text, you're not looking for an edge.
            _ if !self.mouse.down.is_empty() => Over::Else,
            _ if self.over_windows_under_mouse().is_some() => Over::Else,
            _ => self.edge_under_mouse().map_or_else(|| self.bar_under_mouse(), |(id, edges)| Over::Edge(id, edges)),
        };
        self.changed |= over != self.mouse.over;
        self.mouse.over = over;

        // On something of ours, no app hears of it.
        let under = if over == Over::Else { self.under_mouse() } else { None };
        let under = under.map(|under| (under.part, under.start));
        let event = MotionEvent { location: self.mouse.at, serial: SERIAL_COUNTER.next_serial(), time };
        pointer.motion(self, under, &event);
        pointer.frame(self);
    }

    fn bar_under_mouse(&self) -> Over {
        self.title_bar_under_mouse().map_or(Over::Else, |(id, button)| Over::Bar(id, button))
    }

    pub fn scrolled<I: InputBackend>(&mut self, event: I::PointerAxisEvent) {
        let mut scroll = AxisFrame::new(event.time_msec()).source(event.source());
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
