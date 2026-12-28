// What's written down for after a crash.

use std::fs;

use super::desk::{A, Desk, LEFT, SHIFT, SUPER, T, V};
use crate::app::inside::logs::{as_text, play};

/// What was written down is enough to end up with the same windows in the same places.
pub fn happens_again(desk: &Desk) {
    assert_eq!(as_text(&play(&desk.log(), |_, _| {})), as_text(&desk.oblio.world));
}

#[test]
fn it_never_has_what_you_type_or_what_a_window_is_called() {
    let mut desk = Desk::new();
    let app = desk.app();
    let window = desk.open(app, "my secret letter");
    desk.of(app).toplevel_of(window).set_app_id("secret-app".into());
    desk.settle();
    desk.keys(&[SUPER, V]);
    let before = fs::read_to_string(desk.log()).unwrap();
    for keys in [&[A][..], &[SHIFT, T], &[A]] {
        desk.keys(keys);
    }
    let after = fs::read_to_string(desk.log()).unwrap();
    assert_eq!(after, before);
    assert!(before.contains("SwitchTiled"), "{before}");
    assert!(!before.contains("secret"), "{before}");
}

#[test]
fn after_a_restart_you_still_have_the_one_from_before() {
    let mut desk = Desk::new();
    let app = desk.app();
    desk.open(app, "one");
    let (press, before) = (desk.seen()[0].1.middle(), as_text(&desk.oblio.world));
    let old = fs::read_to_string(desk.log()).unwrap();
    let mut desk = desk.restart();
    desk.open(0, "one");
    desk.move_to(press.0, press.1);
    desk.press(LEFT);
    let kept = desk.log().with_added_extension("1");
    assert_eq!(fs::read_to_string(&kept).unwrap(), old);
    assert_eq!(as_text(&play(&kept, |_, _| {})), before);
    happens_again(&desk);
}
