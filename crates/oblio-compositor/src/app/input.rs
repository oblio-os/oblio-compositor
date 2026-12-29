use smithay::backend::input::{Event, InputBackend, InputEvent};

use super::Oblio;

impl Oblio {
    /// The person did something: pressed a key, moved the mouse, clicked, scrolled, swiped.
    pub fn input<I: InputBackend>(&mut self, event: InputEvent<I>) {
        self.time = match &event {
            InputEvent::Keyboard { event } => event.time_msec(),
            InputEvent::PointerMotion { event } => event.time_msec(),
            InputEvent::PointerMotionAbsolute { event } => event.time_msec(),
            InputEvent::PointerButton { event } => event.time_msec(),
            InputEvent::PointerAxis { event } => event.time_msec(),
            InputEvent::GestureSwipeBegin { event } => event.time_msec(),
            InputEvent::GestureSwipeUpdate { event } => event.time_msec(),
            InputEvent::GestureSwipeEnd { event } => event.time_msec(),
            InputEvent::GesturePinchBegin { event } => event.time_msec(),
            InputEvent::GesturePinchUpdate { event } => event.time_msec(),
            InputEvent::GesturePinchEnd { event } => event.time_msec(),
            InputEvent::GestureHoldBegin { event } => event.time_msec(),
            InputEvent::GestureHoldEnd { event } => event.time_msec(),
            _ => self.time,
        };
        match event {
            InputEvent::Keyboard { event } => self.key::<I>(event),
            InputEvent::PointerMotion { event } => self.moved_by::<I>(event),
            InputEvent::PointerMotionAbsolute { event } => self.moved_to::<I>(event),
            InputEvent::PointerButton { event } => self.button::<I>(event),
            InputEvent::PointerAxis { event } => self.scrolled::<I>(event),
            event => self.fingers(event),
        }
        // The next one can come at once, and it's for whoever has the keyboard or the mouse after this one.
        self.tell();
    }
}
