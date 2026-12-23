use smithay::{
    backend::input::{InputBackend, KeyState, KeyboardKeyEvent},
    input::keyboard::{FilterResult, Keysym},
    utils::SERIAL_COUNTER,
};

use super::shortcut::Shortcut;
use crate::app::Oblio;

impl Oblio {
    /// With Alt held, a key may be a shortcut. Every other key goes to the app.
    pub(super) fn key<I: InputBackend>(&mut self, event: I::KeyboardKeyEvent) {
        let (state, serial) = (event.state(), SERIAL_COUNTER.next_serial());
        let keyboard = self.wayland.keyboard.clone();

        let shortcut = keyboard.input(self, event.key_code(), state, serial, self.time, |_, held, key| {
            // Alt, because the desktop we run in keeps Super for itself.
            let ours = state == KeyState::Pressed && held.alt;
            // First what's on the key itself: Caps Lock changes nothing then, and it works with other alphabets. On some keyboards
            // you need Shift for a number.
            let keys = [key.raw_latin_sym_or_raw_current_sym(), Some(key.modified_sym())].into_iter().flatten();
            let shortcut = |key: Keysym| Shortcut::from_key(key.key_char()?, held.shift);
            match keys.filter(|_| ours).find_map(shortcut) {
                Some(shortcut) => FilterResult::Intercept(shortcut),
                None => FilterResult::Forward,
            }
        });
        if let Some(shortcut) = shortcut {
            self.shortcut(shortcut);
        }
    }

    /// Another window than ours is in front now. We won't hear it when you let go of a key, like of Alt in Alt+Tab.
    pub fn let_go_of_keys(&mut self) {
        let keyboard = self.wayland.keyboard.clone();
        for key in keyboard.pressed_keys() {
            let serial = SERIAL_COUNTER.next_serial();
            keyboard.input::<(), _>(self, key, KeyState::Released, serial, self.time, |_, _, _| FilterResult::Forward);
        }
    }
}
