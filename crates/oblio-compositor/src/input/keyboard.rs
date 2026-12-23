use smithay::{
    backend::input::{Event, InputBackend, KeyState, KeyboardKeyEvent},
    input::keyboard::FilterResult,
    utils::SERIAL_COUNTER,
};

use super::shortcut::Shortcut;
use crate::app::Oblio;

impl Oblio {
    /// With Alt held, a key may be a shortcut. Every other key goes to the app.
    pub(super) fn key<I: InputBackend>(&mut self, event: I::KeyboardKeyEvent) {
        let (state, serial) = (event.state(), SERIAL_COUNTER.next_serial());
        let keyboard = self.wayland.keyboard.clone();

        let shortcut = keyboard.input(self, event.key_code(), state, serial, event.time_msec(), |_, held, key| {
            // Alt, because the desktop we run in keeps Super for itself.
            let ours = state == KeyState::Pressed && held.alt;
            match key.modified_sym().key_char().filter(|_| ours).and_then(Shortcut::from_key) {
                Some(shortcut) => FilterResult::Intercept(shortcut),
                None => FilterResult::Forward,
            }
        });
        if let Some(shortcut) = shortcut {
            self.shortcut(shortcut);
        }
    }
}
