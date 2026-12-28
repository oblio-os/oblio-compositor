use std::time::{Duration, Instant};

use smithay::input::keyboard::Keycode;

use super::shortcut::Shortcut;

/// How long you hold a key before it repeats, in milliseconds, and how many times a second it does then. Apps repeat their own keys, and
/// we tell them this too.
pub const DELAY: i32 = 400;
pub const RATE: i32 = 25;

/// A shortcut that goes on for as long as you hold its key.
#[derive(Default)]
pub struct Repeat(Option<Held>);

#[derive(Clone, Copy)]
struct Held {
    key: Keycode,
    shortcut: Shortcut,
    next: Instant,
}

impl Repeat {
    pub fn next(&self) -> Option<Instant> {
        self.0.map(|held| held.next)
    }

    /// A key went down or up, and this is what it does, if it's one of ours. Whatever it is, it ends what was going on: also when you
    /// let go of only Super. Except when it's an old key that comes up while you hold the new one.
    pub fn key(&mut self, key: Keycode, pressed: bool, shortcut: Option<Shortcut>, modifier: bool, now: Instant) {
        if !pressed && !modifier && self.0.is_some_and(|held| held.key != key) {
            return;
        }
        let next = now + Duration::from_millis(DELAY as u64);
        let goes_on = shortcut.filter(|_| pressed).and_then(Shortcut::while_held);
        self.0 = goes_on.map(|shortcut| Held { key, shortcut, next });
    }

    pub fn stop(&mut self) {
        self.0 = None;
    }

    /// What to do now, if it's time. After a wait that was too long, it's done only once.
    pub fn due(&mut self, now: Instant) -> Option<Shortcut> {
        let held = self.0.as_mut().filter(|held| held.next <= now)?;
        held.next = now + Duration::from_secs(1) / RATE as u32;
        Some(held.shortcut)
    }
}

#[cfg(test)]
mod tests {
    use oblio_world::Side;

    use super::*;

    const RIGHT: Shortcut = Shortcut::Resize { side: Side::Right, held: true };
    const DOWN: Shortcut = Shortcut::Resize { side: Side::Bottom, held: true };

    /// The same when you've only just pressed it.
    fn pressed(shortcut: Shortcut) -> Option<Shortcut> {
        let Shortcut::Resize { side, .. } = shortcut else { return None };
        Some(Shortcut::Resize { side, held: false })
    }

    #[test]
    fn it_goes_on_after_a_moment_until_you_let_go() {
        let (start, key) = (Instant::now(), Keycode::new(114));
        let at = |time| start + Duration::from_millis(time);
        for modifier in [false, true] {
            let mut repeat = Repeat::default();
            repeat.key(key, true, pressed(RIGHT), false, start);
            assert_eq!([399, 400, 439, 440].map(|time| repeat.due(at(time))), [None, Some(RIGHT), None, Some(RIGHT)]);
            // Of the arrow, or of Super before that.
            let up = if modifier { Keycode::new(133) } else { key };
            repeat.key(up, false, None, modifier, at(450));
            assert_eq!((repeat.next(), repeat.due(at(900))), (None, None));
        }
    }

    #[test]
    fn a_new_arrow_takes_over_and_other_shortcuts_happen_once() {
        let (now, [right, down]) = (Instant::now(), [114, 116].map(Keycode::new));
        let later = now + Duration::from_secs(1);
        let mut repeat = Repeat::default();
        repeat.key(right, true, pressed(RIGHT), false, now);
        repeat.key(down, true, pressed(DOWN), false, now);
        repeat.key(right, false, None, false, now);
        assert_eq!(repeat.due(later), Some(DOWN));
        repeat.key(right, true, Some(Shortcut::Close), false, now);
        assert_eq!(repeat.due(later), None);
    }
}
