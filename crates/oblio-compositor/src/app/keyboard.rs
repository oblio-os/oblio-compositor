// Who hears of the keyboard, and the shortcuts that are ours.

use std::time::{Duration, Instant};

use oblio_world::Action;
use smithay::{
    backend::input::{InputBackend, KeyState, KeyboardKeyEvent},
    input::keyboard::{FilterResult, Keycode},
    utils::SERIAL_COUNTER,
};

use super::Oblio;
use crate::input::Shortcut;

impl Oblio {
    /// It can be a shortcut. Every other key goes to the app.
    pub(super) fn key<I: InputBackend>(&mut self, event: I::KeyboardKeyEvent) {
        let (key, pressed) = (event.key_code(), event.state() == KeyState::Pressed);
        let (shortcut, modifier) = self.pass_on(key, pressed);
        self.repeat.key(key, pressed, shortcut, modifier, Instant::now());
        if let Some(shortcut) = shortcut {
            self.shortcut(shortcut);
        }
        self.path_can_end();
    }

    /// Another window than ours is in front now. We won't hear it when you let go of a key, like of Super when that desktop uses it too.
    pub(super) fn let_go_of_keys(&mut self) {
        self.repeat.stop();
        for key in self.wayland.keyboard.pressed_keys() {
            self.pass_on(key, false);
        }
        self.path_can_end();
    }

    /// The app that you're typing in hears of this key, unless it's ours. Returns what it does then, and whether it's a key like Shift.
    fn pass_on(&mut self, key: Keycode, pressed: bool) -> (Option<Shortcut>, bool) {
        let (keyboard, serial) = (self.wayland.keyboard.clone(), SERIAL_COUNTER.next_serial());
        let state = if pressed { KeyState::Pressed } else { KeyState::Released };
        let mut modifier = false;
        let shortcut = keyboard.input(self, key, state, serial, self.time, |oblio, held, symbol| {
            modifier = symbol.modified_sym().is_modifier_key();
            let shortcut = oblio.shortcuts.on(&symbol, held).filter(|_| pressed);
            if oblio.our_keys.is_ours(key, pressed, shortcut.is_some()) {
                FilterResult::Intercept(shortcut)
            } else {
                FilterResult::Forward
            }
        });
        (shortcut.flatten(), modifier)
    }

    /// The way back with the arrows, and the guide for them, last as long as you hold the key for that.
    fn path_can_end(&mut self) {
        let held = self.wayland.keyboard.modifier_state();
        let (holds, look) = (self.shortcuts.goes_to_windows(&held), &self.settings.windows);
        let after = look.direction_guide.then(|| Duration::from_millis(look.direction_guide_delay as u64));
        self.direction_guide.update(after.filter(|_| holds), Instant::now());
        if !holds {
            self.act(Action::EndPath);
        }
    }

    /// Then a click anywhere on a window is ours.
    pub(super) fn takes_clicks(&self) -> bool {
        self.shortcuts.takes_clicks(&self.wayland.keyboard.modifier_state())
    }

    /// With a key, or with three fingers on the touchpad.
    pub(super) fn shortcut(&mut self, shortcut: Shortcut) {
        shortcut.asks_for(self.in_use()).into_iter().for_each(|request| self.act(request));
        self.layers.leave();
    }
}
