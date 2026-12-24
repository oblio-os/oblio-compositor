mod common;
use common::open_undrawn;
use oblio_world::{DesktopNumber, World};

/// Desktop 1 has windows 1 and 2, desktop 2 has window 3. Desktop 2 is on screen.
fn two_desktops() -> World {
    let mut world = World::new();
    open_undrawn(&mut world, (0.0, 0.0));
    open_undrawn(&mut world, (0.0, 0.0));
    world.go_to(DesktopNumber(2));
    open_undrawn(&mut world, (0.0, 0.0));
    world
}

#[test]
fn a_window_opens_on_the_desktop_on_screen() {
    let world = two_desktops();
    assert_eq!(world.desktop_of(1), Some(DesktopNumber(1)));
    assert_eq!(world.desktop_of(3), Some(DesktopNumber(2)));
}

#[test]
fn each_desktop_remembers_which_window_was_used_last() {
    let mut world = two_desktops();
    world.go_to(DesktopNumber(1));
    world.use_window(1);
    world.go_to(DesktopNumber(2));
    assert_eq!(world.last_used(), Some(3));
    world.go_to(DesktopNumber(1));
    assert_eq!(world.last_used(), Some(1));
}

#[test]
fn on_an_empty_desktop_no_window_is_in_front() {
    let mut world = two_desktops();
    world.go_to(DesktopNumber(3));
    assert_eq!(world.last_used(), None);
}

#[test]
fn closing_the_last_window_of_a_desktop_stays_on_that_desktop() {
    let mut world = two_desktops();
    world.close(3);
    assert_eq!(world.desktop(), DesktopNumber(2));
    assert_eq!(world.last_used(), None);
}

#[test]
fn using_a_window_on_another_desktop_goes_there() {
    let mut world = two_desktops();
    world.use_window(1);
    assert_eq!(world.desktop(), DesktopNumber(1));
    assert_eq!(world.desktop_of(1), Some(DesktopNumber(1)));
    assert_eq!(world.last_used(), Some(1));
}

#[test]
fn previous_stays_on_this_desktop() {
    let mut world = two_desktops();
    world.use_previous();
    assert_eq!((world.desktop(), world.last_used()), (DesktopNumber(2), Some(3)));
    world.go_to(DesktopNumber(3));
    world.use_previous();
    assert_eq!((world.desktop(), world.last_used()), (DesktopNumber(3), None));
}

#[test]
fn only_windows_on_this_desktop_are_on_screen_the_used_one_first() {
    let mut world = two_desktops();
    assert_eq!(world.on_screen(), [3]);
    world.go_to(DesktopNumber(1));
    world.use_window(1);
    assert_eq!(world.on_screen(), [1, 2]);
}
