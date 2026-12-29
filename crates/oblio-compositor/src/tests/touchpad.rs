// Your fingers on the touchpad.

use super::{
    app::Heard,
    desk::{Desk, LEFT, ONE, SUPER},
    hand::{Gesture, Step},
};

const END: Step = Step::End { cancelled: false };

fn go(right: f64, down: f64) -> Step {
    Step::Go((right, down), 1.0)
}

/// What an app heard about fingers.
fn fingers(desk: &mut Desk, app: usize) -> Vec<Heard> {
    let about = |heard: &Heard| {
        matches!(heard, Heard::Fingers(..) | Heard::Apart(_) | Heard::Went(..) | Heard::FingersGone(..))
    };
    desk.heard(app).into_iter().filter(about).collect()
}

/// Two apps with a window each, and the mouse on the second one.
fn desk() -> (Desk, usize, usize) {
    let mut desk = Desk::new();
    let (one, two) = (desk.app(), desk.app());
    desk.open(one, "one");
    desk.open(two, "two");
    let (x, y) = desk.place("two").middle();
    desk.move_to(x, y);
    desk.forget();
    (desk, one, two)
}

#[test]
fn the_app_under_the_mouse_hears_a_pinch() {
    let (mut desk, one, two) = desk();
    for step in [Step::Begin(2), Step::Go((0.0, 0.0), 1.5), Step::Go((0.0, 0.0), 0.5), END] {
        desk.fingers(Gesture::Pinch, step);
    }
    let all = [Heard::Fingers("pinch", 2), Heard::Apart(150), Heard::Apart(50), Heard::FingersGone("pinch", true)];
    assert_eq!(fingers(&mut desk, two), all);
    assert_eq!(fingers(&mut desk, one), []);
}

#[test]
fn it_hears_when_you_changed_your_mind() {
    let (mut desk, _, two) = desk();
    for gesture in [Gesture::Hold, Gesture::Pinch, Gesture::Swipe] {
        desk.fingers(gesture, Step::Begin(4));
        desk.fingers(gesture, Step::End { cancelled: true });
    }
    let all = ["hold", "pinch", "swipe"].map(|what| [Heard::Fingers(what, 4), Heard::FingersGone(what, false)]);
    assert_eq!(fingers(&mut desk, two), all.concat());
}

#[test]
fn a_swipe_with_three_fingers_is_ours_and_with_four_it_is_the_apps() {
    let (mut desk, _, two) = desk();
    for step in [Step::Begin(3), go(-50.0, 0.0), go(-50.0, 0.0), go(-50.0, 0.0), END] {
        desk.fingers(Gesture::Swipe, step);
    }
    assert_eq!(desk.titles(), Vec::<String>::new(), "it's the next desktop");
    desk.keys(&[SUPER, ONE]);
    assert_eq!(fingers(&mut desk, two), []);
    for step in [Step::Begin(4), go(-90.0, 7.0), END] {
        desk.fingers(Gesture::Swipe, step);
    }
    assert_eq!(desk.titles().len(), 2, "we do nothing with it");
    let all = [Heard::Fingers("swipe", 4), Heard::Went(-90, 7), Heard::FingersGone("swipe", true)];
    assert_eq!(fingers(&mut desk, two), all);
}

/// When its window goes away under your fingers, the app isn't left waiting, and the next one doesn't get half of it.
#[test]
fn a_pinch_ends_where_it_began() {
    let (mut desk, one, two) = desk();
    desk.fingers(Gesture::Pinch, Step::Begin(2));
    desk.fingers(Gesture::Pinch, Step::Go((0.0, 0.0), 1.5));
    desk.of(two).close(0);
    desk.settle();
    let (x, y) = desk.place("one").middle();
    desk.move_to(x, y);
    desk.fingers(Gesture::Pinch, Step::Go((0.0, 0.0), 2.0));
    desk.fingers(Gesture::Pinch, END);
    assert_eq!(fingers(&mut desk, one), []);
    // Another window under the mouse, while the first one is still there.
    desk.open(two, "three");
    let (x, y) = desk.place("three").middle();
    desk.move_to(x, y);
    desk.forget();
    desk.fingers(Gesture::Pinch, Step::Begin(2));
    desk.keys(&[SUPER, super::desk::TWO]);
    desk.fingers(Gesture::Pinch, Step::Go((0.0, 0.0), 2.0));
    desk.fingers(Gesture::Pinch, END);
    assert_eq!(fingers(&mut desk, two), [Heard::Fingers("pinch", 2), Heard::FingersGone("pinch", false)]);
}

#[test]
fn nobody_hears_it_on_something_of_ours() {
    let (mut desk, one, two) = desk();
    // On the empty desktop.
    desk.move_to(1, 1);
    desk.fingers(Gesture::Pinch, Step::Begin(2));
    desk.fingers(Gesture::Pinch, END);
    // While you move a window.
    let (x, y) = desk.place("two").middle();
    desk.move_to(x, y);
    desk.key(SUPER, true);
    desk.press(LEFT);
    for gesture in [Gesture::Hold, Gesture::Pinch, Gesture::Swipe] {
        desk.fingers(gesture, Step::Begin(4));
        desk.fingers(gesture, END);
    }
    desk.let_go(LEFT);
    desk.key(SUPER, false);
    assert_eq!([fingers(&mut desk, one), fingers(&mut desk, two)], [[], []]);
}

/// A restart in the middle of it, or a touchpad that says something odd.
#[test]
fn half_a_gesture_does_nothing() {
    let (mut desk, _, two) = desk();
    for step in [go(-500.0, 0.0), END, END] {
        desk.fingers(Gesture::Swipe, step);
        desk.fingers(Gesture::Pinch, step);
    }
    desk.fingers(Gesture::Hold, END);
    assert_eq!(fingers(&mut desk, two), []);
    assert_eq!(desk.titles().len(), 2);
}
