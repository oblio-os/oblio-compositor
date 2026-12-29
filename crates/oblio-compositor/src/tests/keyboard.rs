// Who hears a key.

use oblio_settings::{Arrangement, Settings};

use super::{
    app::Heard,
    desk::{A, CAPS, CTRL, D, Desk, LEFT, NUM, Q, SCREEN, SHIFT, SUPER, V, X},
};

fn keys(heard: Vec<Heard>) -> Vec<Heard> {
    heard.into_iter().filter(|heard| matches!(heard, Heard::Key(..))).collect()
}

#[test]
fn the_window_in_use_hears_what_you_type_and_nobody_else() {
    let mut desk = Desk::new();
    let (first, second) = (desk.app(), desk.app());
    desk.open(first, "one");
    desk.open(second, "two");
    desk.forget();
    desk.keys(&[A]);
    assert_eq!(keys(desk.heard(second)), [Heard::Key(A, true), Heard::Key(A, false)]);
    assert_eq!(keys(desk.heard(first)), []);
}

#[test]
fn an_app_hears_nothing_of_our_shortcuts() {
    let mut desk = Desk::new();
    let app = desk.app();
    desk.open(app, "one");
    desk.forget();
    desk.keys(&[SUPER, V]);
    // Super itself it does hear: we can't know yet what you'll do with it.
    let about_v: Vec<_> = keys(desk.heard(app)).into_iter().filter(|heard| matches!(heard, Heard::Key(V, _))).collect();
    assert_eq!(about_v, []);
}

/// These lines are in the settings file now, under [shortcuts].
fn choose(desk: &mut Desk, shortcuts: &str) {
    let text = format!("[shortcuts]\n{shortcuts}");
    let choices = desk.oblio.world.choices().clone();
    let (new, _) = Settings::from_text(&text, &desk.oblio.settings, &Arrangement::default());
    desk.oblio.use_settings(new.unwrap().0, choices);
    desk.settle();
}

/// A new window floats and is smaller than this. Maximised, or as the only tile, it's as wide as the screen.
fn is_wide(desk: &Desk) -> bool {
    desk.place("one").width > SCREEN.0 * 9 / 10
}

#[test]
fn a_shortcut_of_yours_works_at_once_and_the_old_keys_are_for_the_app() {
    let mut desk = Desk::new();
    let app = desk.app();
    desk.open(app, "one");
    choose(&mut desk, "maximise = \"Ctrl+Shift+X\"");
    desk.forget();
    desk.keys(&[SUPER, D]);
    let hears = |desk: &mut Desk, key| keys(desk.heard(app)).contains(&Heard::Key(key, true));
    assert!(!is_wide(&desk) && hears(&mut desk, D));
    desk.keys(&[CTRL, X]);
    assert!(!is_wide(&desk) && hears(&mut desk, X));
    desk.forget();
    desk.keys(&[CTRL, SHIFT, X]);
    assert!(is_wide(&desk) && !hears(&mut desk, X));
    // One more key than it needs makes it something else.
    desk.keys(&[SUPER, CTRL, SHIFT, X]);
    assert!(is_wide(&desk));
}

#[test]
fn a_shortcut_that_cant_be_does_nothing_and_the_rest_works() {
    let mut desk = Desk::new();
    let app = desk.app();
    desk.open(app, "one");
    choose(&mut desk, "close = \"Supr+Q\"\nfill_up = \"Super+D\"\nmaximise = \"Super+D\"");
    desk.forget();
    desk.keys(&[SUPER, Q]);
    assert!(keys(desk.heard(app)).contains(&Heard::Key(Q, true)));
    // The first one has it.
    desk.keys(&[SUPER, D]);
    assert!(!is_wide(&desk));
    desk.keys(&[SUPER, V]);
    assert!(is_wide(&desk));
}

#[test]
fn the_mouse_moves_a_window_with_the_key_that_you_chose() {
    let mut desk = Desk::new();
    let app = desk.app();
    desk.open(app, "one");
    choose(&mut desk, "with_mouse = \"Ctrl\"");
    for (key, moves) in [(SUPER, 0), (CTRL, 30)] {
        let before = desk.place("one");
        let (x, y) = (before.x + before.width / 2, before.y + before.height / 2);
        desk.move_to(x, y);
        desk.key(key, true);
        desk.press(LEFT);
        desk.move_to(x + 30, y);
        desk.let_go(LEFT);
        desk.key(key, false);
        assert_eq!(desk.place("one").x - before.x, moves);
    }
}

#[test]
fn the_light_of_caps_lock_is_on_when_it_is() {
    let mut desk = Desk::new();
    let app = desk.app();
    let lights = |desk: &Desk| {
        let lights = desk.oblio.devices.lights();
        (lights.caps.unwrap_or_default(), lights.num.unwrap_or_default())
    };
    assert_eq!(lights(&desk), (false, false));
    // Without a window too.
    desk.keys(&[CAPS]);
    assert_eq!(lights(&desk), (true, false));
    desk.open(app, "one");
    desk.keys(&[NUM]);
    assert_eq!(lights(&desk), (true, true));
    // Not while you type, or use a shortcut.
    desk.keys(&[A]);
    desk.keys(&[SUPER, V]);
    assert_eq!(lights(&desk), (true, true));
    desk.keys(&[CAPS]);
    desk.keys(&[NUM]);
    assert_eq!(lights(&desk), (false, false));
}
