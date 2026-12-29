// Who hears of your fingers on the touchpad. The mouse and scrolling aren't here: a touchpad does those like any mouse.

use smithay::{
    backend::input::{
        GestureBeginEvent, GestureEndEvent, GesturePinchUpdateEvent, GestureSwipeUpdateEvent, InputBackend, InputEvent,
    },
    input::pointer,
    utils::SERIAL_COUNTER,
};

use super::Oblio;

impl Oblio {
    /// A swipe with three fingers is ours. The rest is for the app under the mouse, like a pinch: only it knows how to make a page bigger. It
    /// also hears when your fingers only rest there, because that stops a page that's still moving.
    pub(super) fn fingers<I: InputBackend>(&mut self, event: InputEvent<I>) {
        let (time, serial) = (self.time, SERIAL_COUNTER.next_serial());
        let pointer = self.wayland.pointer.clone();
        match event {
            InputEvent::GestureSwipeBegin { event } => {
                let fingers = event.fingers();
                if !self.swipe.begins(fingers) {
                    pointer.gesture_swipe_begin(self, &pointer::GestureSwipeBeginEvent { serial, time, fingers });
                }
            }
            InputEvent::GestureSwipeUpdate { event } if self.swipe.is_ours() => {
                let shortcut = self.swipe.goes((event.delta_x(), event.delta_y()));
                shortcut.into_iter().for_each(|shortcut| self.shortcut(shortcut));
            }
            InputEvent::GestureSwipeUpdate { event } => {
                pointer.gesture_swipe_update(self, &pointer::GestureSwipeUpdateEvent { time, delta: event.delta() });
            }
            InputEvent::GestureSwipeEnd { event } => {
                if !self.swipe.ends() {
                    let cancelled = event.cancelled();
                    pointer.gesture_swipe_end(self, &pointer::GestureSwipeEndEvent { serial, time, cancelled });
                }
            }
            InputEvent::GesturePinchBegin { event } => {
                let fingers = event.fingers();
                pointer.gesture_pinch_begin(self, &pointer::GesturePinchBeginEvent { serial, time, fingers });
            }
            InputEvent::GesturePinchUpdate { event } => {
                let (delta, scale, rotation) = (event.delta(), event.scale(), event.rotation());
                let event = pointer::GesturePinchUpdateEvent { time, delta, scale, rotation };
                pointer.gesture_pinch_update(self, &event);
            }
            InputEvent::GesturePinchEnd { event } => {
                let cancelled = event.cancelled();
                pointer.gesture_pinch_end(self, &pointer::GesturePinchEndEvent { serial, time, cancelled });
            }
            InputEvent::GestureHoldBegin { event } => {
                let fingers = event.fingers();
                pointer.gesture_hold_begin(self, &pointer::GestureHoldBeginEvent { serial, time, fingers });
            }
            InputEvent::GestureHoldEnd { event } => {
                let cancelled = event.cancelled();
                pointer.gesture_hold_end(self, &pointer::GestureHoldEndEvent { serial, time, cancelled });
            }
            _ => {}
        }
    }
}
