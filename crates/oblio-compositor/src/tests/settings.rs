// The settings file, all the way: from what you write in it to what the desktop does.

use std::fs;

use super::desk::{B, Desk, SHIFT, SUPER, V};

/// You save this, and the desktop reads it.
fn write(desk: &mut Desk, text: &str) {
    fs::write(desk.settings(), text).unwrap();
    desk.oblio.read_settings();
    desk.settle();
}

/// What the shell heard last about mistakes, if it heard something new.
fn mistakes(desk: &mut Desk, shell: usize) -> Option<String> {
    let news = desk.of(shell).news();
    news.iter().rev().find_map(|news| news.strip_prefix("mistakes ").map(str::to_owned))
}

#[test]
fn a_mistake_is_on_the_screen_also_when_its_about_the_shell() {
    let mut desk = Desk::new();
    let shell = desk.shell();
    write(&mut desk, "[menu]\ncorner_radius = \"round\"\n[bar]\nsize = 40\nedge = \"middle\"\n[dock]\nshow = 1\n");
    let mistakes = mistakes(&mut desk, shell).unwrap();
    let lines: Vec<&str> = mistakes.lines().map(|line| line.split(", ").next().unwrap()).collect();
    assert_eq!(
        lines,
        [
            "line 2: corner_radius in [menu] can't be \"round\"",
            "line 5: edge in [bar] can't be \"middle\"",
            "line 7: show in [dock] can't be 1"
        ]
    );
    // And it's gone when it's right.
    write(&mut desk, "[menu]\ncorner_radius = 3\n");
    assert_eq!(self::mistakes(&mut desk, shell).as_deref(), Some(""));
}

#[test]
fn what_you_write_counts_at_once() {
    let mut desk = Desk::new();
    let app = desk.app();
    desk.open(app, "one");
    write(&mut desk, "[title_bars]\nshow = false\n[tiling]\nouter_gap = 0\n[windows]\nborder_width = 0\n");
    desk.keys(&[SUPER, V]);
    let (place, screen) = (desk.place("one"), desk.oblio.world.screen());
    assert_eq!((place.x, place.y, place.width, place.height), (screen.x, screen.y, screen.width, screen.height));
}

/// A key changes the world first, and the world is right. Not what the file said before that.
#[test]
fn nonsense_in_the_file_leaves_what_a_key_did() {
    let mut desk = Desk::new();
    let app = desk.app();
    desk.open(app, "one");
    write(&mut desk, "[title_bars]\nshow = false\n");
    // The file is broken for a while, so what this does can't be saved.
    write(&mut desk, "[title_bars\n");
    desk.keys(&[SUPER, SHIFT, B]);
    desk.keys(&[SUPER, B]);
    let now = desk.oblio.world.choices().clone();
    assert!(now.title_bars.all && now.title_bars.apps.get("test") == Some(&false));
    assert_eq!(fs::read_to_string(desk.settings()).unwrap(), "[title_bars\n");
    write(&mut desk, "[title_bars]\nshow = \"maybe\"\n[title_bars.apps]\ntest = \"maybe\"\n");
    assert_eq!(desk.oblio.world.choices().title_bars, now.title_bars);
}

#[test]
fn without_a_file_or_with_a_broken_one_everything_stays_as_it_was() {
    let mut desk = Desk::new();
    write(&mut desk, "[desktops]\ncount = 3\n[windows]\ncorner_radius = 4\n[tiling]\ninner_gap = 7\n");
    let (settings, choices) = (desk.oblio.settings.clone(), desk.oblio.world.choices().clone());
    assert_eq!((choices.desktops, settings.windows.corner_radius, choices.sizes.inner_gap), (3, 4, 7));
    write(&mut desk, "[desktops]\ncount = 9\n[windows\n");
    fs::remove_file(desk.settings()).unwrap();
    desk.oblio.read_settings();
    assert_eq!((&desk.oblio.settings, desk.oblio.world.choices()), (&settings, &choices));
    // Windows still do what they should.
    desk.keys(&[SUPER, SHIFT, B]);
    assert!(desk.oblio.world.choices().title_bars.all);
}
