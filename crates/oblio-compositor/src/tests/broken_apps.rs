// Whatever one app does, the desktop goes on, and so do the others.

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
}
