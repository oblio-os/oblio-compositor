// Apps that draw on the graphics card.

use std::{
    os::fd::OwnedFd,
    time::{Duration, Instant},
};

use super::{
    app::Heard,
    desk::{Desk, SUPER, V},
};

/// The card has drawn it now.
fn finish(desk: &mut Desk, card: &OwnedFd) {
    rustix::io::write(card, b"!").unwrap();
    desk.settle();
}

/// How wide the picture is that you see of this window.
fn width(desk: &Desk, title: &str) -> i32 {
    let window = desk.oblio.windows.get(desk.id(title)).unwrap();
    window.drawn().unwrap().size.0
}

#[test]
fn you_see_a_picture_when_the_card_is_done_with_it() {
    let mut desk = Desk::new();
    let app = desk.app();
    let window = desk.open(app, "one");
    let before = (width(&desk, "one"), desk.pictures);
    let card = desk.of(app).draw_on_card(window, (320, 240));
    desk.settle();
    // Nothing changes until then, and nothing is drawn for it.
    assert_eq!((width(&desk, "one"), desk.pictures), before);
    finish(&mut desk, &card);
    assert!(width(&desk, "one") == 320 && desk.pictures > before.1);
}

#[test]
fn nobody_else_waits_for_a_slow_card() {
    let mut desk = Desk::new();
    let (slow, good) = (desk.app(), desk.app());
    let (one, two) = (desk.open(slow, "slow"), desk.open(good, "good"));
    let _card = desk.of(slow).draw_on_card(one, (320, 240));
    desk.settle();
    desk.of(good).draw(two, (333, 222));
    desk.settle();
    assert_eq!(width(&desk, "good"), 333);
    assert_ne!(width(&desk, "slow"), 320);
}

#[test]
fn pictures_of_one_window_come_in_the_right_order() {
    let mut desk = Desk::new();
    let app = desk.app();
    let window = desk.open(app, "one");
    let before = width(&desk, "one");
    let first = desk.of(app).draw_on_card(window, (310, 240));
    let second = desk.of(app).draw_on_card(window, (320, 240));
    desk.settle();
    // The second one is done first. It still comes after the other.
    finish(&mut desk, &second);
    assert_eq!(width(&desk, "one"), before);
    finish(&mut desk, &first);
    assert_eq!(width(&desk, "one"), 320);
}

#[test]
fn a_window_keeps_its_look_until_the_card_has_drawn_the_new_one() {
    let mut desk = Desk::new();
    let app = desk.app();
    let window = desk.open(app, "one");
    let before = desk.place("one");
    desk.of(app).answers = false;
    desk.of(app).toplevel_of(window).set_maximized();
    desk.settle();
    let card = desk.of(app).answer_on_card(window);
    desk.settle();
    assert_eq!(desk.place("one"), before);
    finish(&mut desk, &card);
    assert!(desk.place("one").width > before.width);
}

#[test]
fn tiles_change_together_when_the_card_is_done_with_all_of_them() {
    let mut desk = Desk::new();
    let (slow, good) = (desk.app(), desk.app());
    let one = desk.open(slow, "one");
    desk.keys(&[SUPER, V]);
    desk.open(good, "two");
    let before = desk.place("one");
    let start = Instant::now();
    // The second one becomes a tile too, so the first has to make room.
    desk.of(slow).answers = false;
    desk.keys(&[SUPER, V]);
    let card = desk.of(slow).answer_on_card(one);
    desk.settle();
    // Nobody waits longer than this for a slow app, also not on a computer that's too busy for this test.
    assert!(desk.place("one") == before || start.elapsed() > Duration::from_millis(150));
    finish(&mut desk, &card);
    assert!(desk.place("one").width < before.width);
    assert_eq!(width(&desk, "one"), desk.of(slow).asked(one).size.0);
}

#[test]
fn a_window_that_closes_while_the_card_draws_is_no_problem() {
    let mut desk = Desk::new();
    let (app, other) = (desk.app(), desk.app());
    let window = desk.open(app, "one");
    let card = desk.of(app).draw_on_card(window, (320, 240));
    desk.settle();
    desk.of(app).close(window);
    desk.settle();
    finish(&mut desk, &card);
    assert!(desk.titles().is_empty() && !desk.of(app).cut_off);
    // And the same for an app that's gone altogether.
    let window = desk.open(other, "two");
    let card = desk.of(other).draw_on_card(window, (320, 240));
    desk.settle();
    desk.crash(other);
    let _ = rustix::io::write(&card, b"!");
    desk.settle();
    assert!(desk.titles().is_empty());
}

#[test]
fn an_app_hears_whether_the_card_can_read_its_picture() {
    let mut desk = Desk::new();
    let app = desk.app();
    for reads in [true, false] {
        desk.card_reads = reads;
        desk.forget();
        desk.of(app).ask_card((320, 240));
        desk.settle();
        assert_eq!(desk.heard(app), [Heard::CanRead(reads)]);
    }
    assert!(!desk.of(app).cut_off);
}

#[test]
fn sizes_that_make_no_sense_only_end_the_app_that_sends_them() {
    let mut desk = Desk::new();
    let good = desk.app();
    desk.open(good, "good");
    for size in [(-5, 10), (0, 0), (10, -5), (i32::MIN, i32::MIN), (-1, 0)] {
        let bad = desk.app();
        desk.of(bad).ask_card(size);
        desk.settle();
        assert!(desk.of(bad).cut_off, "{size:?}");
    }
    assert!(!desk.of(good).cut_off);
}

#[test]
fn an_app_that_doesnt_ask_first_is_the_only_one_with_a_problem() {
    let mut desk = Desk::new();
    let (good, bad) = (desk.app(), desk.app());
    let other = desk.open(good, "good");
    let window = desk.open(bad, "bad");
    desk.card_reads = false;
    let _card = desk.of(bad).draw_on_card(window, (320, 240));
    desk.settle();
    assert!(desk.of(bad).cut_off && !desk.of(good).cut_off);
    // Nobody listens to it any more, so it ends. What it had goes with it.
    desk.crash(bad);
    desk.of(good).draw(other, (320, 240));
    desk.settle();
    assert!(!desk.of(good).cut_off);
    assert_eq!(desk.titles(), ["good"]);
}
