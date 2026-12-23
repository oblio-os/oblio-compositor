use super::{
    Settings,
    file::{DEFAULT, with_title_bar},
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
