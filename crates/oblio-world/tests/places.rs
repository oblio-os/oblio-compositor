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
    arrange(&mut world, (500, 300), &[]);
    assert_eq!(world.place(id), place(400, 260, 600, 390));
    arrange(&mut world, (1000, 600), &[]);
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
    choose(&mut world, |choices| choices.sizes.border = 3);
    draw(&mut world);
    let drawn = world.deal(id).map(|deal| Drawn { deal, size: deal.room });
    world.learn(id, (300, 200), drawn);
    hold(&mut world, GrabEdges(id, RIGHT_BOTTOM, (0.0, 0.0)));
    world.act(DragTo((-9000.0, -9000.0)));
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
    world.act(Maximise(id, true));
    assert_eq!((world.shown(id), world.place(id)), (floating, maximised));
    for grab in [Grab(id, (500.0, 300.0)), GrabEdges(id, LEFT, (200.0, 300.0))] {
        world.act(grab);
        assert_eq!(world.holding(), None);
    }
    draw(&mut world);
    assert_eq!(world.shown(id), maximised);
}

#[test]
fn a_picture_that_is_late_is_stretched_when_we_decide_the_size() {
    let (mut world, id) = a_window_on_a_screen();
    assert_eq!(world.fit(id), Some(Fit::exact((200, 105))));
    world.act(Fullscreen(id, true));
    draw(&mut world);
    arrange(&mut world, (2000, 600), &[]);
    assert_eq!(world.fit(id), Some(Fit { stretch: (2.0, 1.0), ..Fit::exact((0, 0)) }));
}

#[test]
fn an_app_gets_the_room_inside_the_border_and_the_title_bar() {
    let (mut world, id) = a_window_on_a_screen();
    choose(&mut world, |choices| (choices.sizes.border, choices.sizes.title_bar) = (2, 30));
    choose(&mut world, |choices| choices.title_bars.all = true);
    world.draws_its_own_bar(id, false);
    let normal = Frame { shape: Shape::Normal, border: 2, bar: 30 };
    assert_eq!(world.deal(id), Some(Deal { frame: normal, room: (596, 356) }));
    world.act(Fullscreen(id, true));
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

/// The way that each of the nine parts pulls, from the top left.
const WAYS: [Edges; 9] = [
    LEFT_TOP,
    TOP,
    Edges { right: true, ..TOP },
    LEFT,
    // The middle: this is its left half.
    LEFT,
    RIGHT,
    Edges { left: true, ..BOTTOM },
    BOTTOM,
    RIGHT_BOTTOM,
];

#[test]
fn a_window_of_any_size_has_nine_parts_that_each_pull_their_own_way() {
    for (width, height) in [(900, 600), (90, 60), (1900, 40), (31, 1000), (100, 100)] {
        let place = Place { x: 70, y: -30, width, height };
        for (part, way) in WAYS.into_iter().enumerate() {
            let (column, row) = (part as i32 % 3, part as i32 / 3);
            // Just inside both ends of the part. In the middle one only the left half.
            let ends = |part: i32, length: i32| (part * length / 3 + 1, (part + 1) * length / 3 - 2);
            let ((left, right), (top, bottom)) = (ends(column, width), ends(row, height));
            let right = if part == 4 { width / 2 - 1 } else { right };
            for (x, y) in [(left, top), (right, top), (left, bottom), (right, bottom)] {
                let edges = place.edges_from(place.x + x, place.y + y);
                assert_eq!(edges, way, "at {x}, {y} of {width} by {height}");
            }
        }
        assert_eq!(place.edges_from(place.x + width / 2 + 1, place.y + height / 2), RIGHT);
    }
}

#[test]
fn also_a_window_of_nothing_can_be_asked() {
    for (width, height) in [(1, 1), (2, 2), (0, 0)] {
        assert_ne!(Place { x: 0, y: 0, width, height }.edges_from(0, 0), NONE);
    }
}

#[test]
fn two_small_windows_dont_hide_each_other() {
    let mut world = world();
    for _ in 0..2 {
        let id = open_undrawn(&mut world, MIDDLE);
        draw_in(&mut world, id, (200, 100));
    }
    assert_ne!(world.shown(1), world.shown(2));
}
