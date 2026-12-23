use smithay::backend::input::{InputBackend, InputEvent};

use crate::app::Oblio;

impl Oblio {
    /// The person did something: pressed a key, moved the mouse, clicked, scrolled.
    pub fn input<I: InputBackend>(&mut self, event: InputEvent<I>) {
        match event {
            InputEvent::Keyboard { event } => self.key::<I>(event),
            InputEvent::PointerMotionAbsolute { event } => self.moved::<I>(event),
            InputEvent::PointerButton { event } => self.clicked::<I>(event),
            InputEvent::PointerAxis { event } => self.scrolled::<I>(event),
            _ => {}
        }
    }
}
