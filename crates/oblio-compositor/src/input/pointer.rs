use smithay::{
    backend::input::{
        AbsolutePositionEvent, Axis, ButtonState, Event, InputBackend, PointerAxisEvent, PointerButtonEvent,
    },
    input::pointer::{AxisFrame, ButtonEvent, MotionEvent},
    utils::SERIAL_COUNTER,
};

use crate::app::Oblio;

/// The left mouse button's number in Linux.
const LEFT_BUTTON: u32 = 0x110;

impl Oblio {
    pub(super) fn moved<I: InputBackend>(&mut self, event: I::PointerMotionAbsoluteEvent) {
        self.mouse = event.position_transformed(self.wayland.screen_size());
        if self.drag.is_some() {
            self.drag_along();
        } else {
            self.tell_pointer(event.time_msec());
        }
    }

    pub(super) fn clicked<I: InputBackend>(&mut self, event: I::PointerButtonEvent) {
        let (button, state, time) = (event.button_code(), event.state(), event.time_msec());
        let pointer = self.wayland.pointer.clone();

        if state == ButtonState::Pressed
            && let Some((id, ..)) = self.under_mouse()
        {
            self.world.use_window(id);
            self.world_changed();
            if button == LEFT_BUTTON && self.wayland.keyboard.modifier_state().alt {
                self.start_drag(id);
                return; // This click is ours. The app never hears of it.
            }
        }
        // An app only hears of letting go if it heard of the press.
        if state == ButtonState::Pressed || pointer.is_grabbed() {
            pointer.button(self, &ButtonEvent { button, state, serial: SERIAL_COUNTER.next_serial(), time });
            pointer.frame(self);
        }
        if state == ButtonState::Released && self.drag.take().is_some() {
            self.tell_pointer(time);
        }
    }

    pub(super) fn scrolled<I: InputBackend>(&mut self, event: I::PointerAxisEvent) {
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

    /// Tell the app under the pointer where the pointer is.
    pub fn tell_pointer(&mut self, time: u32) {
        let under = self.under_mouse().map(|(_, surface, start)| (surface, start));
        let pointer = self.wayland.pointer.clone();
        pointer.motion(self, under, &MotionEvent { location: self.mouse, serial: SERIAL_COUNTER.next_serial(), time });
        pointer.frame(self);
    }
}
