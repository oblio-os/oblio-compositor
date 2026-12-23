use super::{
    Settings,
    file::{DEFAULT, with_missing_settings, with_title_bar},
};

#[test]
fn the_file_a_new_person_gets_says_what_the_defaults_are() {
    assert_eq!(Settings::from_text(DEFAULT, &Settings::default()).unwrap(), Settings::default());
    assert_eq!(Settings::from_text("", &Settings::default()).unwrap(), Settings::default());
}

#[test]
fn a_value_that_makes_no_sense_stays_as_it_was_and_the_rest_still_counts() {
    let mut now = Settings::default();
    now.windows.border_width = 5;
    now.theme.accent = crate::theme::hex(0x3366FF);
    let text = "[theme]\naccent = \"#e6c7\"\n[windows]\nborder_width = \"thick\"\ncorner_radius = 500\nresize_area = -3\n[tiling]\ninner_gap = 0\nouter_gap = 900";
    let new = Settings::from_text(text, &now).unwrap();
    assert_eq!((new.theme, new.gaps.inner, new.gaps.outer), (now.theme, 0, 60));
    let new = new.windows;
    assert_eq!((new.border_width, new.corner_radius, new.resize_area), (5, 24, 2));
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
    let new = Settings::from_text(&text, &Settings::default()).unwrap();
    assert!(new.title_bars.all);
    assert_eq!(new.title_bars.apps.get("org.kde.konsole"), Some(&false));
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
    let settings = |text| Settings::from_text(text, &Settings::default()).unwrap();
    assert_eq!(settings(&new), settings(old));

    // Nothing to add any more, also not to a file with everything in it.
    assert_eq!((with_missing_settings(&new).unwrap(), with_missing_settings(DEFAULT).unwrap()), (None, None));
    assert_eq!(settings(&with_missing_settings("").unwrap().unwrap()), Settings::default());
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
fn your_accent_colour_from_an_older_file_is_now_for_everything() {
    let old = "[windows]\nborder_width = 4 # thick!\naccent_color = \"#3366ff\" # blue\ninactive_color = \"#111111\"\n";
    let newer = "[windows]\nborder_width = 4 # thick!\ninactive_color = \"#111111\"\n\n[colors]\n# mine\naccent = \"#3366ff\" # blue\n";
    for old in [old, newer] {
        let new = with_missing_settings(old).unwrap().unwrap();
        assert!(!new.contains("accent_color") && !new.contains("[colors]"), "{new}");
        assert!(new.contains("border_width = 4 # thick!\ninactive_color"), "{new}");
        assert!(new.contains("\naccent = \"#3366ff\" # blue\n"), "{new}");
        let settings = Settings::from_text(&new, &Settings::default()).unwrap();
        assert_eq!(settings.theme.accent, crate::theme::hex(0x3366FF));
        assert_eq!(with_missing_settings(&new).unwrap(), None);
    }
}

#[test]
fn titles_have_no_size_of_their_own_any_more() {
    let old = DEFAULT.replace("text_size = 13", "text_size = 17").replace(
        "# The window's title in the bar.\nshow_title = true\n",
        "# The window's title in the bar, and how big its letters are, in pixels: 6 to 40. It never gets bigger than what fits.\n\
         show_title = false # mine\ntitle_size = 14\n",
    );
    let new = with_missing_settings(&old).unwrap().unwrap();
    assert!(
        new.contains("# The window's title in the bar.\nshow_title = false # mine\n# How big the minimise"),
        "{new}"
    );
    assert!(!new.contains("title_size"), "{new}");
    assert_eq!(Settings::from_text(&new, &Settings::default()).unwrap().theme.text_size, 17);
    assert_eq!(with_missing_settings(&new).unwrap(), None);
}
