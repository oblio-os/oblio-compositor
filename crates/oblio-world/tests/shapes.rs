mod common;
use common::{draw, open};
use oblio_world::{DesktopNumber, Grip, Place, Shape, World};

const SCREEN: Place = Place { x: 0, y: 0, width: 1280, height: 800 };

/// Windows 1, 2 and 3 on desktop 1. Window 3 is in use.
fn three_windows() -> World {
    let mut world = World::new();
    for _ in 0..3 {
        open(&mut world);
    }
    world
}

#[test]
fn minimising_goes_to_the_window_used_before() {
    let mut world = three_windows();
    world.minimise(3);
    assert_eq!((world.last_used(), world.on_screen()), (Some(2), vec![2, 1]));
    world.use_previous();
    assert_eq!(world.last_used(), Some(1));
}

#[test]
fn the_last_minimised_window_comes_back_first_on_its_own_desktop() {
    let mut world = three_windows();
    let place = world.place(1);
    world.minimise(1);
    world.minimise(3);
    world.minimise(2);
    assert_eq!(world.last_used(), None);

    // A window that closed while it was away isn't waited for.
    world.close(2);
    world.go_to(DesktopNumber(5));
    world.bring_back_last();
    assert_eq!((world.desktop(), world.last_used()), (DesktopNumber(1), Some(3)));
    world.bring_back_last();
    assert_eq!((world.last_used(), world.place(1)), (Some(1), place));
    world.bring_back_last();
    assert_eq!(world.on_screen(), [1, 3]);
}

#[test]
fn after_fullscreen_a_window_is_maximised_again_and_then_back_at_its_place() {
    let mut world = three_windows();
    let place = world.place(3);
    world.maximise(3, true);
    world.fullscreen(3, true);
    assert_eq!((world.shape(3), world.place(3)), (Shape::Fullscreen, Some(SCREEN)));

    // Also when it was minimised in between.
    world.minimise(3);
    world.bring_back_last();
    assert_eq!(world.shape(3), Shape::Fullscreen);

    world.fullscreen(3, false);
    assert_eq!((world.shape(3), world.place(3)), (Shape::Maximised, Some(SCREEN.inside(world.sizes.outer_gap))));
    world.maximise(3, false);
    assert_eq!((world.shape(3), world.place(3)), (Shape::Normal, place));
}

#[test]
fn from_fullscreen_you_see_what_you_asked_for() {
    let mut world = three_windows();
    world.switch_fullscreen(3);
    world.switch_maximised(3);
    assert_eq!(world.shape(3), Shape::Maximised);
    world.switch_maximised(3);
    assert_eq!(world.shape(3), Shape::Normal);
}

#[test]
fn a_maximised_window_comes_loose_right_under_the_mouse() {
    // At the far left, in the middle, and at the far right of its title bar.
    for mouse in [(25.0, 22.0), (640.0, 22.0), (1255.0, 22.0)] {
        let mut world = three_windows();
        let before = world.place(3).unwrap();
        world.maximise(3, true);
        draw(&mut world);
        // From a click, or from holding it a bit unsteady, nothing happens.
        let grip = world.grab(3, mouse).unwrap();
        let grip = world.drag(grip, (mouse.0 + 3.0, mouse.1 + 3.0)).unwrap();
        assert_eq!(world.shape(3), Shape::Maximised);

        let mouse = (mouse.0, mouse.1 + 8.0);
        let Some(Grip::Window { id: 3, spot, .. }) = world.drag(grip, mouse) else { panic!("not in your hand") };
        let place = world.place(3).unwrap();
        assert_eq!((world.shape(3), place.width, place.height), (Shape::Normal, before.width, before.height));
        assert!(place.contains(mouse.0 as i32, mouse.1 as i32), "{place:?} at {mouse:?}");
        assert!((f64::from(place.x) + spot.0 - mouse.0).abs() <= 0.5, "{place:?} at {mouse:?}");
        assert!(spot.1 <= mouse.1 - 20.0);
    }
}

#[test]
fn a_fullscreen_window_cant_be_grabbed() {
    let mut world = three_windows();
    world.fullscreen(3, true);
    draw(&mut world);
    assert_eq!(world.grab(3, (5.0, 5.0)), None);
    assert_eq!(world.grab_nearest_edges(3, (5.0, 5.0)), None);
}
