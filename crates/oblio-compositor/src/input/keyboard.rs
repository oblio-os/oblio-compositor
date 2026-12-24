use smithay::{
    backend::input::{InputBackend, KeyState, KeyboardKeyEvent},
    input::keyboard::{FilterResult, Keysym, ModifiersState},
    utils::SERIAL_COUNTER,
};

use super::shortcut::Shortcut;
use crate::app::Oblio;

/// The key that makes other keys and clicks ours. It's Alt, because the desktop we run in keeps Super for itself. This is the only
/// place that knows which one it is.
fn our_key(held: &ModifiersState) -> bool {
    held.alt
}

impl Oblio {
    /// With our key held, another key may be a shortcut. Every other key goes to the app.
    pub(super) fn key<I: InputBackend>(&mut self, event: I::KeyboardKeyEvent) {
        let (state, serial) = (event.state(), SERIAL_COUNTER.next_serial());
        let keyboard = self.wayland.keyboard.clone();

        let shortcut = keyboard.input(self, event.key_code(), state, serial, self.time, |_, held, key| {
            let pressed = state == KeyState::Pressed;
            if let Some(terminal) = Shortcut::for_terminal(key.modified_sym()).filter(|_| pressed) {
                return FilterResult::Intercept(terminal);
            }
            let ours = pressed && our_key(held);
            // First what's on the key itself: Caps Lock changes nothing then, and it works with other alphabets. On some keyboards
            // you need Shift for a number.
            let keys = [key.raw_latin_sym_or_raw_current_sym(), Some(key.modified_sym())].into_iter().flatten();
            let shortcut = |key: Keysym| Shortcut::from_key(key, held.shift);
            match keys.filter(|_| ours).find_map(shortcut) {
                Some(shortcut) => FilterResult::Intercept(shortcut),
                None => FilterResult::Forward,
            }
        });
        if let Some(shortcut) = shortcut {
            self.shortcut(shortcut);
        }
        self.end_path_without_our_key();
        self.start_or_stop_guide();
    }

    /// Another window than ours is in front now. We won't hear it when you let go of a key, like of Alt in Alt+Tab.
    pub fn let_go_of_keys(&mut self) {
        let keyboard = self.wayland.keyboard.clone();
        for key in keyboard.pressed_keys() {
            let serial = SERIAL_COUNTER.next_serial();
            keyboard.input::<(), _>(self, key, KeyState::Released, serial, self.time, |_, _, _| FilterResult::Forward);
        }
        self.end_path_without_our_key();
        self.start_or_stop_guide();
    }

    /// Are you holding our key now? Then a click is ours too.
    pub fn holds_our_key(&self) -> bool {
        our_key(&self.wayland.keyboard.modifier_state())
    }

    /// The way back with the arrows lasts as long as you hold it.
    fn end_path_without_our_key(&mut self) {
        if !self.holds_our_key() {
            self.world.end_path();
        }
    }
}
