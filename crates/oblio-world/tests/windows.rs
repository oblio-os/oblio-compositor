mod common;
use common::*;
use oblio_world::World;

/// A world with three windows, opened in this order: 1, 2, 3.
fn three_windows() -> World {
    let mut world = World::new();
    for _ in 0..3 {
        world.open();
    }
    world
}

#[test]
fn closing_a_window_removes_only_that_one_and_its_number_is_never_used_again() {
    let mut world = three_windows();
    world.close(3);
    world.close(99);
    assert_eq!([1, 2, 3].map(|id| world.desktop_of(id)), [Some(1), Some(1), None]);
    assert_eq!(world.open(), 4);
}

#[test]
fn a_window_that_opens_is_in_front() {
    assert_eq!(three_windows().on_screen(), [3, 2, 1]);
}

#[test]
fn using_a_window_puts_it_in_front_of_every_other() {
    let mut world = three_windows();
    world.use_window(1);
    assert_eq!(world.on_screen(), [1, 3, 2]);
    world.use_window(99);
    assert_eq!(world.on_screen(), [1, 3, 2]);
}

#[test]
fn closing_goes_to_the_last_used_window_not_the_newest() {
    let mut world = three_windows();
    world.use_window(1);
    world.use_window(2);
    world.close(2);
    assert_eq!(world.front(), Some(1));
    // And one in the background changes nothing.
    world.close(3);
    assert_eq!(world.front(), Some(1));
    world.close(1);
    assert_eq!(world.front(), None);
}

#[test]
fn previous_goes_back_and_forth_between_two_windows() {
    let mut world = three_windows();
    world.use_previous();
    assert_eq!(world.front(), Some(2));
    world.use_previous();
    assert_eq!(world.front(), Some(3));
}

#[test]
fn previous_needs_another_window() {
    let mut world = World::new();
    world.use_previous();
    assert_eq!(world.front(), None);
    world.open();
    world.use_previous();
    assert_eq!(world.front(), Some(1));
}

#[test]
fn behind_a_window_that_fills_the_screen_you_see_nothing_once_it_is_drawn() {
    let mut world = world();
    for _ in 0..3 {
        open(&mut world);
    }
    world.use_window(2);
    world.maximise(2, true);
    assert_eq!(world.visible(), [2, 3, 1]);
    draw(&mut world);
    assert_eq!(world.visible(), [2]);
    // One in front of it still shows.
    world.use_window(3);
    assert_eq!(world.visible(), [3, 2]);
}

#[test]
fn a_window_that_isnt_drawn_yet_is_nowhere_on_the_screen() {
    let mut world = world();
    let behind = open(&mut world);
    let new = world.open();
    assert_eq!((world.shown(new), world.fit(new), world.window_at(500, 300)), (None, None, Some(behind)));
    draw(&mut world);
    assert_eq!(world.window_at(500, 300), Some(new));
}
