use oblio_world::Choices;

use super::{
    Mistake, Settings,
    file::{DEFAULT, real, with_missing_settings, with_title_bar},
};

/// What this text says, for a new person, wherever in the file it says so.
fn read(text: &str) -> (Settings, Choices) {
    let (mut settings, choices) = Settings::from_text(text, &Settings::default(), &Choices::default()).0.unwrap();
    settings.shortcuts.0.iter_mut().for_each(|written| written.line = None);
    (settings, choices)
}

#[test]
fn the_file_a_new_person_gets_says_what_the_defaults_are() {
    let default = (Settings::default(), Choices { desktops: 5, ..Choices::default() });
    assert_eq!((read(DEFAULT), read("")), (default.clone(), default));
}

#[test]
fn a_value_that_makes_no_sense_stays_as_it_was_and_the_rest_still_counts() {
    let (mut now, mut chosen) = (Settings::default(), Choices::default());
    chosen.sizes.border = 5;
    now.theme.accent = crate::theme::hex(0x3366FF);
    let text = "[theme]\naccent = \"#e6c7\"\n[windows]\nborder_width = \"thick\"\ncorner_radius = 500\nresize_area = -3\n[tiling]\ninner_gap = 0\nouter_gap = 900";
    let (new, mistakes) = Settings::from_text(text, &now, &chosen);
    let (new, choices) = new.unwrap();
    let lines: Vec<_> = mistakes.iter().map(|mistake| mistake.line).collect();
    assert_eq!(lines, [Some(2), Some(4)], "{mistakes:?}");
    assert_eq!((new.theme, choices.sizes.inner_gap, choices.sizes.outer_gap), (now.theme, 0, 60));
    assert_eq!((choices.sizes.border, new.windows.corner_radius, new.windows.resize_area), (5, 24, 2));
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
    let (_, choices) = read(&text);
    assert!(choices.title_bars.all);
    assert_eq!(choices.title_bars.apps.get("org.kde.konsole"), Some(&false));
}

#[test]
fn a_file_with_a_mistake_is_never_written_to() {
    assert!(with_title_bar("[windows\nborder_width = 4", None, true).is_err());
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

#[test]
fn a_link_stays_a_link_also_when_the_real_file_is_gone() {
    let folder = std::env::temp_dir().join(format!("oblio-link-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let link = folder.join("desktop-settings.toml");
    std::os::unix::fs::symlink("mine/real.toml", &link).unwrap();
    let found = real(link);
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(found, folder.join("mine/real.toml"));
    assert_eq!(real(folder.join("nothing")), folder.join("nothing"));
}

#[test]
fn natural_scrolling_is_on_until_you_switch_it_off() {
    let natural = |text, now: &Settings| {
        Settings::from_text(text, now, &Choices::default()).0.unwrap().0.touchpad.natural_scrolling
    };
    let mut off = Settings::default();
    assert!(natural("", &off));
    off.touchpad.natural_scrolling = false;
    assert!(!natural("[touchpad]\nnatural_scrolling = false", &Settings::default()));
    assert!(!natural("[touchpad]\nnatural_scrolling = \"yes\"", &off));
}

#[test]
fn there_are_five_desktops_until_you_choose_another_number() {
    let desktops = |text| read(text).1.desktops;
    let counts = ["", "[desktops]\ncount = 3", "[desktops]\ncount = 0", "[desktops]\ncount = 99"].map(desktops);
    assert_eq!(counts, [5, 3, 1, 10]);
}

#[test]
fn things_may_move_until_you_switch_that_off() {
    let moves = |text| read(text).0.general.animations;
    assert_eq!(["", "[general]\nanimations = false"].map(moves), [true, false]);
    let text = "[general]\nanimations = \"no\"";
    let mistakes = Settings::from_text(text, &Settings::default(), &Choices::default()).1;
    assert_eq!(mistakes.iter().map(|mistake| mistake.line).collect::<Vec<_>>(), [Some(2)], "{mistakes:?}");
}

#[test]
fn tapping_clicks_until_you_switch_it_off() {
    let taps = |text| read(text).0.touchpad.tap_to_click;
    assert_eq!(["", "[touchpad]\ntap_to_click = false"].map(taps), [true, false]);
}

#[test]
fn a_typing_mistake_in_a_name_is_mentioned_and_your_apps_can_have_any_name() {
    let text = "[windows]\nborder_widht = 4\n[tilling]\ninner_gap = 3\n[title_bars]\nshow = true\n[title_bars.apps]\nfoot = true\n";
    let mistakes = |text| Settings::from_text(text, &Settings::default(), &Choices::default()).1;
    let unknown = |line, name| Mistake { line: Some(line), what: format!("there's no {name}, so it does nothing") };
    assert_eq!(mistakes(text), [unknown(2, "border_widht in [windows]"), unknown(3, "[tilling]")]);
    assert_eq!(mistakes(DEFAULT), []);
}

#[test]
fn a_file_that_cant_be_read_changes_nothing_and_says_where_it_goes_wrong() {
    let text = "[windows]\nborder_width = 4\n[tiling\ninner_gap = 3\n";
    let (new, mistakes) = Settings::from_text(text, &Settings::default(), &Choices::default());
    assert_eq!(new, None);
    assert_eq!(mistakes.iter().map(|mistake| mistake.line).collect::<Vec<_>>(), [Some(3)], "{mistakes:?}");
}

#[test]
fn a_shortcut_is_written_as_one_text_or_a_few() {
    let text = "[shortcuts]\nclose = [\"Super+Q\", \"\"]\nminimise = 5\n";
    let (new, mistakes) = Settings::from_text(text, &Settings::default(), &Choices::default());
    let shortcuts = new.unwrap().0.shortcuts;
    let find = |name| shortcuts.0.iter().find(|written| written.name == name).map(|it| (it.keys.join(" "), it.line));
    assert_eq!(find("close"), Some(("Super+Q".into(), Some(2))));
    assert_eq!(find("minimise"), Some((String::new(), Some(3))));
    assert_eq!(find("maximise"), Some(("Super+D".into(), None)));
    assert_eq!(mistakes.len(), 1);
    assert!(mistakes[0].what.contains("Write it like \"Super+C\""), "{mistakes:?}");
}
