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
    let accent = now.windows.accent_color;
    let text = "[windows]\nborder_width = \"thick\"\naccent_color = \"#e6c7\"\ncorner_radius = 500\nresize_area = -3";
    let new = Settings::from_text(text, &now).unwrap().windows;
    assert_eq!((new.border_width, new.accent_color, new.corner_radius, new.resize_area), (5, accent, 24, 2));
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
