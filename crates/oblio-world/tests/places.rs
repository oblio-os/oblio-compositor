mod common;
use common::*;
use oblio_world::{Deal, Drawn, Edges, Fit, Frame, Place, Shape, World};

fn a_window_on_a_screen() -> (World, u64) {
    let mut world = world();
    let id = open(&mut world);
    (world, id)
}

#[test]
fn with_the_mouse_in_the_middle_a_window_is_too_and_the_next_one_is_a_step_further() {
    let (mut world, first) = a_window_on_a_screen();
    let second = open(&mut world);
    assert_eq!((world.place(first), world.place(second)), (place(200, 105, 600, 390), place(230, 135, 600, 390)));
}

#[test]
fn a_new_window_comes_where_the_mouse_is_but_stays_inside() {
    let mut world = world();
    for (mouse, there) in [((350.0, 250.0), (50, 55)), ((0.0, 0.0), (0, 0)), (LOW_RIGHT, (400, 210))] {
        let id = open_at(&mut world, mouse);
        assert_eq!(world.shown(id), place(there.0, there.1, 600, 390));
    }
    // With the mouse still there, the next ones are a step further to where there's room.
    let next = [1, 2].map(|_| open_at(&mut world, LOW_RIGHT));
    assert_eq!(next.map(|id| world.shown(id)), [place(370, 180, 600, 390), place(340, 150, 600, 390)]);
}

#[test]
fn a_small_app_is_around_the_mouse_too() {
    let mut world = world();
    let id = open_undrawn(&mut world, (400.0, 300.0));
    draw_in(&mut world, id, (200, 100));
    assert_eq!(world.shown(id), place(300, 250, 200, 100));
}

#[test]
fn a_window_cant_be_dragged_out_of_reach() {
    let (mut world, id) = a_window_on_a_screen();
    for (by, shown) in [((-9000, -9000), (-500, 0)), ((9000, 9000), (900, 560))] {
        drag(&mut world, id, by);
        assert_eq!(world.place(id).map(|place| (place.x, place.y)), Some(shown));
    }
}

#[test]
fn how_much_you_can_reach_counts_for_the_size_an_app_really_has() {
    let (mut world, id) = a_window_on_a_screen();
    draw_in(&mut world, id, (300, 200));
    drag(&mut world, id, (-9000, 0));
    assert_eq!(world.shown(id), place(-200, 105, 300, 200));
    // And from there it follows the mouse at once.
    drag(&mut world, id, (10, 0));
    assert_eq!(world.shown(id), place(-190, 105, 300, 200));
}

#[test]
fn a_smaller_screen_doesnt_lose_a_windows_real_place() {
    let (mut world, id) = a_window_on_a_screen();
    drag(&mut world, id, (600, 395));
    let before = world.place(id);
    assert_eq!(before, place(800, 500, 600, 390));
    world.arrange((500, 300), &[]);
    assert_eq!(world.place(id), place(400, 260, 600, 390));
    world.arrange((1000, 600), &[]);
    assert_eq!(world.place(id), before);
}

#[test]
fn pulling_a_corner_never_moves_the_opposite_one() {
    for by in [(-50, -20), (50, 20), (-9000, -9000), (9000, 9000)] {
        let (mut world, id) = a_window_on_a_screen();
        pull(&mut world, id, LEFT_TOP, by);
        let place = world.shown(id).unwrap();
        assert_eq!((place.x + place.width, place.y + place.height), (800, 495), "left top by {by:?}");

        let (mut world, id) = a_window_on_a_screen();
        pull(&mut world, id, RIGHT_BOTTOM, by);
        let place = world.shown(id).unwrap();
        assert_eq!((place.x, place.y), (200, 105), "right bottom by {by:?}");
    }
}

#[test]
fn a_window_stops_shrinking_at_its_smallest_size() {
    let (mut world, id) = a_window_on_a_screen();
    pull(&mut world, id, LEFT_TOP, (9000, 9000));
    assert_eq!(world.place(id), place(640, 395, 160, 100));

    // An app that needs more gets more, and our own border comes on top of that.
    world.sizes.border = 3;
    draw(&mut world);
    let drawn = world.deal(id).map(|deal| Drawn { deal, size: deal.room });
    world.learn(id, (300, 200), drawn);
    let grip = world.grab_edges(id, RIGHT_BOTTOM, (0.0, 0.0)).unwrap();
    world.drag(grip, (-9000.0, -9000.0));
    assert_eq!(world.place(id).map(|place| (place.width, place.height)), Some((306, 206)));
}

#[test]
fn an_app_that_takes_another_size_keeps_the_opposite_corner_still() {
    let (mut world, id) = a_window_on_a_screen();
    pull(&mut world, id, LEFT_TOP, (-100, -50));
    // We asked for 700 x 440. The app rounds it down.
    draw_in(&mut world, id, (693, 432));
    assert_eq!(world.shown(id), place(107, 63, 693, 432));
}

#[test]
fn a_window_half_off_the_screen_can_be_pulled_without_jumping() {
    let (mut world, id) = a_window_on_a_screen();
    drag(&mut world, id, (650, 395));
    let from = world.shown(id).unwrap();
    pull(&mut world, id, LEFT_TOP, (400, 400));
    let place = world.shown(id).unwrap();
    assert_eq!((place.x + place.width, place.y + place.height), (from.x + from.width, from.y + from.height));
}

/// An app needs a moment to draw what we ask. Until then you see its old picture in its old frame, and that stays grabbable
/// only when it's still what the window should be.
#[test]
fn a_window_looks_the_same_until_its_app_has_drawn_the_new_shape() {
    let (mut world, id) = a_window_on_a_screen();
    let (floating, maximised) = (world.shown(id), place(20, 20, 960, 560));
    world.maximise(id, true);
    assert_eq!((world.shown(id), world.place(id)), (floating, maximised));
    assert_eq!((world.grab(id, (500.0, 300.0)), world.grab_edges(id, LEFT, (200.0, 300.0))), (None, None));
    draw(&mut world);
    assert_eq!(world.shown(id), maximised);
}

#[test]
fn a_picture_that_is_late_is_stretched_when_we_decide_the_size() {
    let (mut world, id) = a_window_on_a_screen();
    assert_eq!(world.fit(id), Some(Fit::exact((200, 105))));
    world.fullscreen(id, true);
    draw(&mut world);
    world.arrange((2000, 600), &[]);
    assert_eq!(world.fit(id), Some(Fit { stretch: (2.0, 1.0), ..Fit::exact((0, 0)) }));
}

#[test]
fn an_app_gets_the_room_inside_the_border_and_the_title_bar() {
    let (mut world, id) = a_window_on_a_screen();
    (world.sizes.border, world.sizes.title_bar) = (2, 30);
    world.title_bars.all = true;
    world.draws_its_own_bar(id, false);
    let normal = Frame { shape: Shape::Normal, border: 2, bar: 30 };
    assert_eq!(world.deal(id), Some(Deal { frame: normal, room: (596, 356) }));
    world.fullscreen(id, true);
    let fullscreen = Frame { shape: Shape::Fullscreen, border: 0, bar: 0 };
    assert_eq!(world.deal(id), Some(Deal { frame: fullscreen, room: (1000, 600) }));
}

#[test]
fn an_edge_can_be_grabbed_from_both_sides_and_a_corner_from_near_it() {
    let place = Place { x: 200, y: 100, width: 600, height: 400 };
    for (x, y, edges) in [
        (190, 300, Some(LEFT)),
        (211, 300, Some(LEFT)),
        (809, 300, Some(RIGHT)),
        (788, 300, Some(RIGHT)),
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
    for (x, y, edges) in [
        (100, 100, LEFT_TOP),
        (800, 500, RIGHT_BOTTOM),
        (100, 300, LEFT),
        (800, 300, RIGHT),
        (450, 100, TOP),
        (450, 500, BOTTOM),
        (450, 310, BOTTOM),
    ] {
        assert_eq!(place.nearest_edges(x, y), edges, "at {x}, {y}");
    }
}

#[test]
fn a_tile_is_pulled_only_at_the_edges_that_can_move() {
    let place = Place { x: 0, y: 0, width: 900, height: 600 };
    let can = Edges { left: true, ..BOTTOM };
    // Left and below are the only ones, wherever you are.
    for at in [(10, 10), (890, 10), (890, 590)] {
        assert_eq!(place.nearest_of(can, at.0, at.1), can, "at {at:?}");
    }
    assert_eq!(place.nearest_of(Edges::ALL, 10, 590), can);
    assert_eq!(place.nearest_of(NONE, 10, 10), NONE);
}
