// What has to be true for every setting there is. These go through default.toml by themselves, so a new setting is tested too, without anyone
// thinking of it.

use oblio_settings::{Arrangement, DEFAULT, Mistake, Settings};
use toml_edit::{Document, DocumentMut, Item, Value};

type Everything = (Settings, Arrangement);

/// One line of the default file.
struct Setting {
    table: String,
    name: String,
    value: Item,
    /// Its line, from 1.
    line: usize,
}

impl std::fmt::Display for Setting {
    fn fmt(&self, to: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(to, "{} in [{}]", self.name, self.table)
    }
}

fn all() -> Vec<Setting> {
    let file = Document::parse(DEFAULT).unwrap();
    let mut all = Vec::new();
    for (table, settings) in file.iter() {
        for (name, value) in settings.as_table().unwrap().iter().filter(|(_, value)| value.is_value()) {
            let line = DEFAULT[..value.span().unwrap().start].lines().count();
            all.push(Setting { table: table.into(), name: name.into(), value: value.clone(), line });
        }
    }
    assert!(all.len() > 50, "only {} settings: is this still the right file?", all.len());
    all
}

/// The default file with another value for this one.
fn with(text: &str, setting: &Setting, value: &str) -> String {
    let mut file: DocumentMut = text.parse().unwrap();
    file[&setting.table][&setting.name] = Item::Value(value.parse::<Value>().unwrap());
    file.to_string()
}

fn default() -> Everything {
    (Settings::default(), Arrangement::default())
}

fn read(text: &str, now: &Everything) -> (Everything, Vec<Mistake>) {
    let (new, mistakes) = Settings::from_text(text, &now.0, &now.1);
    (new.unwrap(), mistakes)
}

/// Another value that's fine too, for any setting.
fn another(setting: &Setting) -> String {
    if let Some(on) = setting.value.as_bool() {
        return (!on).to_string();
    }
    if let Some(number) = setting.value.as_integer() {
        let (least, _) = limits(setting);
        return if number == least { number + 1 } else { number - 1 }.to_string();
    }
    let before = read(DEFAULT, &default()).0;
    for text in ["\"#123456\"", "\"left\"", "\"something else\""] {
        let (new, mistakes) = read(&with(DEFAULT, setting, text), &default());
        if mistakes.is_empty() && new != before {
            return text.into();
        }
    }
    panic!("{setting} does nothing, whatever it says");
}

/// What the explanation above it says, like "0 to 6". That's what people read.
fn limits(setting: &Setting) -> (i64, i64) {
    let above: Vec<&str> = DEFAULT.lines().take(setting.line - 1).collect();
    for line in above.iter().rev().take_while(|line| !line.starts_with('[')) {
        let words: Vec<&str> = line.split([' ', '.', ',']).collect();
        let number = |word: &str| word.parse::<i64>().ok();
        let found =
            words.windows(3).find_map(|three| (three[1] == "to").then_some((number(three[0])?, number(three[2])?)));
        if let Some(limits) = found {
            return limits;
        }
    }
    panic!("the explanation of {setting} has to say what it can be, like \"0 to 6\"");
}

#[test]
fn nothing_in_the_default_file_is_a_mistake() {
    let (new, mistakes) = read(DEFAULT, &default());
    assert_eq!(mistakes, []);
    // An empty file says the same as that one, only without its lines.
    let mut without_lines = new;
    without_lines.0.shortcuts.0.iter_mut().for_each(|written| written.line = None);
    assert_eq!(without_lines, default());
    assert_eq!(read("", &default()), (default(), Vec::new()));
}

#[test]
fn every_setting_does_something() {
    let before = read(DEFAULT, &default()).0;
    for setting in all() {
        let (new, mistakes) = read(&with(DEFAULT, &setting, &another(&setting)), &default());
        assert_eq!(mistakes, [], "{setting}");
        assert_ne!(new, before, "{setting} does nothing: nobody reads it");
    }
}

/// Everything in your file is different from the defaults, and one thing makes no sense. You hear of that one, with its line. It stays as it
/// was, and all the others are as you wrote them.
#[test]
fn nonsense_in_any_setting_is_one_mistake_and_the_rest_still_counts() {
    let yours = all().iter().fold(DEFAULT.to_owned(), |text, setting| with(&text, setting, &another(setting)));
    for setting in all() {
        for nonsense in ["3.5", "{ a = 1 }", "2026-12-29", "[[]]"] {
            let (new, mistakes) = read(&with(&yours, &setting, nonsense), &default());
            let lines: Vec<_> = mistakes.iter().map(|mistake| mistake.line).collect();
            assert_eq!(lines, [Some(setting.line)], "{setting} is {nonsense}: {mistakes:?}");
            assert!(mistakes[0].what.contains(&setting.name) && mistakes[0].what.contains(&setting.table));
            // A shortcut with keys that can't be, has none.
            let stays = if setting.table == "shortcuts" { "\"\"".into() } else { setting.value.to_string() };
            assert_eq!(new, read(&with(&yours, &setting, &stays), &default()).0, "{setting} is {nonsense}");
        }
    }
}

/// The same the other way round: it stays as it is *now*, and that isn't always the default.
#[test]
fn what_makes_no_sense_stays_as_it_is_now() {
    let yours = all().iter().fold(DEFAULT.to_owned(), |text, setting| with(&text, setting, &another(setting)));
    let now = read(&yours, &default()).0;
    for setting in all().iter().filter(|setting| setting.table != "shortcuts") {
        assert_eq!(read(&with(&yours, setting, "3.5"), &now).0, now, "{setting}");
    }
}

#[test]
fn what_isnt_in_your_file_gets_its_default_whatever_it_is_now() {
    let yours = all().iter().fold(DEFAULT.to_owned(), |text, setting| with(&text, setting, &another(setting)));
    let now = read(&yours, &default()).0;
    assert_eq!(read("", &now), (default(), Vec::new()));
}

#[test]
fn the_limits_that_people_read_are_the_real_ones() {
    let numbers: Vec<Setting> = all().into_iter().filter(|setting| setting.value.is_integer()).collect();
    assert!(numbers.len() > 10);
    for setting in numbers {
        let (least, most) = limits(&setting);
        let at = |number: i64| read(&with(DEFAULT, &setting, &number.to_string()), &default());
        // Outside of them it's the nearest one, and that's no mistake.
        for (outside, inside) in [(least - 1, least), (most + 1, most), (i64::MIN, least), (i64::MAX, most)] {
            assert_eq!(at(outside), at(inside), "{setting}: {outside}");
        }
        assert_ne!(at(least), at(least + 1), "{setting} stops above {least}");
        assert_ne!(at(most), at(most - 1), "{setting} stops below {most}");
        let default = setting.value.as_integer().unwrap();
        assert!((least..=most).contains(&default), "{setting} is {default} for a new person");
    }
}

#[test]
fn a_table_that_isnt_one_is_a_mistake_too_and_changes_nothing() {
    let yours = all().iter().fold(DEFAULT.to_owned(), |text, setting| with(&text, setting, &another(setting)));
    let now = read(&yours, &default()).0;
    for (table, _) in Document::parse(DEFAULT).unwrap().iter() {
        for text in [format!("{table} = 3\n"), format!("[[{table}]]\n")] {
            let (new, mistakes) = read(&text, &now);
            assert_eq!(
                mistakes.iter().map(|mistake| mistake.line).collect::<Vec<_>>(),
                [Some(1)],
                "{text}{mistakes:?}"
            );
            // Only what's in that table stays. The others aren't in this file at all.
            let mut file: DocumentMut = DEFAULT.parse().unwrap();
            file[table] = yours.parse::<DocumentMut>().unwrap()[table].clone();
            let lineless = |mut all: Everything| {
                all.0.shortcuts.0.iter_mut().for_each(|written| written.line = None);
                all
            };
            assert_eq!(lineless(new), lineless(read(&file.to_string(), &default()).0), "{text}");
        }
    }
}
