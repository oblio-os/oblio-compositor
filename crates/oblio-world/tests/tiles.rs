mod common;
use common::*;
use oblio_world::{Drawn, Edges, Keeps, Margin, Panel, Place, Shape, World};

/// A desktop that tiles new windows, with this many windows. The last one is in use.
fn tiled(windows: u64) -> World {
    let mut world = world();
    world.switch_mode();
    for _ in 0..windows {
        open(&mut world);
    }
    world
}

fn places(world: &World) -> Vec<Option<Place>> {
    (1..1000).filter(|id| world.desktop_of(*id).is_some()).map(|id| world.place(id)).collect()
}

/// All tiled windows here lie inside the outer gap, exactly fill it, and stay the inner gap away from each other.
fn check(world: &World) {
    let (room, inner, outer) = (world.room(), world.sizes.inner_gap, world.sizes.outer_gap);
    let places: Vec<Place> = world
        .on_screen()
        .into_iter()
        .filter(|id| world.shape(*id) == Shape::Tiled)
        .map(|id| world.place(id).unwrap())
        .collect();
    let mut covered = 0;
    for (at, a) in places.iter().enumerate() {
        assert!(a.x >= room.x + outer && a.x + a.width <= room.x + room.width - outer, "{places:?}");
        assert!(a.y >= room.y + outer && a.y + a.height <= room.y + room.height - outer, "{places:?}");
        for b in &places[at + 1..] {
            let sideways = (b.x - a.x - a.width).max(a.x - b.x - b.width);
            let up_down = (b.y - a.y - a.height).max(a.y - b.y - b.height);
            assert!(sideways.max(up_down) >= inner, "{a:?} and {b:?}");
        }
        // With half a gap on every side, the tiles are a puzzle without holes.
        covered += (a.width + inner) * (a.height + inner);
    }
    if !places.is_empty() {
        let (width, height) = (room.width - 2 * outer, room.height - 2 * outer);
        assert_eq!(covered, (width + inner) * (height + inner), "{places:?}");
    }
}

#[test]
fn a_new_window_splits_the_one_in_use_along_its_longer_side() {
    let mut world = tiled(1);
    assert_eq!(world.place(1), place(20, 20, 960, 560));
    open(&mut world);
    assert_eq!((world.place(1), world.place(2)), (place(20, 20, 475, 560), place(505, 20, 475, 560)));
    open(&mut world);
    assert_eq!((world.place(2), world.place(3)), (place(505, 20, 475, 275), place(505, 305, 475, 275)));
    world.use_window(1);
    open(&mut world);
    assert_eq!((world.place(1), world.place(4)), (place(20, 20, 475, 275), place(20, 305, 475, 275)));
}

#[test]
fn tiles_always_fill_the_room_and_never_overlap() {
    for screen in [(1000, 600), (2560, 1440), (1081, 1923)] {
        let mut world = tiled(0);
        world.arrange(screen, &[]);
        // Open, close, minimise, use, float and resize windows in an order that looks random, but is the same every time.
        for step in 1..500_u64 {
            let some = world.on_screen().get(step as usize * 7 % 5).copied();
            match (step * step / 3 % 11, some) {
                (0, Some(id)) => world.close(id),
                (1, Some(id)) => world.minimise(id),
                (2, _) => world.bring_back_last(),
                (3 | 4, Some(id)) => world.use_window(id),
                (5, Some(id)) => world.switch_tiled(id),
                (6, Some(id)) => pull(&mut world, id, LEFT, (step as i32 % 90 - 45, 0)),
                (7, Some(id)) => pull(&mut world, id, BOTTOM, (0, step as i32 % 90 - 45)),
                _ if world.on_screen().len() < 7 => {
                    open(&mut world);
                }
                _ => {}
            }
            draw(&mut world);
            check(&world);
        }
        assert!(places(&world).len() > 5);
    }
}

#[test]
fn closing_or_minimising_gives_the_room_to_the_neighbours() {
    let mut world = tiled(3);
    let before = [1, 2, 3].map(|id| world.place(id));
    world.minimise(2);
    assert_eq!((world.place(1), world.place(3)), (before[0], place(505, 20, 475, 560)));
    // It's told the size that it comes back with, so it needn't draw twice.
    assert_eq!(world.place(2), before[1]);
    world.bring_back_last();
    assert_eq!([1, 2, 3].map(|id| world.place(id)), before);

    world.close(1);
    assert_eq!((world.place(2), world.place(3)), (place(20, 20, 960, 275), place(20, 305, 960, 275)));
}

#[test]
fn a_new_mode_is_only_for_new_windows() {
    let mut world = tiled(2);
    let before = places(&world);
    world.switch_mode();
    draw(&mut world);
    assert_eq!(places(&world), before);
    open(&mut world);
    assert_eq!([1, 2, 3].map(|id| world.shape(id)), [Shape::Tiled, Shape::Tiled, Shape::Normal]);
    assert_eq!(places(&world)[..2], before);

    // And each desktop has its own.
    world.switch_mode();
    world.go_to(2);
    open(&mut world);
    assert_eq!(world.shape(4), Shape::Normal);
}

#[test]
fn a_window_that_floats_for_a_while_comes_back_to_its_tile_and_the_other_way_around() {
    let mut world = tiled(3);
    pull(&mut world, 2, LEFT, (-80, 0));
    let tiles = places(&world);
    world.switch_tiled(2);
    draw(&mut world);
    assert_eq!((world.shape(2), world.place(3)), (Shape::Normal, place(425, 20, 555, 560)));
    drag(&mut world, 2, (33, 44));
    let floating = world.place(2);

    world.switch_tiled(2);
    draw(&mut world);
    assert_eq!(places(&world), tiles);
    world.switch_tiled(2);
    assert_eq!(world.place(2), floating);
}

#[test]
fn floating_windows_that_get_tiled_one_by_one_look_as_if_they_came_in_tiled() {
    let mut world = tiled(0);
    world.switch_mode();
    for _ in 0..3 {
        open(&mut world);
    }
    for id in [1, 2, 3] {
        world.use_window(id);
        world.switch_tiled(id);
        draw(&mut world);
    }
    assert_eq!(places(&world), places(&tiled(3)));
}

#[test]
fn from_maximised_or_fullscreen_you_see_what_you_asked_for() {
    let mut world = tiled(2);
    let tile = world.place(2);
    world.maximise(2, true);
    world.switch_tiled(2);
    assert_eq!(world.shape(2), Shape::Normal);
    world.fullscreen(2, true);
    world.switch_tiled(2);
    assert_eq!((world.shape(2), world.place(2)), (Shape::Tiled, tile));
}

#[test]
fn others_only_make_or_take_room_when_the_app_has_drawn_it() {
    let (alone, half) = (place(20, 20, 960, 560), place(20, 20, 475, 560));
    let mut world = tiled(1);
    let id = world.open();
    assert_eq!((world.place(1), world.place(id)), (alone, place(505, 20, 475, 560)));
    draw(&mut world);
    assert_eq!(world.place(1), half);
    world.switch_tiled(id);
    assert_eq!(world.place(1), half);
    draw(&mut world);
    assert_eq!(world.place(1), alone);
    world.switch_tiled(id);
    assert_eq!(world.place(1), alone);
    draw(&mut world);
    assert_eq!(world.place(1), half);
}

#[test]
fn pulling_the_line_between_two_tiles_moves_only_that_line() {
    // 1 is on the left, 2 on the right above 3.
    let mut world = tiled(3);
    pull(&mut world, 1, RIGHT, (100, 0));
    let moved = [place(20, 20, 575, 560), place(605, 20, 375, 275), place(605, 305, 375, 275)];
    assert_eq!(places(&world), moved);
    // From the other side it's the same line.
    pull(&mut world, 3, LEFT, (-100, 0));
    assert_eq!(places(&world), places(&tiled(3)));
    pull(&mut world, 2, BOTTOM, (0, 33));
    assert_eq!((world.place(2), world.place(3)), (place(505, 20, 475, 308), place(505, 338, 475, 242)));
    // A corner is two lines at once.
    pull(&mut world, 3, LEFT_TOP, (7, -33));
    assert_eq!(places(&world), [place(20, 20, 482, 560), place(512, 20, 468, 275), place(512, 305, 468, 275)]);
}

#[test]
fn only_edges_between_two_tiles_can_be_pulled() {
    let mut world = tiled(3);
    assert_eq!([1, 2, 3].map(|id| world.edges_to_pull(id)), [RIGHT, Edges { left: true, ..BOTTOM }, LEFT_TOP]);
    world.minimise(3);
    assert_eq!(world.edges_to_pull(2), LEFT);
    world.switch_tiled(2);
    draw(&mut world);
    assert_eq!([1, 2].map(|id| world.edges_to_pull(id)), [NONE, Edges::ALL]);
    world.maximise(2, true);
    draw(&mut world);
    assert_eq!(world.edges_to_pull(2), NONE);
}

#[test]
fn no_tile_gets_smaller_than_its_window_can_be() {
    // Three next to each other: 1 is half, 2 and 3 share the rest.
    let mut world = tiled(0);
    world.arrange((2000, 300), &[]);
    for _ in 0..3 {
        open(&mut world);
    }
    for far in [9000, -9000] {
        pull(&mut world, 1, RIGHT, (far, 0));
        let widths = places(&world).into_iter().map(|place| place.unwrap().width).collect::<Vec<_>>();
        assert!(widths.iter().all(|width| *width >= 160), "{widths:?}");
        assert!(widths.contains(&160), "{widths:?}");
        check(&world);
    }
    // One that is too small already can't shrink further, and doesn't jump.
    let before = world.place(1);
    let drawn = world.deal(1).map(|deal| Drawn { deal, size: deal.room });
    world.learn(1, (4000, 50), drawn);
    let grip = world.grab_edges(1, RIGHT, (0.0, 0.0)).unwrap();
    world.drag(grip, (-20.0, 0.0));
    assert_eq!(world.place(1), before);
}

#[test]
fn a_line_keeps_its_share_on_another_screen_and_after_minimising() {
    let mut world = tiled(2);
    pull(&mut world, 1, RIGHT, (190, 0));
    let before = places(&world);
    assert_eq!(before, [place(20, 20, 665, 560), place(695, 20, 285, 560)]);
    world.minimise(1);
    world.bring_back_last();
    world.arrange((2000, 900), &[]);
    assert_eq!(world.place(1), place(20, 20, 1365, 860));
    world.arrange((1000, 600), &[]);
    assert_eq!(places(&world), before);
}

#[test]
fn the_outer_gap_starts_at_a_bar_and_a_maximised_window_has_no_gaps() {
    let mut world = tiled(1);
    let bar = Panel {
        edges: Edges { left: true, right: true, top: true, bottom: false },
        size: (0, 30),
        margin: Margin::default(),
        keeps: Keeps::Room(30),
        drawn: true,
    };
    world.arrange((1000, 600), &[bar]);
    assert_eq!(world.place(1), place(20, 50, 960, 530));
    world.maximise(1, true);
    assert_eq!(world.place(1), place(0, 30, 1000, 570));
}

#[test]
fn pulling_a_maximised_window_loose_puts_it_back_in_its_tile() {
    let mut world = tiled(2);
    let tile = world.place(2);
    world.maximise(2, true);
    draw(&mut world);
    let grip = world.grab(2, (500.0, 10.0)).unwrap();
    assert_eq!(world.drag(grip, (500.0, 50.0)), None);
    assert_eq!((world.shape(2), world.place(2)), (Shape::Tiled, tile));
}

#[test]
fn a_tile_is_never_less_than_nothing() {
    let mut world = tiled(12);
    (world.sizes.inner_gap, world.sizes.outer_gap) = (60, 60);
    for screen in [(300, 200), (90, 50), (1, 1)] {
        world.arrange(screen, &[]);
        for id in 1..=12 {
            let place = world.place(id).unwrap();
            assert!(place.width >= 0 && place.height >= 0, "{place:?} on {screen:?}");
        }
    }
}
