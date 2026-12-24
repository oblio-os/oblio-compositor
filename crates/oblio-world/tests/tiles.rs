mod common;
use common::*;
use oblio_world::{DesktopNumber, Drawn, Edges, Grip, Keeps, Margin, Panel, Place, Shape, Side, World};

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
    let (room, inner, outer) = (world.window_space(), world.sizes.inner_gap, world.sizes.outer_gap);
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
            match (step * step / 3 % 13, some) {
                (0, Some(id)) => world.close(id),
                (1, Some(id)) => world.minimise(id),
                (2, _) => world.bring_back_last(),
                (3 | 4, Some(id)) => world.use_window(id),
                (5, Some(id)) => world.switch_tiled(id),
                (8, Some(id)) => world.turn_split(id),
                (6, Some(id)) => pull(&mut world, id, LEFT, (step as i32 % 90 - 45, 0)),
                (7, Some(id)) => pull(&mut world, id, BOTTOM, (0, step as i32 % 90 - 45)),
                (9 | 10, Some(id)) => {
                    let sides = [Side::Left, Side::Right, Side::Top, Side::Bottom];
                    world.move_tile(id, sides[step as usize / 7 % 4]);
                }
                (11, Some(id)) if world.shape(id) == Shape::Tiled => {
                    let grip = lift(&mut world, id, MIDDLE);
                    check(&world);
                    world.let_go(grip, (f64::from(step as i32 * 37 % 1000), f64::from(step as i32 * 53 % 600)));
                }
                _ if world.on_screen().len() < 7 => {
                    open_at(&mut world, (f64::from(step as i32 * 91 % 1000), f64::from(step as i32 * 29 % 600)));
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
    world.go_to(DesktopNumber(2));
    open(&mut world);
    assert_eq!(world.shape(4), Shape::Normal);
}

#[test]
fn a_tile_that_floats_keeps_its_middle_and_the_size_it_floated_with() {
    let mut world = tiled(3);
    // 2 is the upper right tile, and its middle is at 742,157. Around that, a window of 600 x 390 would stick out of the screen.
    world.switch_tiled(2);
    draw(&mut world);
    assert_eq!((world.place(2), world.place(3)), (place(400, 0, 600, 390), place(505, 20, 475, 560)));
    pull(&mut world, 2, RIGHT_BOTTOM, (-300, -190));
    drag(&mut world, 2, (-400, 300));
    world.switch_tiled(2);
    draw(&mut world);
    world.switch_tiled(2);
    // Not where it floated before: it's around the middle of the tile it had now.
    let tile = place(20, 305, 475, 275).unwrap();
    assert_eq!(world.place(2), place(tile.x + 237 - 150, tile.y + 137 - 100, 300, 200));
}

#[test]
fn a_floating_window_joins_the_tile_under_its_middle_on_the_nearest_half() {
    // 1 is on the left, 2 on the right above 3. The floating one is small, so its middle can be anywhere.
    for (middle, next_to, new) in [
        ((100, 100), 1, place(20, 20, 475, 275)),
        ((100, 500), 1, place(20, 305, 475, 275)),
        ((550, 100), 2, place(505, 20, 233, 275)),
        ((950, 100), 2, place(748, 20, 232, 275)),
        ((950, 500), 3, place(748, 305, 232, 275)),
    ] {
        let mut world = tiled(3);
        world.switch_mode();
        let id = open(&mut world);
        pull(&mut world, id, RIGHT_BOTTOM, (-440, -290));
        let from = world.place(id).unwrap().middle();
        drag(&mut world, id, (middle.0 - from.0, middle.1 - from.1));
        let before = places(&world);
        world.switch_tiled(id);
        draw(&mut world);
        assert_eq!(world.place(id), new, "from {middle:?}");
        for other in (1..=3).filter(|other| *other != next_to) {
            assert_eq!(world.place(other), before[other as usize - 1], "from {middle:?}");
        }
        check(&world);
    }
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
fn turning_a_split_changes_only_the_pair_that_the_window_is_in() {
    // 1 is on the left, 2 on the right above 3.
    let mut world = tiled(3);
    let start = places(&world);
    let turned = [start[0], place(505, 20, 233, 560), place(748, 20, 232, 560)];
    for id in [2, 3] {
        world.turn_split(id);
        draw(&mut world);
        assert_eq!(places(&world), turned, "for {id}");
        world.turn_split(id);
        draw(&mut world);
        assert_eq!(places(&world), start, "for {id}");
    }
    // The pair of 1 is everything: the two on the right are the other half of it.
    world.turn_split(1);
    draw(&mut world);
    assert_eq!(places(&world), [place(20, 20, 960, 275), place(20, 305, 960, 133), place(20, 448, 960, 132)]);
}

#[test]
fn a_turned_split_keeps_its_share() {
    let mut world = tiled(2);
    pull(&mut world, 1, RIGHT, (190, 0));
    world.turn_split(2);
    draw(&mut world);
    assert_eq!(places(&world), [place(20, 20, 960, 385), place(20, 415, 960, 165)]);
}

#[test]
fn next_to_a_minimised_window_the_split_you_see_is_turned() {
    let mut world = tiled(3);
    world.minimise(3);
    draw(&mut world);
    world.turn_split(2);
    draw(&mut world);
    assert_eq!([1, 2].map(|id| world.place(id)), [place(20, 20, 960, 275), place(20, 305, 960, 275)]);
}

#[test]
fn only_a_tile_that_you_see_as_one_can_turn() {
    let mut world = tiled(2);
    let before = places(&world);
    for shape in [World::maximise, World::fullscreen] {
        shape(&mut world, 2, true);
        world.turn_split(2);
        shape(&mut world, 2, false);
        assert_eq!(places(&world), before);
    }
    world.switch_tiled(2);
    draw(&mut world);
    let before = places(&world);
    // One floats, and the other has nothing next to it.
    world.turn_split(2);
    world.turn_split(1);
    assert_eq!(places(&world), before);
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
        open_at(&mut world, (1999.0, 299.0));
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
fn the_outer_gap_starts_at_a_bar_also_for_a_maximised_window() {
    let mut world = tiled(1);
    let bar = Panel {
        edges: Edges { left: true, right: true, top: true, bottom: false },
        size: (0, 30),
        margin: Margin::default(),
        keeps: Keeps::Room(30),
        drawn: true,
    };
    world.arrange((1000, 600), &[bar]);
    // The same as all tiles together.
    assert_eq!(world.place(1), place(20, 50, 960, 530));
    open(&mut world);
    world.maximise(2, true);
    assert_eq!(world.place(2), place(20, 50, 960, 530));
}

/// Pull a tile loose, and hold it here.
fn lift(world: &mut World, id: u64, to: (f64, f64)) -> Grip {
    world.use_window(id);
    let grip = world.grab(id, (0.0, 0.0)).unwrap();
    let grip = world.drag(grip, to).unwrap();
    draw(world);
    grip
}

#[test]
fn a_tile_that_you_lift_hangs_around_the_mouse_and_lands_under_it() {
    // 1 is on the left, 2 on the right above 3.
    let mut world = tiled(3);
    let own = world.place(1).unwrap();
    // A click, or holding it a bit unsteady, does nothing.
    let grip = world.grab(1, (100.0, 100.0)).unwrap();
    assert!(world.drag(grip, (105.0, 104.0)).is_some());
    assert_eq!(world.place(1), Some(own));

    let grip = lift(&mut world, 1, (600.0, 300.0));
    assert_eq!(world.shown(1), place(363, 20, 475, 560));
    // The others fill its place.
    assert_eq!([2, 3].map(|id| world.shown(id)), [place(20, 20, 960, 275), place(20, 305, 960, 275)]);
    // On the left half of 3.
    let grip = world.drag(grip, (300.0, 500.0)).unwrap();
    world.let_go(grip, (300.0, 500.0));
    draw(&mut world);
    assert_eq!(places(&world), [place(20, 305, 475, 275), place(20, 20, 960, 275), place(505, 305, 475, 275)]);
    // It floats in its own size after that, and not in the one it had in your hand.
    world.switch_tiled(1);
    assert_eq!(world.place(1).map(|place| (place.width, place.height)), Some((600, 390)));
}

#[test]
fn a_lifted_tile_never_stays_behind_floating() {
    let away: [fn(&mut World); 4] = [
        |world| world.go_to(DesktopNumber(2)),
        |world| world.minimise(1),
        |world| world.maximise(1, true),
        |world| world.switch_tiled(1),
    ];
    for away in away {
        let mut world = tiled(2);
        let grip = lift(&mut world, 1, (900.0, 300.0));
        away(&mut world);
        assert_eq!(world.drag(grip, (900.0, 310.0)), None);
        world.go_to(DesktopNumber(1));
        world.bring_back_last();
        world.maximise(1, false);
        draw(&mut world);
        assert_eq!(places(&world), [place(505, 20, 475, 560), place(20, 20, 475, 560)]);
    }
    // One that's closed just goes.
    let mut world = tiled(2);
    let grip = lift(&mut world, 1, (900.0, 300.0));
    world.close(1);
    world.let_go(grip, (900.0, 300.0));
    draw(&mut world);
    assert_eq!(places(&world), [place(20, 20, 960, 560)]);
}

#[test]
fn you_can_pull_a_maximised_tile_loose_too() {
    let mut world = tiled(2);
    world.maximise(2, true);
    draw(&mut world);
    let grip = lift(&mut world, 2, (100.0, 300.0));
    world.let_go(grip, (100.0, 300.0));
    draw(&mut world);
    assert_eq!(places(&world), [place(505, 20, 475, 560), place(20, 20, 475, 560)]);
}

#[test]
fn you_still_see_a_lifted_tile_when_its_app_is_stuck() {
    let mut world = tiled(2);
    let grip = world.grab(1, (0.0, 0.0)).unwrap();
    world.drag(grip, (600.0, 300.0)).unwrap();
    assert!(world.start_change());
    // Time is up, and it never drew.
    world.show_change();
    assert_eq!(world.shown(1), world.place(1));
}

#[test]
fn a_tile_moves_past_the_one_it_shares_with_or_into_the_next() {
    let halves = [place(20, 20, 475, 560), place(505, 20, 475, 560)];
    let mut world = tiled(2);
    world.move_tile(1, Side::Right);
    draw(&mut world);
    assert_eq!(places(&world), [halves[1], halves[0]]);
    // There's nothing further that way.
    world.move_tile(1, Side::Right);
    draw(&mut world);
    assert_eq!(places(&world), [halves[1], halves[0]]);
    // Up: 2 has everything then, and it's wide, so 1 comes next to it again.
    world.move_tile(1, Side::Top);
    draw(&mut world);
    assert_eq!(places(&world), [halves[1], halves[0]]);

    // 1 is on the left, 2 on the right above 3. Between those two, it goes to the oldest.
    let mut world = tiled(3);
    world.move_tile(1, Side::Right);
    draw(&mut world);
    assert_eq!(places(&world), [place(505, 20, 475, 275), place(20, 20, 475, 275), place(20, 305, 960, 275)]);
}

#[test]
fn moving_only_works_on_a_tile_that_you_see_as_one() {
    let mut world = tiled(2);
    let before = places(&world);
    for shape in [World::maximise, World::fullscreen] {
        shape(&mut world, 2, true);
        world.move_tile(2, Side::Left);
        shape(&mut world, 2, false);
        assert_eq!(places(&world), before);
    }
    world.switch_tiled(2);
    let before = places(&world);
    world.move_tile(2, Side::Left);
    assert_eq!(places(&world), before);
}

#[test]
fn the_mouse_says_which_half_a_new_window_gets() {
    let mut world = tiled(1);
    let new = open_at(&mut world, (100.0, 300.0));
    assert_eq!((world.place(new), world.place(1)), (place(20, 20, 475, 560), place(505, 20, 475, 560)));
    // It's always next to the window in use, also when the mouse is on another one.
    let new = open_at(&mut world, (900.0, 100.0));
    assert_eq!(world.place(new), place(20, 20, 475, 275));
    // When that one floats, it's next to the tile that the mouse is on.
    world.switch_tiled(new);
    draw(&mut world);
    let new = open_at(&mut world, (900.0, 500.0));
    assert_eq!((world.place(new), world.place(1)), (place(505, 305, 475, 275), place(505, 20, 475, 275)));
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
