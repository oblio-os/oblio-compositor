// Whatever one app does, the desktop goes on, and so do the others.

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

use super::{
    app::Heard,
    desk::{A, Desk},
};

#[test]
fn an_app_that_hangs_isnt_cut_off_when_the_mouse_moves_over_it() {
    let mut desk = Desk::new();
    let app = desk.app();
    let window = desk.open(app, "stuck");
    let place = desk.place("stuck");
    desk.of(app).awake = false;
    for step in 0..1000 {
        desk.move_to(place.x + 50 + step % 100, place.y + 100);
    }
    desk.of(app).awake = true;
    desk.settle();
    // It goes on where it was.
    desk.of(app).draw(window, (320, 240));
    desk.settle();
    assert!(!desk.of(app).cut_off);
    assert_eq!(desk.titles(), ["stuck"]);
}

/// Reading it to the end would take forever, and until then nobody else gets a turn and nothing's drawn.
#[test]
fn an_app_that_never_stops_talking_only_gets_its_turn() {
    let mut desk = Desk::new();
    let (loud, good) = (desk.app(), desk.app());
    let (talks, window) = (desk.open(loud, "loud"), desk.open(good, "good"));
    let enough = Arc::new(AtomicBool::new(false));
    let talking = desk.of(loud).never_stops(talks, &enough);
    // When someone listens to the end after all, the test has to end too.
    let stop = enough.clone();
    thread::spawn(move || {
        thread::sleep(Duration::from_secs(10));
        stop.store(true, Ordering::Relaxed);
    });
    for number in 0..20 {
        desk.of(good).toplevel_of(window).set_title(format!("{number}"));
        desk.of(good).turn();
        // One round can end before it gets to this app, but never more than a few.
        let heard = (0..5).any(|_| {
            desk.round();
            desk.titles().contains(&format!("{number}"))
        });
        assert!(heard && !enough.load(Ordering::Relaxed), "nobody listens to the others");
    }
    enough.store(true, Ordering::Relaxed);
    talking.join().unwrap();
    desk.settle();
    assert!(!desk.of(good).cut_off);
}

/// You don't see it, and it never says that it's ready. That's no reason to look at it again and again.
#[test]
fn a_hidden_app_that_never_answers_leaves_us_in_peace() {
    let mut desk = Desk::new();
    let (stuck, good) = (desk.app(), desk.app());
    let behind = desk.open(stuck, "stuck");
    desk.of(stuck).awake = false;
    // The new tile takes room from it, and it doesn't hear that.
    let window = desk.open(good, "good");
    desk.of(good).toplevel_of(window).set_fullscreen(None);
    desk.settle();
    assert_eq!(desk.titles()[0], "good");
    (0..20).for_each(|_| assert!(!desk.round(), "it's looked at again and again"));
    // When it wakes up, it still hears how it should be.
    desk.of(stuck).awake = true;
    desk.of(good).close(window);
    desk.settle();
    assert_eq!((desk.titles(), desk.of(stuck).unanswered(behind)), (vec!["stuck".into()], 0));
}

/// It draws all the time without asking for its turn, behind something else.
#[test]
fn a_hidden_app_that_keeps_drawing_gets_no_pictures() {
    let mut desk = Desk::new();
    let (busy, good) = (desk.app(), desk.app());
    let behind = desk.open(busy, "busy");
    let window = desk.open(good, "good");
    desk.of(good).toplevel_of(window).set_fullscreen(None);
    desk.settle();
    let before = desk.pictures;
    for _ in 0..20 {
        let size = desk.of(busy).drawn(behind);
        desk.of(busy).draw(behind, size);
        desk.settle();
    }
    assert_eq!(desk.pictures, before);
}

#[test]
fn a_popup_that_belongs_to_itself_ends_only_its_own_app() {
    let mut desk = Desk::new();
    let (good, bad) = (desk.app(), desk.app());
    desk.open(good, "good");
    desk.of(bad).popup(|itself| itself, false);
    desk.settle();
    assert!(desk.of(bad).cut_off);
    desk.forget();
    desk.keys(&[A]);
    assert!(desk.heard(good).contains(&Heard::Key(A, true)));
}

#[test]
fn two_popups_that_belong_to_each_other_are_no_problem_either() {
    let mut desk = Desk::new();
    let (good, bad) = (desk.app(), desk.app());
    desk.open(good, "good");
    // The first one belongs to the second, which isn't there yet.
    desk.of(bad).popups_in_a_circle();
    desk.settle();
    assert!(desk.of(bad).cut_off);
    desk.forget();
    desk.keys(&[A]);
    assert!(desk.heard(good).contains(&Heard::Key(A, true)));
}

#[test]
fn numbers_that_make_no_sense_are_no_problem() {
    let mut desk = Desk::new();
    let app = desk.app();
    desk.of(app).window_that("odd", |_, window| {
        window.set_min_size(i32::MAX, i32::MAX);
        window.set_max_size(i32::MAX, i32::MAX);
    });
    desk.settle();
    assert_eq!(desk.titles(), ["odd"]);
    // One pixel, as big as numbers go. It's drawn too, when the tests can.
    let Some(mut desk) = Desk::with_screen() else { return };
    let app = desk.app();
    let (window, good) = (desk.open(app, "odd"), desk.open(app, "good"));
    desk.of(app).stretches(window).set_destination(i32::MAX, i32::MAX);
    desk.of(app).draw(window, (1, 1));
    desk.settle();
    desk.of(app).draw(good, (200, 100));
    desk.settle();
    assert_eq!(desk.titles().len(), 2);
    assert!(!desk.of(app).cut_off);
}
