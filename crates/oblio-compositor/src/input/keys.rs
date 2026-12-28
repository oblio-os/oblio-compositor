use std::fmt;

use smithay::input::keyboard::{Keycode, Keysym, KeysymHandle, ModifiersState, xkb};

/// The keys that you hold while you press another one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pub logo: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
}

/// A key, the same one wherever it is on the keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Of the number keys in a row by where it is: on some keyboards you need Shift for the number itself. Or on the number pad.
    Number(u8),
    Other(Keysym),
}

/// A key with the ones that you hold, like "Super+Q".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Combination {
    pub held: Held,
    pub key: Key,
}

/// How people call them, where the official name is something else. The first one is what we call it.
const NAMES: [(&str, Keysym); 6] = [
    ("Enter", Keysym::Return),
    ("Esc", Keysym::Escape),
    ("PageUp", Keysym::Prior),
    ("PageDown", Keysym::Next),
    ("Print", Keysym::Print),
    ("PrintScreen", Keysym::Print),
];

impl Held {
    /// The one with this name.
    fn named(name: &str) -> Option<Self> {
        let none = Self::default();
        match name.to_ascii_lowercase().as_str() {
            "super" => Some(Self { logo: true, ..none }),
            "ctrl" => Some(Self { ctrl: true, ..none }),
            "alt" => Some(Self { alt: true, ..none }),
            "shift" => Some(Self { shift: true, ..none }),
            _ => None,
        }
    }

    fn and(self, other: Self) -> Self {
        Self {
            logo: self.logo || other.logo,
            ctrl: self.ctrl || other.ctrl,
            alt: self.alt || other.alt,
            shift: self.shift || other.shift,
        }
    }

    /// Are all of these held? There can be more.
    pub fn has(self, these: Self) -> bool {
        self.and(these) == self
    }

    /// The ones in "Super+Shift+Q", and what's left: "Q". That's nothing in "Super+Shift".
    pub fn read(text: &str) -> (Self, String) {
        let mut held = Self::default();
        let mut rest = Vec::new();
        for name in text.split('+').map(str::trim) {
            match Self::named(name) {
                Some(one) => held = held.and(one),
                None => rest.push(name),
            }
        }
        (held, rest.join("+"))
    }
}

impl From<&ModifiersState> for Held {
    fn from(held: &ModifiersState) -> Self {
        Self { logo: held.logo, ctrl: held.ctrl, alt: held.alt, shift: held.shift }
    }
}

impl Key {
    /// Every way to call the key that went down, the best one first.
    pub fn pressed(key: &KeysymHandle<'_>) -> impl Iterator<Item = Self> {
        // First what's on the key itself: Caps Lock changes nothing then, and it works with other alphabets.
        let symbols = [key.raw_latin_sym_or_raw_current_sym(), Some(key.modified_sym())];
        Self::in_the_row(key.raw_code()).into_iter().chain(symbols.into_iter().flatten().map(Self::from))
    }

    fn in_the_row(key: Keycode) -> Option<Self> {
        const ONE: u32 = 10;
        let past = key.raw().checked_sub(ONE).filter(|past| *past < 10)?;
        Some(Self::Number(((past + 1) % 10) as u8))
    }

    /// The one with this name, like "Q", "Enter", "F5" or "XF86AudioMute". Capitals make no difference.
    pub fn named(name: &str) -> Option<Self> {
        let known = NAMES.iter().find(|(known, _)| known.eq_ignore_ascii_case(name)).map(|(_, key)| *key);
        let mut letters = name.chars();
        let letter = match (letters.next(), letters.next()) {
            (Some(letter), None) => letter.to_lowercase().next().map(Keysym::from_char),
            _ => None,
        };
        let key = known.or(letter).unwrap_or_else(|| xkb::keysym_from_name(name, xkb::KEYSYM_CASE_INSENSITIVE));
        Some(key).filter(|key| *key != Keysym::NoSymbol && !key.is_modifier_key()).map(Self::from)
    }

    /// Nobody types with these, so they can be ours without holding anything.
    fn is_special(self) -> bool {
        let Self::Other(key) = self else { return false };
        // The volume, the brightness and so on are all in one row there.
        const MEDIA: std::ops::RangeInclusive<u32> = 0x1008_1000..=0x1008_FFFF;
        (Keysym::F1.raw()..=Keysym::F35.raw()).contains(&key.raw())
            || MEDIA.contains(&key.raw())
            || [Keysym::Print, Keysym::Pause, Keysym::Scroll_Lock].contains(&key)
    }
}

impl From<Keysym> for Key {
    fn from(key: Keysym) -> Self {
        let number = |first: Keysym| key.raw().checked_sub(first.raw()).filter(|past| *past < 10);
        match number(Keysym::_0).or(number(Keysym::KP_0)) {
            Some(number) => Self::Number(number as u8),
            None if key == Keysym::KP_Enter => Self::Other(Keysym::Return),
            None => Self::Other(key),
        }
    }
}

impl Combination {
    /// Why this one can't be a shortcut, if it can't.
    pub fn refused(self) -> Option<String> {
        let Held { logo, ctrl, alt, .. } = self.held;
        let function_key =
            matches!(self.key, Key::Other(key) if (Keysym::F1.raw()..=Keysym::F12.raw()).contains(&key.raw()));
        if !(logo || ctrl || alt || self.key.is_special()) {
            Some(format!("{self} is for typing. Hold Super, Ctrl or Alt with it"))
        } else if ctrl && alt && function_key {
            Some(format!("{self} always goes to a text terminal"))
        } else {
            None
        }
    }
}

impl fmt::Display for Held {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        let all = [(self.logo, "Super"), (self.ctrl, "Ctrl"), (self.alt, "Alt"), (self.shift, "Shift")];
        to.write_str(&all.iter().filter(|(held, _)| *held).map(|(_, name)| *name).collect::<Vec<_>>().join("+"))
    }
}

impl fmt::Display for Key {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        let key = match self {
            Self::Number(number) => return write!(to, "{number}"),
            Self::Other(key) => *key,
        };
        if let Some((name, _)) = NAMES.iter().find(|(_, known)| *known == key) {
            return to.write_str(name);
        }
        let name = xkb::keysym_get_name(key);
        let mut letters = name.chars();
        let first = letters.next().into_iter().flat_map(char::to_uppercase);
        to.write_str(&first.chain(letters).collect::<String>())
    }
}

impl fmt::Display for Combination {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.held != Held::default() {
            write!(to, "{}+", self.held)?;
        }
        write!(to, "{}", self.key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_has_the_name_that_people_give_it() {
        let all = [
            ("q", Keysym::q),
            ("Q", Keysym::q),
            ("enter", Keysym::Return),
            ("Return", Keysym::Return),
            ("KP_Enter", Keysym::Return),
            ("Space", Keysym::space),
            ("escape", Keysym::Escape),
            ("PageUp", Keysym::Prior),
            ("f5", Keysym::F5),
            ("Left", Keysym::Left),
            ("Comma", Keysym::comma),
            (",", Keysym::comma),
            ("É", Keysym::eacute),
            ("XF86AudioMute", Keysym::XF86_AudioMute),
        ];
        for (name, key) in all {
            assert_eq!(Key::named(name), Some(Key::Other(key)), "{name}");
        }
        assert_eq!(["1", "0", "KP_7"].map(Key::named), [1, 0, 7].map(|number| Some(Key::Number(number))));
        assert_eq!(["", "Qq", "Shift_L", "Arrows"].map(Key::named), [None; 4]);
    }

    #[test]
    fn what_you_hold_can_be_in_any_order() {
        let (held, key) = Held::read(" shift + SUPER+q ");
        assert_eq!((held, key.as_str()), (Held { logo: true, shift: true, ..Held::default() }, "q"));
        assert_eq!(Held::read("Super+Shift"), (held, String::new()));
        // Nothing gets lost that we don't know.
        assert_eq!(Held::read("Supr+Q").1, "Supr+Q");
        assert_eq!(Held::read("Super++").1, "+");
    }

    #[test]
    fn the_numbers_in_a_row_are_where_they_are() {
        // Escape is before them, and the minus after.
        let keys = [9, 10, 11, 19, 20].map(|key| Key::in_the_row(Keycode::new(key)));
        assert_eq!(keys, [None, Some(Key::Number(1)), Some(Key::Number(2)), Some(Key::Number(0)), None]);
    }

    #[test]
    fn you_can_go_on_typing_and_get_to_a_terminal() {
        let refused = |text: &str| {
            let (held, key) = Held::read(text);
            Combination { held, key: Key::named(&key).unwrap() }.refused().is_some()
        };
        for typing in ["Q", "Shift+Q", "Enter", "Left", "Shift+1", "Ctrl+Alt+F3"] {
            assert!(refused(typing), "{typing}");
        }
        for fine in
            ["Super+Q", "Ctrl+Q", "Alt+F4", "Print", "Shift+Print", "F5", "XF86AudioMute", "XF86MonBrightnessUp"]
        {
            assert!(!refused(fine), "{fine}");
        }
    }

    #[test]
    fn it_reads_back_as_it_was_written() {
        for text in ["Super+Ctrl+Alt+Shift+Q", "Super+Enter", "Super+1", "Super+PageUp", "Print", "Super+Comma"] {
            let (held, key) = Held::read(text);
            assert_eq!(Combination { held, key: Key::named(&key).unwrap() }.to_string(), text);
        }
    }
}
