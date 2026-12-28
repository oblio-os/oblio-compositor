use oblio_world::{DesktopNumber, Side};
use smithay::input::keyboard::{Keysym, KeysymHandle, ModifiersState};

use super::{
    keys::{Combination, Held, Key},
    shortcut::Shortcut,
};
use crate::settings::{DefaultApp, Mistake, ShortcutSettings, Written};

/// What a name in [shortcuts] stands for, and so how many keys it needs.
#[derive(Clone, Copy)]
enum Does {
    One(Shortcut),
    /// A key for each side.
    ToSide(fn(Side) -> Shortcut),
    /// A key for each of the ten desktops.
    ToDesktop(fn(DesktopNumber) -> Shortcut),
}

/// Every name that [shortcuts] can have, besides `WITH_MOUSE`. A new shortcut needs a line here, and one in the default file.
const NAMES: [(&str, Does); 24] = [
    ("open_terminal", Does::One(Shortcut::Open(DefaultApp::Terminal))),
    ("open_files", Does::One(Shortcut::Open(DefaultApp::Files))),
    ("open_browser", Does::One(Shortcut::Open(DefaultApp::Browser))),
    ("close", Does::One(Shortcut::Close)),
    ("minimise", Does::One(Shortcut::Minimise)),
    ("maximise", Does::One(Shortcut::Maximise)),
    ("fullscreen", Does::One(Shortcut::Fullscreen)),
    ("tile", Does::One(Shortcut::Tiled)),
    ("title_bar", Does::One(Shortcut::TitleBar)),
    ("previous_window", Does::One(Shortcut::Previous)),
    ("bring_back", Does::One(Shortcut::BringBackLast)),
    ("show_desktop", Does::One(Shortcut::ShowDesktop)),
    ("all_title_bars", Does::One(Shortcut::AllTitleBars)),
    (USE_WINDOW, Does::ToSide(Shortcut::Use)),
    ("move_tile", Does::ToSide(Shortcut::Move)),
    ("resize", Does::ToSide(|side| Shortcut::Resize { side, held: false })),
    ("turn_split", Does::One(Shortcut::TurnSplit)),
    ("fill_up", Does::One(Shortcut::FillUp)),
    ("tile_new_windows", Does::One(Shortcut::Mode)),
    ("go_to_desktop", Does::ToDesktop(Shortcut::GoTo)),
    ("take_to_desktop", Does::ToDesktop(Shortcut::SendTo)),
    ("previous_desktop", Does::One(Shortcut::PreviousDesktop)),
    ("next_desktop", Does::One(Shortcut::NextDesktop)),
    ("empty_desktop", Does::One(Shortcut::EmptyDesktop)),
];

const WITH_MOUSE: &str = "with_mouse";
const USE_WINDOW: &str = "use_window";

/// Which keys do what. It's made from what the settings say, and nothing else knows a key.
#[derive(Debug, Default)]
pub struct Shortcuts {
    all: Vec<Bound>,
    /// Hold one of these, and a click anywhere on a window is ours.
    with_mouse: Vec<Held>,
    /// What you hold to go from window to window.
    to_windows: Vec<Held>,
}

#[derive(Debug)]
struct Bound {
    keys: Combination,
    does: Shortcut,
    /// Its place in the settings.
    name: String,
    line: Option<usize>,
}

impl Shortcuts {
    /// With what's wrong in them. What we can't use does nothing, and the rest works.
    pub fn new(settings: &ShortcutSettings) -> (Self, Vec<Mistake>) {
        let (mut new, mut mistakes) = (Self::default(), Vec::new());
        // The first one in the file gets the keys. A default that isn't in the file makes way for what you wrote.
        let mut all: Vec<&Written> = settings.0.iter().collect();
        all.sort_by_key(|written| written.line.unwrap_or(usize::MAX));
        for written in all {
            let mut wrong = |what: String| mistakes.push(Mistake { line: written.line, what });
            for text in &written.keys {
                if let Err(why) = new.read(written, text) {
                    wrong(format!("\"{text}\" can't be the keys for {}: {why}", written.name));
                }
            }
        }
        mistakes.extend(new.take_doubles());
        (new, mistakes)
    }

    fn read(&mut self, written: &Written, text: &str) -> Result<(), String> {
        let (held, key) = Held::read(text);
        if written.name == WITH_MOUSE {
            if !key.is_empty() {
                return Err("it needs only Super, Ctrl, Alt or Shift".into());
            }
            self.with_mouse.push(held);
            return Ok(());
        }
        let Some((_, does)) = NAMES.iter().find(|(name, _)| *name == written.name) else { return Ok(()) };
        let keys: Vec<(Key, Shortcut)> = match does {
            Does::One(shortcut) => vec![(one_key(&key)?, *shortcut)],
            Does::ToSide(to) => four_keys(&key)?.into_iter().map(|(key, side)| (key, to(side))).collect(),
            Does::ToDesktop(to) => ten_keys(&key)?.map(|(key, desktop)| (key, to(desktop))).collect(),
        };
        let keys: Vec<_> = keys.into_iter().map(|(key, does)| (Combination { held, key }, does)).collect();
        if let Some(why) = keys.iter().find_map(|(keys, _)| keys.refused()) {
            return Err(why);
        }
        if written.name == USE_WINDOW {
            self.to_windows.push(held);
        }
        let (name, line) = (&written.name, written.line);
        self.all.extend(keys.into_iter().map(|(keys, does)| Bound { keys, does, name: name.clone(), line }));
        Ok(())
    }

    /// The same keys can't do two things. The first one keeps them, and this says it once for every two names.
    fn take_doubles(&mut self) -> Vec<Mistake> {
        let mut kept: Vec<Bound> = Vec::new();
        let mut doubles: Vec<(Bound, usize, Vec<String>)> = Vec::new();
        for bound in self.all.drain(..) {
            let Some(first) = kept.iter().position(|kept| kept.keys == bound.keys) else {
                kept.push(bound);
                continue;
            };
            // The same thing twice does no harm.
            if kept[first].does == bound.does {
                continue;
            }
            let keys = bound.keys.to_string();
            match doubles
                .iter_mut()
                .find(|(double, by, _)| double.name == bound.name && kept[*by].name == kept[first].name)
            {
                Some((.., all)) => all.push(keys),
                None => doubles.push((bound, first, vec![keys])),
            }
        }
        let mistakes = doubles.into_iter().map(|(double, first, keys)| {
            let (first, keys) = (&kept[first], keys.join(", "));
            let place = first.line.map_or(String::new(), |line| format!(" on line {line}"));
            let default = if double.line.is_none() { " (its default)" } else { "" };
            let what = format!(
                "{keys} is used twice: for {}{place}, and for {}{default}. Only {} works",
                first.name, double.name, first.name
            );
            Mistake { line: double.line.or(first.line), what }
        });
        let mistakes = mistakes.collect();
        self.all = kept;
        mistakes
    }

    /// The one on this key with these held, if it's one of ours.
    pub fn on(&self, key: &KeysymHandle<'_>, held: &ModifiersState) -> Option<Shortcut> {
        // The way out always works, whatever the settings say.
        for_terminal(key.modified_sym()).or_else(|| self.find(Key::pressed(key), held.into()))
    }

    fn find(&self, mut keys: impl Iterator<Item = Key>, held: Held) -> Option<Shortcut> {
        keys.find_map(|key| {
            self.all.iter().find(|bound| bound.keys == Combination { held, key }).map(|bound| bound.does)
        })
    }

    /// With this held, a click is ours. There can be more held than that.
    pub fn takes_clicks(&self, held: &ModifiersState) -> bool {
        self.with_mouse.iter().any(|needed| Held::from(held).has(*needed))
    }

    /// Are you going from window to window?
    pub fn goes_to_windows(&self, held: &ModifiersState) -> bool {
        self.to_windows.iter().any(|needed| Held::from(held).has(*needed))
    }
}

/// Ctrl+Alt+F1 to F12, on every keyboard.
fn for_terminal(key: Keysym) -> Option<Shortcut> {
    let first = Keysym::XF86_Switch_VT_1.raw();
    let number = key.raw().checked_sub(first).filter(|past| *past < 12)? + 1;
    Some(Shortcut::Terminal(number as i32))
}

fn is(text: &str, name: &str) -> bool {
    text.eq_ignore_ascii_case(name)
}

fn one_key(text: &str) -> Result<Key, String> {
    match text {
        "" => Err("there's a key missing after those".into()),
        _ if is(text, "Arrows") || is(text, "Numbers") => Err("it needs one key".into()),
        _ => Key::named(text).ok_or_else(|| format!("there's no key called {text}")),
    }
}

fn four_keys(text: &str) -> Result<Vec<(Key, Side)>, String> {
    let sides = [Side::Left, Side::Bottom, Side::Top, Side::Right];
    if is(text, "Arrows") {
        let arrows = [Keysym::Left, Keysym::Down, Keysym::Up, Keysym::Right].map(Key::Other);
        return Ok(arrows.into_iter().zip(sides).collect());
    }
    let letters: Option<Vec<Key>> = text.chars().map(|letter| Key::named(letter.encode_utf8(&mut [0; 4]))).collect();
    let letters = letters.filter(|keys| keys.len() == 4 && !(1..4).any(|at| keys[..at].contains(&keys[at])));
    let why = "it needs four keys: Arrows, or four letters like HJKL";
    Ok(letters.ok_or(why)?.into_iter().zip(sides).collect())
}

/// 1 to 9, and 0 for the tenth.
fn ten_keys(text: &str) -> Result<impl Iterator<Item = (Key, DesktopNumber)>, String> {
    let why = "it needs ten keys: Numbers";
    is(text, "Numbers")
        .then(|| (1..=10).map(|desktop| (Key::Number((desktop % 10) as u8), DesktopNumber(desktop))))
        .ok_or(why.into())
}

#[cfg(test)]
mod tests {
    use oblio_world::Choices;

    use super::*;
    use crate::settings::Settings;

    /// What this [shortcuts] says. Its first line is number 2.
    fn read(text: &str) -> (Shortcuts, Vec<String>) {
        let text = format!("[shortcuts]\n{text}");
        let (new, mistakes) = Settings::from_text(&text, &Settings::default(), &Choices::default());
        assert_eq!(mistakes, []);
        let (shortcuts, mistakes) = Shortcuts::new(&new.unwrap().0.shortcuts);
        let line = |line: Option<usize>| line.map_or("-".into(), |line| line.to_string());
        (shortcuts, mistakes.into_iter().map(|mistake| format!("{} {}", line(mistake.line), mistake.what)).collect())
    }

    impl Shortcuts {
        fn at(&self, text: &str) -> Option<Shortcut> {
            let (held, key) = Held::read(text);
            self.find(Key::named(&key).into_iter(), held)
        }
    }

    #[test]
    fn the_default_file_has_every_shortcut_once_and_no_mistakes() {
        let settings = ShortcutSettings::default();
        let mut written: Vec<&str> = settings.0.iter().map(|written| written.name.as_str()).collect();
        let mut known: Vec<&str> = NAMES.iter().map(|(name, _)| *name).chain([WITH_MOUSE]).collect();
        written.sort_unstable();
        known.sort_unstable();
        assert_eq!(written, known);
        assert_eq!(Shortcuts::new(&settings).1, []);
        assert!(settings.0.iter().all(|written| !written.keys.is_empty()));
    }

    #[test]
    fn without_a_choice_of_yours_the_keys_are_these() {
        let (shortcuts, _) = read("");
        let resize = Shortcut::Resize { side: Side::Top, held: false };
        for (keys, does) in [
            ("Super+Enter", Shortcut::Open(DefaultApp::Terminal)),
            ("Super+Q", Shortcut::Close),
            ("Super+C", Shortcut::Minimise),
            ("Super+Shift+C", Shortcut::BringBackLast),
            ("Super+D", Shortcut::Maximise),
            ("Super+Shift+D", Shortcut::ShowDesktop),
            ("Super+Left", Shortcut::Use(Side::Left)),
            ("Super+Shift+Down", Shortcut::Move(Side::Bottom)),
            ("Super+Ctrl+Shift+Up", resize),
            ("Super+Ctrl+Right", Shortcut::NextDesktop),
            ("Super+Ctrl+Down", Shortcut::EmptyDesktop),
            ("Super+1", Shortcut::GoTo(DesktopNumber(1))),
            ("Super+KP_2", Shortcut::GoTo(DesktopNumber(2))),
            ("Super+Shift+0", Shortcut::SendTo(DesktopNumber(10))),
        ] {
            assert_eq!(shortcuts.at(keys), Some(does), "{keys}");
        }
        // Exactly its own keys, and the rest is for the app.
        for keys in
            ["Q", "Ctrl+Q", "Super+Ctrl+Q", "Super+Alt+Q", "Super+Ctrl+Up", "Super+Alt+1", "Super+Z", "Super+Tab"]
        {
            assert_eq!(shortcuts.at(keys), None, "{keys}");
        }
    }

    #[test]
    fn you_choose_other_keys_or_a_few_or_none() {
        let (shortcuts, mistakes) =
            read("close = \"Alt+F4\"\nturn_split = [\"Super+X\", \"super+j\"]\nminimise = \"\"");
        assert_eq!(mistakes, [""; 0]);
        assert_eq!(["Alt+F4", "Super+Q"].map(|keys| shortcuts.at(keys)), [Some(Shortcut::Close), None]);
        assert_eq!(["Super+X", "Super+J"].map(|keys| shortcuts.at(keys)), [Some(Shortcut::TurnSplit); 2]);
        assert_eq!(shortcuts.at("Super+C"), None);
    }

    #[test]
    fn four_letters_are_left_down_up_and_right() {
        let (shortcuts, mistakes) = read("use_window = \"Super+HJKL\"");
        assert_eq!(mistakes, [""; 0]);
        let sides = [Side::Left, Side::Bottom, Side::Top, Side::Right].map(|side| Some(Shortcut::Use(side)));
        assert_eq!(["Super+H", "Super+J", "Super+K", "Super+L"].map(|keys| shortcuts.at(keys)), sides);
    }

    #[test]
    fn the_same_keys_twice_are_for_the_first_one_and_you_hear_which_lines() {
        let (shortcuts, mistakes) =
            read("minimise = \"Super+Y\"\nclose = \"Shift+Super+M\"\nfill_up = \"super+shift+m\"");
        assert_eq!(mistakes, ["4 Super+Shift+M is used twice: for close on line 3, and for fill_up. Only close works"]);
        assert_eq!(shortcuts.at("Super+Shift+M"), Some(Shortcut::Close));

        // What you wrote goes before a default that isn't in your file.
        let (shortcuts, mistakes) = read("fill_up = \"Super+E\"");
        assert_eq!(
            mistakes,
            ["2 Super+E is used twice: for fill_up on line 2, and for open_files (its default). Only fill_up works"]
        );
        assert_eq!(shortcuts.at("Super+E"), Some(Shortcut::FillUp));

        // Four keys that are the same are one mistake.
        let (_, mistakes) = read("use_window = \"Super+Arrows\"\nresize = \"Super+Arrows\"");
        assert_eq!(mistakes.len(), 1);
        assert!(
            mistakes[0].starts_with("3 Super+Left, Super+Down, Super+Up, Super+Right is used twice"),
            "{mistakes:?}"
        );
    }

    #[test]
    fn keys_that_cant_be_do_nothing_and_you_hear_why() {
        for (text, why) in [
            ("close = \"Supr+Q\"", "there's no key called Supr+Q"),
            ("close = \"Super\"", "there's a key missing"),
            ("close = \"Q\"", "Q is for typing"),
            ("close = \"Ctrl+Alt+F3\"", "always goes to a text terminal"),
            ("close = \"Super+Arrows\"", "it needs one key"),
            ("use_window = \"Super+W\"", "it needs four keys"),
            ("use_window = \"Super+HHKL\"", "it needs four keys"),
            ("go_to_desktop = \"Super+1\"", "it needs ten keys"),
            ("with_mouse = \"Super+Q\"", "it needs only Super"),
        ] {
            let (shortcuts, mistakes) = read(text);
            assert_eq!(mistakes.len(), 1, "{text}: {mistakes:?}");
            assert!(mistakes[0].starts_with("2 ") && mistakes[0].contains(why), "{mistakes:?}");
            // The rest still works.
            assert_eq!(shortcuts.at("Super+C"), Some(Shortcut::Minimise));
        }
    }

    #[test]
    fn a_click_is_ours_with_what_you_chose_for_it() {
        let [logo, both, alt] = [(true, false, false), (true, true, false), (false, false, true)]
            .map(|(logo, shift, alt)| ModifiersState { logo, shift, alt, ..Default::default() });
        let clicks = |shortcuts: &Shortcuts| [logo, both, alt].map(|held| shortcuts.takes_clicks(&held));
        assert_eq!(clicks(&read("").0), [true, true, false]);
        assert_eq!(clicks(&read("with_mouse = \"Alt\"").0), [false, false, true]);
        assert_eq!(clicks(&read("with_mouse = \"\"").0), [false; 3]);
        // The guide goes with the arrows, not with the mouse.
        assert!(read("with_mouse = \"Alt\"").0.goes_to_windows(&logo));
        assert!(read("use_window = \"Alt+HJKL\"").0.goes_to_windows(&alt));
    }

    #[test]
    fn terminals_are_on_the_function_keys() {
        assert_eq!(for_terminal(Keysym::XF86_Switch_VT_2), Some(Shortcut::Terminal(2)));
        assert_eq!(for_terminal(Keysym::XF86_Switch_VT_12), Some(Shortcut::Terminal(12)));
        assert_eq!([Keysym::F2, Keysym::a, Keysym::XF86_Ungrab].map(for_terminal), [None; 3]);
    }
}
