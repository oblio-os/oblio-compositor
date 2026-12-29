// When there's a new picture, and when there isn't. Each one costs battery, and one that doesn't come is a screen that's wrong.

use std::{thread, time::Duration};

use super::desk::{Desk, LEFT, SUPER, T, TWO, V};

/// How many new pictures this took.
fn pictures(desk: &mut Desk, what: impl FnOnce(&mut Desk)) -> usize {
    let before = desk.pictures;
    what(desk);
    desk.pictures - before
}

#[test]
fn without_anything_new_theres_no_picture() {
    let mut desk = Desk::new();
    let app = desk.app();
    desk.open(app, "one");
    assert_eq!(pictures(&mut desk, |desk| (0..10).for_each(|_| _ = desk.round())), 0);
}

#[test]
fn an_app_that_draws_gets_one_picture_and_one_that_you_cant_see_none() {
    let mut desk = Desk::new();
    let app = desk.app();
    let window = desk.open(app, "one");
    let size = desk.of(app).asked(window).size;
    let size = if size == (0, 0) { (300, 200) } else { size };
    let draw = |desk: &mut Desk| {
        desk.of(app).draw(window, size);
        desk.settle();
    };
    assert_eq!(pictures(&mut desk, draw), 1);
    desk.keys(&[SUPER, TWO]);
    assert_eq!(pictures(&mut desk, draw), 0);
}

#[test]
fn whatever_looks_different_gets_a_picture() {
    let mut desk = Desk::new();
    let app = desk.app();
    let window = desk.open(app, "one");
    let title = |desk: &mut Desk| {
        desk.of(app).toplevel_of(window).set_title("another".into());
        desk.settle();
    };
    assert!(pictures(&mut desk, title) > 0);
    assert!(pictures(&mut desk, |desk| desk.move_to(500, 300)) > 0);
    assert!(pictures(&mut desk, |desk| desk.keys(&[SUPER, V])) > 0);
    let accent = |desk: &mut Desk| {
        let mut settings = desk.oblio.settings.clone();
        settings.theme.accent = settings.theme.text;
        let choices = desk.oblio.world.choices().clone();
        desk.oblio.use_settings(settings, choices);
        desk.settle();
    };
    assert!(pictures(&mut desk, accent) > 0);
    // And the same again is nothing new.
    assert_eq!(pictures(&mut desk, accent), 0);
}

#[test]
fn an_app_that_asks_for_its_turn_gets_it() {
    let mut desk = Desk::new();
    let app = desk.app();
    let window = desk.open(app, "one");
    for turn in 1..=3 {
        // It drew nothing new, so without its turn it would wait forever.
        desk.of(app).ask_for_a_turn(window);
        desk.settle();
        assert_eq!(desk.of(app).turns(), turn);
    }
}

/// How much of the screen is drawn each time that this happens, from 0 to 1.
fn share(desk: &mut Desk, what: impl Fn(&mut Desk, i32)) -> f64 {
    // The first few still have something to catch up on.
    (0..4).for_each(|time| what(desk, time));
    let before = desk.nowhere().drawn;
    (4..8).for_each(|time| what(desk, time));
    (desk.nowhere().drawn - before) / 4.0
}

#[test]
fn only_whats_different_is_drawn() {
    let Some(mut desk) = Desk::with_screen() else { return };
    let app = desk.app();
    let window = desk.open(app, "one");
    desk.keys(&[SUPER, V]);
    let move_it = |desk: &mut Desk, time: i32| desk.move_to(400 + time * 5, 300);
    assert_eq!(share(&mut desk, move_it), 0.0);
    let letter = share(&mut desk, |desk, time| {
        desk.of(app).draw_some(window, (20 + time * 8, 40), (8, 16));
        desk.settle();
    });
    assert!(letter > 0.0 && letter < 0.01, "typing a letter draws {letter} of the screen");
    // It has all of the window that you use, and only its border gets another colour.
    let border = share(&mut desk, |desk, time| {
        let mut settings = desk.oblio.settings.clone();
        settings.theme.accent = [settings.theme.text, settings.theme.background][time as usize % 2];
        let choices = desk.oblio.world.choices().clone();
        desk.oblio.use_settings(settings, choices);
        desk.settle();
    });
    assert!(border < 0.25, "another colour of the border draws {border} of the screen");
    desk.draws_the_cursor();
    let mouse = share(&mut desk, move_it);
    assert!(mouse > 0.0 && mouse < 0.01, "moving the mouse draws {mouse} of the screen");
}

#[test]
fn a_cursor_that_an_app_draws_itself_moves_for_nothing_too() {
    let Some(mut desk) = Desk::with_screen() else { return };
    let app = desk.app();
    desk.open(app, "one");
    desk.move_to(500, 300);
    desk.of(app).see_through = true;
    let cursor = desk.of(app).cursor((32, 32));
    desk.settle();
    let move_it = |desk: &mut Desk, time: i32| desk.move_to(400 + time * 5, 300);
    assert_eq!(share(&mut desk, move_it), 0.0);
    // One that moves by itself.
    let other = |desk: &mut Desk, _| {
        let before = desk.pictures;
        desk.of(app).draw(cursor, (32, 32));
        desk.settle();
        assert!(desk.pictures > before);
    };
    assert_eq!(share(&mut desk, other), 0.0);
    // Too big for the card, so it's drawn.
    desk.of(app).draw(cursor, (300, 300));
    desk.settle();
    assert!(share(&mut desk, move_it) > 0.1);
}

#[test]
fn something_new_in_a_stretched_picture_is_all_there() {
    let Some(mut desk) = Desk::with_screen() else { return };
    let (late, other) = (desk.app(), desk.app());
    desk.keys(&[SUPER, T]);
    let window = desk.open(late, "late");
    desk.of(late).see_through = true;
    // It has the right half of the screen. You make it bigger, and it doesn't draw for that.
    desk.open(other, "other");
    desk.of(late).answers = false;
    desk.move_to(500, 300);
    desk.press(LEFT);
    desk.move_to(250, 300);
    // Nobody waits for it longer than this.
    thread::sleep(Duration::from_millis(160));
    desk.settle();
    let fit = desk.oblio.world.fit(desk.id("late")).unwrap();
    assert!(fit.stretch.0 > 1.3, "{fit:?}");
    for time in 0..40 {
        // The screen checks every pixel.
        desk.of(late).draw_some(window, (3 + time * 7, 3 + time * 5), (20, 20));
        desk.settle();
    }
}

/// Is the app's picture this big on the screen? We put a border and a bar around it.
fn has_size(desk: &Desk, title: &str, size: (i32, i32)) -> bool {
    let (id, world) = (desk.id(title), &desk.oblio.world);
    let shown = world.shown(id).unwrap();
    world.frame_shown(id).unwrap().around(size) == (shown.width, shown.height)
}

#[test]
fn an_app_that_shows_its_own_picture_bigger_leaves_nothing_old() {
    let Some(mut desk) = Desk::with_screen() else { return };
    let app = desk.app();
    let window = desk.open(app, "one");
    let other = desk.open(app, "behind");
    desk.of(app).close(other);
    for see_through in [false, true] {
        desk.of(app).see_through = see_through;
        let stretch = desk.of(app).stretches(window);
        // A bit bigger, a lot smaller, and only a part of it, that starts in the middle of a pixel.
        for (size, part) in [((331, 217), None), ((90, 61), None), ((300, 200), Some((10.5, 20.25, 100.0, 90.0)))] {
            stretch.set_destination(size.0, size.1);
            if let Some((x, y, width, height)) = part {
                stretch.set_source(x, y, width, height);
            }
            desk.of(app).draw(window, (300, 200));
            desk.settle();
            assert!(has_size(&desk, "one", size));
            for time in 0..20 {
                // The screen checks every pixel.
                let (width, height) = desk.of(app).drawn(window);
                desk.of(app).draw_some(window, (time * 7 % (width - 20), time * 5 % (height - 20)), (20, 20));
                desk.settle();
            }
        }
        stretch.destroy();
        desk.of(app).draw(window, (300, 200));
        desk.settle();
    }
}

#[test]
fn one_pixel_can_be_a_whole_window() {
    let Some(mut desk) = Desk::with_screen() else { return };
    let app = desk.app();
    let window = desk.open(app, "one");
    desk.of(app).stretches(window).set_destination(400, 300);
    for _ in 0..3 {
        desk.of(app).draw(window, (1, 1));
        desk.settle();
        assert!(has_size(&desk, "one", (400, 300)));
    }
}

#[test]
fn what_looks_the_same_isnt_drawn_again() {
    let Some(mut desk) = Desk::with_screen() else { return };
    let app = desk.app();
    let window = desk.open(app, "one");
    desk.of(app).draw_some(window, (5, 5), (50, 50));
    desk.settle();
    // There's a change that the other pictures of the card don't have yet. That's no reason to draw it on them.
    let before = desk.nowhere().drawn;
    for _ in 0..10 {
        desk.of(app).ask(window);
        desk.settle();
    }
    assert_eq!(desk.nowhere().drawn, before);
}
