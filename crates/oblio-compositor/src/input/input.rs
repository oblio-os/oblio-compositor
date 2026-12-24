use smithay::backend::input::{Event, InputBackend, InputEvent};

use crate::app::Oblio;

impl Oblio {
    /// The person did something: pressed a key, moved the mouse, clicked, scrolled.
    pub fn input<I: InputBackend>(&mut self, event: InputEvent<I>) {
        self.time = match &event {
            InputEvent::Keyboard { event } => event.time_msec(),
            InputEvent::PointerMotion { event } => event.time_msec(),
            InputEvent::PointerMotionAbsolute { event } => event.time_msec(),
            InputEvent::PointerButton { event } => event.time_msec(),
            InputEvent::PointerAxis { event } => event.time_msec(),
            _ => self.time,
        };
        match event {
            InputEvent::Keyboard { event } => self.key::<I>(event),
            InputEvent::PointerMotion { event } => self.moved_by::<I>(event),
            InputEvent::PointerMotionAbsolute { event } => self.moved_to::<I>(event),
            InputEvent::PointerButton { event } => self.clicked::<I>(event),
            InputEvent::PointerAxis { event } => self.scrolled::<I>(event),
            _ => {}
        }
    }
}
