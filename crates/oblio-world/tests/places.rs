use oblio_world::{Edges, Frame, Place, World};

/// The screen is 1000 x 600 in these.
fn a_window_on_a_screen() -> (World, u64) {
    let mut world = World::new();
    world.arrange((1000, 600), &[]);
    let id = world.open(String::from("files"));
    (world, id)
}

#[test]
fn a_new_window_is_centred_and_the_next_one_is_lower_and_to_the_right() {
    let (mut world, first) = a_window_on_a_screen();
    let second = world.open(String::from("browser"));
    assert_eq!(world.place(first), Some(Place { x: 200, y: 105, width: 600, height: 390 }));
    assert_eq!(world.place(second), Some(Place { x: 230, y: 135, width: 600, height: 390 }));
}

#[test]
fn a_window_cant_be_dragged_out_of_reach() {
    let (mut world, id) = a_window_on_a_screen();
    for (to, shown) in [((-9000, -9000), (-500, 0)), ((9000, 9000), (900, 560))] {
        world.move_window(id, to.0, to.1);
        let place = world.place(id).unwrap();
        assert_eq!((place.x, place.y), shown);
    }
}

#[test]
fn a_smaller_screen_doesnt_lose_a_windows_real_place() {
    let (mut world, id) = a_window_on_a_screen();
    world.move_window(id, 800, 500);
    let before = world.place(id);
    world.arrange((500, 300), &[]);
    assert_eq!(world.place(id).map(|place| (place.x, place.y)), Some((400, 260)));
    world.arrange((1000, 600), &[]);
    assert_eq!(world.place(id), before);
}

const LEFT_TOP: Edges = Edges { left: true, right: false, top: true, bottom: false };
const RIGHT_BOTTOM: Edges = Edges { left: false, right: true, top: false, bottom: true };

#[test]
fn pulling_a_corner_never_moves_the_opposite_one() {
    let from = Place { x: 200, y: 105, width: 600, height: 390 };
    for by in [(-50, -20), (50, 20), (-9000, -9000), (9000, 9000)] {
        let (mut world, id) = a_window_on_a_screen();
        world.resize_window(id, from, LEFT_TOP, by, (160, 100));
        let place = world.place(id).unwrap();
        assert_eq!((place.x + place.width, place.y + place.height), (800, 495), "left top by {by:?}");

        world.resize_window(id, from, RIGHT_BOTTOM, by, (160, 100));
        let place = world.place(id).unwrap();
        assert_eq!((place.x, place.y), (200, 105), "right bottom by {by:?}");
    }
}

#[test]
fn a_window_stops_shrinking_at_its_smallest_size() {
    let (mut world, id) = a_window_on_a_screen();
    let from = world.place(id).unwrap();
    world.resize_window(id, from, LEFT_TOP, (9000, 9000), (160, 100));
    assert_eq!(world.place(id), Some(Place { x: 640, y: 395, width: 160, height: 100 }));
}

#[test]
fn an_app_that_takes_another_size_keeps_the_opposite_corner_still() {
    let (mut world, id) = a_window_on_a_screen();
    let from = world.place(id).unwrap();
    world.resize_window(id, from, LEFT_TOP, (-100, -50), (160, 100));
    // We asked for 700 x 440. The app rounds it down.
    assert_eq!(world.shown(id, Frame::default(), (693, 432)), Some(Place { x: 107, y: 63, width: 693, height: 432 }));
}

#[test]
fn a_window_half_off_the_screen_can_be_pulled_without_jumping() {
    let (mut world, id) = a_window_on_a_screen();
    world.move_window(id, 850, 500);
    let from = world.place(id).unwrap();
    world.resize_window(id, from, LEFT_TOP, (400, 400), (160, 100));
    let place = world.place(id).unwrap();
    assert_eq!((place.x + place.width, place.y + place.height), (from.x + from.width, from.y + from.height));
}

#[test]
fn an_edge_can_be_grabbed_from_both_sides_and_a_corner_from_near_it() {
    let place = Place { x: 200, y: 100, width: 600, height: 400 };
    let left = Edges { left: true, ..Edges::default() };
    let right = Edges { right: true, ..Edges::default() };
    for (x, y, edges) in [
        (190, 300, Some(left)),
        (211, 300, Some(left)),
        (809, 300, Some(right)),
        (788, 300, Some(right)),
        (195, 110, Some(LEFT_TOP)),
        (215, 95, Some(LEFT_TOP)),
        (805, 505, Some(RIGHT_BOTTOM)),
        (500, 300, None),
        (212, 300, None),
        (189, 300, None),
    ] {
        assert_eq!(place.edges_at(x, y, 12, 10), edges, "at {x}, {y}");
    }
}

#[test]
fn from_anywhere_on_a_window_you_pull_a_corner_only_near_a_corner() {
    let place = Place { x: 0, y: 0, width: 900, height: 600 };
    let none = Edges::default();
    for (x, y, edges) in [
        (100, 100, LEFT_TOP),
        (800, 500, RIGHT_BOTTOM),
        (100, 300, Edges { left: true, ..none }),
        (800, 300, Edges { right: true, ..none }),
        (450, 100, Edges { top: true, ..none }),
        (450, 500, Edges { bottom: true, ..none }),
        (450, 310, Edges { bottom: true, ..none }),
    ] {
        assert_eq!(place.nearest_edges(x, y), edges, "at {x}, {y}");
    }
}
