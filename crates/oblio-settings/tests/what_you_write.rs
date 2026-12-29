// What people write in the file, and what comes of it.

use oblio_settings::{Arrangement, DEFAULT, Edge, Mistake, Settings, with_missing_settings, with_title_bar};

fn read(text: &str) -> ((Settings, Arrangement), Vec<Mistake>) {
    let (new, mistakes) = Settings::from_text(text, &Settings::default(), &Arrangement::default());
    let (mut settings, arrangement) = new.unwrap();
    settings.shortcuts.0.iter_mut().for_each(|written| written.line = None);
    ((settings, arrangement), mistakes)
}

fn lines(mistakes: &[Mistake]) -> Vec<Option<usize>> {
    mistakes.iter().map(|mistake| mistake.line).collect()
}

/// The numbers and words that a new person gets, written out once. When one changes, that should be on purpose.
#[test]
fn a_new_person_gets_this() {
    let ((new, arranged), _) = read("");
    assert!(new.general.animations && new.touchpad.tap_to_click && new.touchpad.natural_scrolling);
    assert_eq!((new.theme.accent.0, new.theme.font.as_str(), new.theme.text_size), (0xE6C784, "Inter", 13));
    assert_eq!((new.bar.edge, new.bar.size, new.dock.edge, new.dock.size), (Edge::Top, 35, Edge::Bottom, 52));
    assert_eq!(
        (new.menu.corner_radius, new.windows.corner_radius, new.default_apps.browser.as_str()),
        (22, 10, "firefox-esr")
    );
    assert_eq!((arranged.border_width, arranged.inner_gap, arranged.outer_gap, arranged.desktops), (2, 10, 20, 5));
    assert!(!arranged.title_bars && arranged.title_bars_of_apps.is_empty());
}

#[test]
fn a_typing_mistake_in_a_name_is_mentioned_and_your_apps_can_have_any_name() {
    let text = "[windows]\nborder_widht = 4\n[tilling]\ninner_gap = 3\n[title_bars]\nshow = true\n[title_bars.apps]\nfoot = true\n";
    let unknown = |line, name| Mistake { line: Some(line), what: format!("there's no {name}, so it does nothing") };
    assert_eq!(read(text).1, [unknown(2, "border_widht in [windows]"), unknown(3, "[tilling]")]);
}

#[test]
fn a_file_that_cant_be_read_changes_nothing_and_says_where_it_goes_wrong() {
    let text = "[windows]\nborder_width = 4\n[tiling\ninner_gap = 3\n";
    let (new, mistakes) = Settings::from_text(text, &Settings::default(), &Arrangement::default());
    assert_eq!((new, lines(&mistakes)), (None, vec![Some(3)]), "{mistakes:?}");
}

#[test]
fn mistakes_come_in_the_order_of_the_file() {
    let text = "[dock]\nsize = \"big\"\n[general]\nanimations = 1\n[nothing]\n[menu]\ncorner_radius = \"round\"\n[bar]\nedge = \"middle\"\n";
    let mistakes = read(text).1;
    assert_eq!(lines(&mistakes), [2, 4, 5, 7, 9].map(Some), "{mistakes:?}");
    assert_eq!(mistakes[3].what, "corner_radius in [menu] can't be \"round\", so it stays as it was");
}

#[test]
fn a_shortcut_is_written_as_one_text_or_a_few() {
    let text = "[shortcuts]\nclose = [\"Super+Q\", \"\"]\nminimise = 5\ntile = [\"Super+V\", 3]\nresize = []\n";
    let (new, mistakes) = Settings::from_text(text, &Settings::default(), &Arrangement::default());
    let shortcuts = new.unwrap().0.shortcuts;
    let find = |name| shortcuts.0.iter().find(|written| written.name == name).map(|it| (it.keys.join(" "), it.line));
    assert_eq!(find("close"), Some(("Super+Q".into(), Some(2))));
    assert_eq!(find("resize"), Some((String::new(), Some(5))));
    assert_eq!([find("minimise"), find("tile")], [3, 4].map(|line| Some((String::new(), Some(line)))));
    assert_eq!(find("maximise"), Some(("Super+D".into(), None)));
    assert_eq!(lines(&mistakes), [Some(3), Some(4)]);
    assert!(mistakes[0].what.contains("Write it like \"Super+C\""), "{mistakes:?}");
}

#[test]
fn an_app_whose_choice_makes_no_sense_keeps_the_one_it_has() {
    let now = Arrangement { title_bars_of_apps: [("foot".into(), true)].into(), ..Arrangement::default() };
    let text = "[title_bars.apps]\nfoot = \"yes\"\nkonsole = 3\n\"org.kde.dolphin\" = true\n";
    let (new, mistakes) = Settings::from_text(text, &Settings::default(), &now);
    let expected = [("foot".into(), true), ("org.kde.dolphin".into(), true)].into();
    assert_eq!((new.unwrap().1.title_bars_of_apps, lines(&mistakes)), (expected, vec![Some(2), Some(3)]));
}

#[test]
fn switching_a_title_bar_keeps_everything_else_you_wrote() {
    let text = "# mine\n[windows]\nborder_width = 4 # thick!\n\n[title_bars]\nshow = false # no\n";
    let text = with_title_bar(text, None, true).unwrap();
    let text = with_title_bar(&text, Some("org.kde.konsole"), false).unwrap();
    assert!(
        text.starts_with("# mine\n[windows]\nborder_width = 4 # thick!\n\n[title_bars]\nshow = true # no\n"),
        "{text}"
    );
    let ((_, arranged), _) = read(&text);
    assert!(arranged.title_bars);
    assert_eq!(arranged.title_bars_of_apps, [("org.kde.konsole".into(), false)].into());
}

#[test]
fn what_we_cant_read_we_never_change() {
    for text in ["[windows\nborder_width = 4", "[title_bars]\nshow = \n", "title_bars = 3"] {
        assert!(with_title_bar(text, None, true).is_err(), "{text}");
    }
    assert!(with_title_bar("[title_bars]\napps = true\n", Some("foot"), true).is_err());
}

#[test]
fn an_older_file_gets_the_new_settings_and_keeps_what_you_wrote() {
    let old = "# mine\n[windows]\nborder_width = 4 # thick!\n\n[title_bars]\nshow = true\n\n[title_bars.apps]\nfoot = false\n";
    let new = with_missing_settings(old).unwrap().unwrap();
    assert!(new.starts_with("# mine\n[windows]\nborder_width = 4 # thick!\n"), "{new}");
    assert!(new.contains("# How tall the bar is") && new.contains("height = 32"), "{new}");
    assert_eq!(read(&new), read(old));

    // Nothing to add any more, also not to a file with everything in it.
    assert_eq!((with_missing_settings(&new).unwrap(), with_missing_settings(DEFAULT).unwrap()), (None, None));
    assert_eq!(read(&with_missing_settings("").unwrap().unwrap()), read(""));
}

#[test]
fn an_older_file_gets_the_cursor_settings_at_the_end() {
    let old = "[windows]\nborder_width = 4 # thick!\n\n# my apps\n[title_bars.apps]\nfoot = true\n";
    let new = with_missing_settings(old).unwrap().unwrap();
    let cursor = DEFAULT.split_once("\n[cursor]").unwrap().1;
    assert!(new.contains("foot = true\n") && new.ends_with(&format!("\n\n[cursor]{cursor}")), "{new}");
    assert_eq!(with_missing_settings(&new).unwrap(), None);
}

/// Half a file, letters in the wrong place, and anything else that an editor or a cat on the keyboard can make of it. Whatever it is: we go on,
/// and never write something that we can't read ourselves.
#[test]
fn no_text_at_all_can_stop_us() {
    let check = |text: &str| {
        let (new, mistakes) = Settings::from_text(text, &Settings::default(), &Arrangement::default());
        assert!(new.is_some() || mistakes.len() == 1, "{text}");
        let last = text.split('\n').count();
        assert!(
            mistakes.iter().all(|mistake| mistake.line.is_none_or(|line| (1..=last).contains(&line))),
            "{mistakes:?}"
        );
        for changed in [with_title_bar(text, Some("a.b \"c\""), true).ok(), with_missing_settings(text).ok().flatten()]
        {
            let again = changed.map(|text| Settings::from_text(&text, &Settings::default(), &Arrangement::default()).0);
            assert!(again.is_none_or(|new| new.is_some()), "{text}");
        }
    };
    let ends = DEFAULT.char_indices().map(|(at, _)| at).step_by(7);
    ends.for_each(|end| check(&DEFAULT[..end]));
    let long = "é".repeat(100_000);
    for text in [
        "\0",
        "\u{feff}[windows]\nborder_width = 3",
        "[[[",
        "= 3",
        "a.b.c = 1",
        &long,
        &format!("[theme]\nfont = \"{long}\""),
    ] {
        check(text);
    }
    // Four at the same time.
    std::thread::scope(|threads| {
        (1..=4).for_each(|seed| _ = threads.spawn(move || random_texts(seed).for_each(|text| check(&text))))
    });
}

/// Our own file with a few pieces of it replaced. For one seed they're the same every time, so that a mistake can be found again.
fn random_texts(seed: u64) -> impl Iterator<Item = String> {
    let mut number = seed;
    let mut below = move |most: usize| {
        number = number.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (number >> 33) as usize % most
    };
    let pieces =
        ["[", "]", "=", "\"", "\n", "#", ".", "{", "}", ",", "-", "3", "é", "\0", "\r", "true", "[bar]", "'''"];
    (0..400).map(move |_| {
        let mut text = DEFAULT.to_owned();
        for _ in 0..=below(3) {
            let (from, length) = (below(text.len()), below(12));
            let start = text.floor_char_boundary(from);
            let end = text.floor_char_boundary((start + length).min(text.len())).max(start);
            text.replace_range(start..end, pieces[below(pieces.len())]);
        }
        text
    })
}
