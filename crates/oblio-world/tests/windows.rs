use oblio_world::{Edges, Place, Window, World};

#[test]
fn a_window_knows_its_number_and_its_app() {
    let window = Window {
        id: 1,
        app: String::from("files"),
        draws_its_own_bar: false,
        drawn: false,
        desktop: 1,
        place: Place { x: 0, y: 0, width: 100, height: 100 },
        pulled: Edges::default(),
        maximised: false,
        fullscreen: false,
    };
    assert_eq!(window.id, 1);
    assert_eq!(window.app, "files");
}

#[test]
fn opening_a_window_puts_it_in_the_world() {
    let mut world = World::new();
    world.open(String::from("files"));
    assert_eq!(world.windows.len(), 1);
    assert_eq!(world.windows[0].app, "files");
}

#[test]
fn two_windows_of_one_app_get_different_numbers() {
    let mut world = World::new();
    let first = world.open(String::from("terminal"));
    let second = world.open(String::from("terminal"));
    assert_eq!(first, 1);
    assert_eq!(second, 2);
    assert_eq!(world.windows[0].id, first);
    assert_eq!(world.windows[1].id, second);
}

#[test]
fn closing_a_window_removes_only_that_one() {
    let mut world = World::new();
    let first = world.open(String::from("terminal"));
    let second = world.open(String::from("terminal"));
    world.close(first);
    assert_eq!(world.windows.len(), 1);
    assert_eq!(world.windows[0].id, second);
}

#[test]
fn closing_a_number_that_isnt_open_does_nothing() {
    let mut world = World::new();
    world.open(String::from("files"));
    world.close(99);
    assert_eq!(world.windows.len(), 1);
}

#[test]
fn a_closed_windows_number_is_never_used_again() {
    let mut world = World::new();
    let first = world.open(String::from("files"));
    world.close(first);
    let second = world.open(String::from("files"));
    assert_ne!(first, second);
}

/// A world with three windows, opened in this order: 1, 2, 3.
fn three_windows() -> World {
    let mut world = World::new();
    world.open(String::from("files"));
    world.open(String::from("browser"));
    world.open(String::from("terminal"));
    world
}

#[test]
fn a_window_that_opens_gets_the_keyboard() {
    let world = three_windows();
    assert_eq!(world.keyboard(), Some(3));
}

#[test]
fn using_a_window_puts_it_in_front_of_every_other() {
    let mut world = three_windows();
    world.use_window(1);
    assert_eq!(world.keyboard(), Some(1));
    assert_eq!(world.recent, [2, 3, 1]);
}

#[test]
fn using_a_number_that_isnt_open_does_nothing() {
    let mut world = three_windows();
    world.use_window(99);
    assert_eq!(world.recent, [1, 2, 3]);
}

#[test]
fn closing_goes_to_the_last_used_window_not_the_newest() {
    let mut world = three_windows();
    world.use_window(1);
    world.use_window(2);
    world.close(2);
    assert_eq!(world.keyboard(), Some(1));
}

#[test]
fn closing_a_window_in_the_background_keeps_the_keyboard_where_it_is() {
    let mut world = three_windows();
    world.close(1);
    assert_eq!(world.keyboard(), Some(3));
}

#[test]
fn previous_goes_back_and_forth_between_two_windows() {
    let mut world = three_windows();
    world.use_previous();
    assert_eq!(world.keyboard(), Some(2));
    world.use_previous();
    assert_eq!(world.keyboard(), Some(3));
}

#[test]
fn previous_needs_another_window() {
    let mut world = World::new();
    world.use_previous();
    assert_eq!(world.keyboard(), None);
    world.open(String::from("files"));
    world.use_previous();
    assert_eq!(world.keyboard(), Some(1));
}

#[test]
fn with_no_windows_no_window_has_the_keyboard() {
    let mut world = World::new();
    let only = world.open(String::from("files"));
    world.close(only);
    assert_eq!(world.keyboard(), None);
}
