//! Tiles don't have to fill the screen: what you leave empty stays empty, and a new tile goes there first.

mod common;
use common::*;
use oblio_world::{DesktopNumber, Place, Shape, Side, World};

/// A desktop that tiles new windows, without gaps, so that the numbers are easy: 1000 x 600.
fn tiled(windows: u64) -> World {
    let mut world = world();
    choose(&mut world, |choices| (choices.sizes.inner_gap, choices.sizes.outer_gap) = (0, 0));
    world.act(SwitchMode);
    (0..windows).for_each(|_| _ = open_at(&mut world, LOW_RIGHT));
    world
}

fn at(x: i32, y: i32, width: i32, height: i32) -> Place {
    Place { x, y, width, height }
}

const ALL: Place = Place { x: 0, y: 0, width: 1000, height: 600 };
const LEFT_HALF: Place = Place { width: 500, ..ALL };
const RIGHT_HALF: Place = Place { x: 500, ..LEFT_HALF };

/// The place of each window that's open, and then what's empty.
fn seen(world: &mut World) -> (Vec<Place>, Vec<Place>) {
    draw(world);
    let windows = (1..100).filter(|id| world.on_screen().contains(id));
    (windows.map(|id| world.shown(id).unwrap()).collect(), world.empty_places())
}

/// One window on the left half, and nothing on the right.
fn half() -> World {
    let mut world = tiled(1);
    pull(&mut world, 1, RIGHT, (-500, 0));
    assert_eq!(seen(&mut world), (vec![LEFT_HALF], vec![RIGHT_HALF]));
    world
}

#[test]
fn a_tile_that_is_alone_can_be_any_size() {
    for (edge, by, tile, empty) in [
        (RIGHT, (-500, 0), LEFT_HALF, RIGHT_HALF),
        (LEFT, (500, 0), RIGHT_HALF, LEFT_HALF),
        (TOP, (0, 200), at(0, 200, 1000, 400), at(0, 0, 1000, 200)),
        (BOTTOM, (0, -200), at(0, 0, 1000, 400), at(0, 400, 1000, 200)),
    ] {
        let mut world = tiled(1);
        pull(&mut world, 1, edge, by);
        assert_eq!(seen(&mut world), (vec![tile], vec![empty]));
    }
    // A corner, and never smaller than a window can be.
    let mut world = tiled(1);
    pull(&mut world, 1, RIGHT_BOTTOM, (-900, -300));
    assert_eq!(seen(&mut world).0, [at(0, 0, 160, 300)]);
}

#[test]
fn a_tile_sticks_to_the_edge_and_goes_back_to_it() {
    // Not far enough, too little for a window, and there and back in one go.
    let mut world = tiled(1);
    for by in [-20, -120] {
        pull(&mut world, 1, RIGHT, (by, 0));
        assert_eq!(seen(&mut world), (vec![ALL], vec![]), "{by}");
    }
    hold(&mut world, GrabEdges(1, RIGHT, (0.0, 0.0)));
    hold(&mut world, DragTo((-400.0, 0.0)));
    assert_eq!(seen(&mut world), (vec![at(0, 0, 600, 600)], vec![at(600, 0, 400, 600)]));
    hold(&mut world, DragTo((-10.0, 0.0)));
    assert_eq!(seen(&mut world), (vec![ALL], vec![]));
    hold(&mut world, DragTo((-300.0, 0.0)));
    world.act(LetGo);
    assert_eq!(seen(&mut world).0, [at(0, 0, 700, 600)]);
    // And back again later.
    pull(&mut world, 1, RIGHT, (300, 0));
    assert_eq!(seen(&mut world), (vec![ALL], vec![]));
}

#[test]
fn a_new_tile_goes_where_its_empty_and_only_then_shares() {
    let mut world = half();
    // Also with the mouse on the other one, and the other one in use.
    open_at(&mut world, (100.0, 100.0));
    assert_eq!(seen(&mut world), (vec![LEFT_HALF, RIGHT_HALF], vec![]));
    open_at(&mut world, LOW_RIGHT);
    assert_eq!(seen(&mut world).0, [LEFT_HALF, at(500, 0, 500, 300), at(500, 300, 500, 300)]);
}

#[test]
fn nobody_grows_into_the_place_of_a_window_that_hasnt_drawn_yet() {
    let mut world = half();
    let deal = world.deal(1);
    let new = open_undrawn(&mut world, MIDDLE);
    assert!(!world.start_change());
    assert_eq!((world.deal(1), world.deal(new).unwrap().room), (deal, (500, 600)));
    assert_eq!(seen(&mut world), (vec![LEFT_HALF, RIGHT_HALF], vec![]));
}

#[test]
fn of_several_empty_places_its_the_one_under_the_mouse_or_the_biggest() {
    // One window in the upper left, with a small place under it and a big one next to it.
    let start = || {
        let mut world = half();
        pull(&mut world, 1, BOTTOM, (0, -200));
        assert_eq!(seen(&mut world), (vec![at(0, 0, 500, 400)], vec![at(0, 400, 500, 200), RIGHT_HALF]));
        world
    };
    for (mouse, place) in [((100.0, 500.0), at(0, 400, 500, 200)), ((100.0, 100.0), RIGHT_HALF)] {
        let mut world = start();
        open_at(&mut world, mouse);
        assert_eq!(seen(&mut world).0[1], place);
    }
}

#[test]
fn opposite_corners_can_be_the_only_ones_in_use() {
    let mut world = half();
    pull(&mut world, 1, BOTTOM, (0, -300));
    open_at(&mut world, (900.0, 100.0));
    pull(&mut world, 2, TOP, (0, 300));
    let (one, other) = (at(0, 0, 500, 300), at(500, 300, 500, 300));
    assert_eq!(seen(&mut world), (vec![one, other], vec![at(0, 300, 500, 300), at(500, 0, 500, 300)]));
    // The arrows go from one to the other, although nothing touches them.
    for (side, to) in [(Side::Left, 1), (Side::Right, 2), (Side::Top, 1), (Side::Bottom, 2)] {
        world.act(EndPath);
        world.act(UseNeighbour(side));
        assert_eq!(world.last_used(), Some(to), "{side:?}");
    }
}

#[test]
fn a_big_tile_leaves_its_place_empty() {
    let leave: [fn(&mut World); 3] = [
        |world| world.happens(Closed(2)),
        |world| world.act(SwitchTiled(2)),
        |world| world.act(SendTo(2, DesktopNumber(2))),
    ];
    for leave in leave {
        let mut world = tiled(2);
        leave(&mut world);
        draw(&mut world);
        assert_eq!((world.shown(1), world.empty_places()), (Some(LEFT_HALF), vec![RIGHT_HALF]));
    }
    // One above the other is the same.
    let mut world = tiled(2);
    world.act(TurnSplit(1));
    world.happens(Closed(1));
    assert_eq!(seen(&mut world), (vec![at(0, 300, 1000, 300)], vec![at(0, 0, 1000, 300)]));
}

#[test]
fn a_small_tile_leaves_no_hole() {
    // 1 is on the left, 2 on the right above 3.
    let mut world = tiled(3);
    world.happens(Closed(3));
    assert_eq!(seen(&mut world), (vec![LEFT_HALF, RIGHT_HALF], vec![]));
    // The big one does, and then 2 is the last.
    world.happens(Closed(1));
    assert_eq!(seen(&mut world), (vec![RIGHT_HALF], vec![LEFT_HALF]));
}

#[test]
fn big_is_nearer_to_a_half_than_to_a_third() {
    for (by, stays) in [(0, true), (-50, true), (-75, true), (-90, false), (-170, false), (200, true)] {
        for gap in [0, 10, 60] {
            let mut world = tiled(2);
            choose(&mut world, |choices| (choices.sizes.inner_gap, choices.sizes.outer_gap) = (gap, gap));
            draw(&mut world);
            pull(&mut world, 1, RIGHT, (by, 0));
            world.happens(Closed(1));
            draw(&mut world);
            assert_eq!(!world.empty_places().is_empty(), stays, "{by} with a gap of {gap}");
        }
    }
}

#[test]
fn after_the_last_tile_you_start_with_the_whole_screen() {
    let mut world = half();
    world.happens(Closed(1));
    open(&mut world);
    assert_eq!(seen(&mut world), (vec![ALL], vec![]));
    // A minimised one isn't on the screen. When it comes back, it finds the whole screen too.
    let mut world = tiled(2);
    pull(&mut world, 1, BOTTOM, (0, -300));
    world.act(Minimise(2));
    world.happens(Closed(1));
    world.act(BringBackLast);
    assert_eq!(seen(&mut world), (vec![ALL], vec![]));
}

#[test]
fn minimising_keeps_its_place_and_whats_empty() {
    let mut world = tiled(2);
    pull(&mut world, 2, TOP, (0, 200));
    let before = seen(&mut world);
    for minimised in [1, 2] {
        world.act(Minimise(minimised));
        draw(&mut world);
        world.act(BringBackLast);
        assert_eq!(seen(&mut world), before);
    }
    world.act(ShowDesktop);
    draw(&mut world);
    world.act(ShowDesktop);
    assert_eq!(seen(&mut world), before);
}

#[test]
fn a_floating_window_over_something_empty_fills_it_and_over_a_tile_shares_that() {
    for (x, tiles, empty) in [
        (750, vec![LEFT_HALF, RIGHT_HALF], vec![]),
        (250, vec![at(0, 0, 500, 300), at(0, 300, 500, 300)], vec![RIGHT_HALF]),
    ] {
        let mut world = half();
        world.act(SwitchMode);
        let floating = open_at(&mut world, MIDDLE);
        let middle = world.shown(floating).unwrap().middle();
        drag(&mut world, floating, (x - middle.0, 100));
        world.act(SwitchTiled(floating));
        assert_eq!(seen(&mut world), (tiles, empty));
    }
    // Floating and back changes nothing.
    let mut world = tiled(2);
    let before = seen(&mut world);
    world.act(SwitchTiled(2));
    draw(&mut world);
    world.act(SwitchTiled(2));
    assert_eq!(seen(&mut world), before);
}

#[test]
fn a_window_from_another_desktop_goes_where_its_empty() {
    let mut world = half();
    world.act(GoTo(DesktopNumber(2)));
    world.act(SwitchMode);
    let sent = open(&mut world);
    world.act(SendTo(sent, DesktopNumber(1)));
    world.act(GoTo(DesktopNumber(1)));
    assert_eq!(seen(&mut world), (vec![LEFT_HALF, RIGHT_HALF], vec![]));
}

#[test]
fn a_tile_moves_into_what_is_empty() {
    let mut world = half();
    for (side, tile, empty) in [
        (Side::Left, LEFT_HALF, RIGHT_HALF),
        (Side::Right, RIGHT_HALF, LEFT_HALF),
        (Side::Right, RIGHT_HALF, LEFT_HALF),
        (Side::Top, RIGHT_HALF, LEFT_HALF),
        (Side::Left, LEFT_HALF, RIGHT_HALF),
    ] {
        world.act(MoveTile(1, side));
        assert_eq!(seen(&mut world), (vec![tile], vec![empty]), "{side:?}");
    }
    // A small one leaves its place to the one it shared with, and keeps its size too.
    open_at(&mut world, (900.0, 100.0));
    open_at(&mut world, (900.0, 500.0));
    world.happens(Closed(1));
    assert_eq!(seen(&mut world).1, [LEFT_HALF]);
    world.act(MoveTile(2, Side::Left));
    assert_eq!(seen(&mut world), (vec![at(0, 0, 500, 300), RIGHT_HALF], vec![at(0, 300, 500, 300)]));
}

#[test]
fn a_tile_you_lift_can_land_in_what_is_empty() {
    for (mouse, tile, empty) in [((900.0, 300.0), RIGHT_HALF, LEFT_HALF), ((100.0, 300.0), LEFT_HALF, RIGHT_HALF)] {
        let mut world = half();
        hold(&mut world, Grab(1, (0.0, 0.0)));
        hold(&mut world, DragTo(mouse));
        world.act(LetGo);
        assert_eq!(seen(&mut world), (vec![tile], vec![empty]));
    }
    // It closes while you hold it: nothing is left.
    let mut world = half();
    hold(&mut world, Grab(1, (0.0, 0.0)));
    world.act(DragTo(MIDDLE));
    world.happens(Closed(1));
    open(&mut world);
    assert_eq!(seen(&mut world), (vec![ALL], vec![]));
}

#[test]
fn a_tile_is_pulled_like_any_window_also_where_nothing_is_next_to_it() {
    let mut world = tiled(2);
    let mut edges = |mouse| {
        hold(&mut world, GrabEdgesFrom(1, mouse));
        world.holding().unwrap().edges().unwrap()
    };
    // It's the left half. On the left side there's only the edge of the screen.
    for (mouse, pulled) in
        [((20.0, 300.0), LEFT), ((480.0, 300.0), RIGHT), ((250.0, 10.0), TOP), ((400.0, 590.0), RIGHT_BOTTOM)]
    {
        assert_eq!(edges(mouse), pulled, "{mouse:?}");
    }
}

#[test]
fn what_is_empty_is_still_empty_after_a_restart() {
    let world = half();
    let mut new: World = serde_json::from_str(&serde_json::to_string(&world).unwrap()).unwrap();
    arrange(&mut new, (1000, 600), &[]);
    new.choose(world.choices().clone());
    let window = new.create(1);
    let id = new.open(window, MIDDLE, false);
    assert_eq!((id, new.shape(id)), (1, Shape::Tiled));
    assert_eq!(seen(&mut new), (vec![LEFT_HALF], vec![RIGHT_HALF]));
}

#[test]
fn you_can_fill_up_everything_that_is_empty() {
    // A half and nothing next to it.
    let mut world = half();
    world.act(FillUp);
    assert_eq!(seen(&mut world), (vec![ALL], vec![]));
    // Two opposite corners, and only on the desktop that you see.
    let mut world = half();
    pull(&mut world, 1, BOTTOM, (0, -300));
    open_at(&mut world, (900.0, 100.0));
    pull(&mut world, 2, TOP, (0, 300));
    let before = seen(&mut world);
    world.act(GoTo(DesktopNumber(2)));
    world.act(FillUp);
    world.act(GoTo(DesktopNumber(1)));
    assert_eq!(seen(&mut world), before);
    world.act(FillUp);
    assert_eq!(seen(&mut world), (vec![LEFT_HALF, RIGHT_HALF], vec![]));
    // It's no mode: a big one still leaves its place empty.
    world.happens(Closed(2));
    assert_eq!(seen(&mut world), (vec![LEFT_HALF], vec![RIGHT_HALF]));
}

#[test]
fn filling_up_keeps_what_you_made_of_the_rest() {
    // Without anything empty, nothing changes, also not the sizes that you gave.
    let mut world = tiled(2);
    pull(&mut world, 1, RIGHT, (200, 0));
    let before = seen(&mut world);
    world.act(FillUp);
    assert_eq!(seen(&mut world), before);
    // A line in your hand stays there then. When its other side was empty, it's gone.
    hold(&mut world, GrabEdges(1, RIGHT, (0.0, 0.0)));
    world.act(FillUp);
    assert!(world.holding().is_some());
    world.act(LetGo);
    world.happens(Closed(1));
    draw(&mut world);
    hold(&mut world, GrabEdges(2, LEFT, (0.0, 0.0)));
    world.act(FillUp);
    assert_eq!(world.holding(), None);
    // A floating window has nothing to do with it.
    let mut world = half();
    world.act(SwitchMode);
    let floating = open(&mut world);
    let place = world.shown(floating);
    world.act(FillUp);
    draw(&mut world);
    assert_eq!((world.shown(1), world.shown(floating)), (Some(ALL), place));
}

/// One window of 600 x 400 in the upper left, and nothing else.
fn corner() -> World {
    let mut world = tiled(1);
    pull(&mut world, 1, RIGHT_BOTTOM, (-400, -200));
    assert_eq!(seen(&mut world).0, [at(0, 0, 600, 400)]);
    world
}

fn lift_and_drop(world: &mut World, id: u64, from: (f64, f64), to: (f64, f64)) {
    hold(world, Grab(id, from));
    hold(world, DragTo(to));
    draw(world);
    world.act(LetGo);
}

#[test]
fn a_tile_keeps_its_size_when_you_move_it_and_goes_to_that_side() {
    let mut world = corner();
    for (side, x, y) in [
        (Side::Right, 400, 0),
        (Side::Bottom, 400, 200),
        (Side::Bottom, 400, 200),
        (Side::Left, 0, 200),
        (Side::Top, 0, 0),
        (Side::Left, 0, 0),
    ] {
        world.act(MoveTile(1, side));
        assert_eq!(seen(&mut world).0, [at(x, y, 600, 400)], "{side:?}");
    }
    // A new one still gets the biggest empty place: the strip under it, and not the one next to it.
    open_at(&mut world, (100.0, 100.0));
    assert_eq!(seen(&mut world).0, [at(0, 0, 600, 400), at(600, 0, 400, 600)]);
}

#[test]
fn with_the_mouse_it_keeps_its_size_too_and_goes_to_the_nearest_side() {
    for (mouse, x, y) in [
        ((320.0, 210.0), 0, 0),
        ((700.0, 210.0), 400, 0),
        ((520.0, 390.0), 400, 200),
        ((999.0, 599.0), 400, 200),
        ((100.0, 599.0), 0, 200),
    ] {
        let mut world = corner();
        lift_and_drop(&mut world, 1, (300.0, 200.0), mouse);
        assert_eq!(seen(&mut world).0, [at(x, y, 600, 400)], "{mouse:?}");
    }
    // Also when the mouse isn't on any place where it could be: a small one in the middle.
    let mut world = tiled(1);
    pull(&mut world, 1, RIGHT, (-700, 0));
    lift_and_drop(&mut world, 1, (100.0, 100.0), (520.0, 300.0));
    assert_eq!(seen(&mut world), (vec![at(700, 0, 300, 600)], vec![at(0, 0, 700, 600)]));
}

#[test]
fn it_slides_until_it_touches_another_tile_and_nobody_else_moves() {
    // 1 is 300 wide on the left, 2 is 300 wide on the right.
    let start = || {
        let mut world = tiled(1);
        pull(&mut world, 1, RIGHT, (-700, 0));
        open(&mut world);
        pull(&mut world, 2, RIGHT, (-400, 0));
        world.act(MoveTile(2, Side::Right));
        assert_eq!(seen(&mut world).0, [at(0, 0, 300, 600), at(700, 0, 300, 600)]);
        world
    };
    let mut world = start();
    world.act(MoveTile(1, Side::Right));
    assert_eq!(seen(&mut world), (vec![at(400, 0, 300, 600), at(700, 0, 300, 600)], vec![at(0, 0, 400, 600)]));
    // It touches 2 now, so it trades places with that.
    world.act(MoveTile(1, Side::Right));
    assert_eq!(seen(&mut world).0[0], at(700, 0, 300, 600));
    // With the mouse it goes against 2 as well.
    let mut world = start();
    lift_and_drop(&mut world, 1, (100.0, 100.0), (540.0, 300.0));
    assert_eq!(seen(&mut world).0, [at(400, 0, 300, 600), at(700, 0, 300, 600)]);
}

#[test]
fn it_can_go_over_what_was_two_empty_places() {
    // 1 is 600 x 300 in the upper left, and 2 is 400 x 300 in the lower right.
    let mut world = tiled(1);
    pull(&mut world, 1, RIGHT, (-400, 0));
    pull(&mut world, 1, BOTTOM, (0, -300));
    open_at(&mut world, (900.0, 500.0));
    pull(&mut world, 2, TOP, (0, 300));
    let other = at(600, 300, 400, 300);
    assert_eq!(seen(&mut world).0, [at(0, 0, 600, 300), other]);
    world.act(MoveTile(1, Side::Right));
    assert_eq!(seen(&mut world).0, [at(400, 0, 600, 300), other]);
    // Pulling it leaves the other one alone.
    pull(&mut world, 1, LEFT, (-100, 0));
    assert_eq!(seen(&mut world).0, [at(300, 0, 700, 300), other]);
    world.act(MoveTile(1, Side::Left));
    assert_eq!(seen(&mut world).0, [at(0, 0, 700, 300), other]);
}

#[test]
fn a_tile_thats_too_big_for_an_empty_place_gets_what_fits() {
    // 1 is the left half, 2 is the lower right, and the upper right is empty.
    let mut world = tiled(2);
    pull(&mut world, 2, TOP, (0, 350));
    let other = at(500, 350, 500, 250);
    world.act(MoveTile(1, Side::Right));
    assert_eq!(seen(&mut world), (vec![at(500, 0, 500, 350), other], vec![LEFT_HALF]));
}

#[test]
fn two_tiles_that_trade_places_keep_their_sizes() {
    let mut world = tiled(2);
    pull(&mut world, 1, RIGHT, (200, 0));
    world.act(MoveTile(1, Side::Right));
    assert_eq!(seen(&mut world), (vec![at(300, 0, 700, 600), at(0, 0, 300, 600)], vec![]));
}

#[test]
fn a_minimised_tile_still_has_a_place_after_another_one_moved() {
    let mut world = tiled(2);
    world.act(Minimise(2));
    draw(&mut world);
    pull(&mut world, 1, RIGHT, (-400, 0));
    world.act(MoveTile(1, Side::Right));
    assert_eq!(seen(&mut world), (vec![at(400, 0, 600, 600)], vec![at(0, 0, 400, 600)]));
    world.act(BringBackLast);
    assert_eq!(seen(&mut world).0.len(), 2);
    assert_eq!(world.shape(2), Shape::Tiled);
}

#[test]
fn a_minimised_tile_never_comes_back_as_a_sliver() {
    // 1 and 2 share the left. 2 is minimised with its place in what's empty, and that's pulled away.
    let mut world = tiled(2);
    pull(&mut world, 2, BOTTOM, (0, -300));
    world.act(Minimise(2));
    draw(&mut world);
    pull(&mut world, 1, RIGHT, (480, 0));
    world.act(BringBackLast);
    let (tiles, _) = seen(&mut world);
    assert!(tiles.iter().all(|tile| tile.width >= 160 && tile.height >= 100), "{tiles:?}");
}

#[test]
fn empty_places_next_to_each_other_are_one() {
    // 1 is 300 wide on the left, 2 is 300 wide on the right.
    let mut world = tiled(1);
    pull(&mut world, 1, RIGHT, (-700, 0));
    open(&mut world);
    pull(&mut world, 2, RIGHT, (-400, 0));
    world.act(MoveTile(2, Side::Right));
    // 1 is small, but it's empty next to it. So 2 doesn't get bigger for it, and the next one gets all that's empty.
    world.happens(Closed(1));
    assert_eq!(seen(&mut world), (vec![at(700, 0, 300, 600)], vec![at(0, 0, 700, 600)]));
    open(&mut world);
    assert_eq!(seen(&mut world), (vec![at(700, 0, 300, 600), at(0, 0, 700, 600)], vec![]));
}

/// Press an arrow and hold it, so that it happens this many times.
fn press(world: &mut World, id: u64, side: Side, times: usize) {
    for time in 0..times {
        world.act(Resize { window: id, side, held: time > 0 });
        draw(world);
    }
}

#[test]
fn between_two_tiles_the_line_goes_where_the_arrow_points() {
    for id in [1, 2] {
        let mut world = tiled(2);
        press(&mut world, id, Side::Right, 2);
        assert_eq!(seen(&mut world), (vec![at(0, 0, 580, 600), at(580, 0, 420, 600)], vec![]));
        press(&mut world, id, Side::Left, 3);
        assert_eq!(seen(&mut world), (vec![at(0, 0, 460, 600), at(460, 0, 540, 600)], vec![]));
        // One above the other it's the same.
        let mut world = tiled(2);
        world.act(TurnSplit(1));
        press(&mut world, id, Side::Bottom, 1);
        assert_eq!(seen(&mut world), (vec![at(0, 0, 1000, 340), at(0, 340, 1000, 260)], vec![]));
    }
}

#[test]
fn with_the_arrows_an_edge_of_the_screen_leaves_empty_space() {
    // The first time there's room for a window at once, and after that it goes in small steps.
    let mut world = tiled(1);
    press(&mut world, 1, Side::Left, 1);
    assert_eq!(seen(&mut world), (vec![at(0, 0, 840, 600)], vec![at(840, 0, 160, 600)]));
    press(&mut world, 1, Side::Left, 2);
    press(&mut world, 1, Side::Top, 2);
    assert_eq!(seen(&mut world).0, [at(0, 0, 760, 460)]);
    // It stops at the edge, however long you hold it, and the other side stays where it is.
    press(&mut world, 1, Side::Right, 20);
    press(&mut world, 1, Side::Bottom, 20);
    assert_eq!(seen(&mut world), (vec![ALL], vec![]));
    // And it never gets too small.
    press(&mut world, 1, Side::Left, 50);
    press(&mut world, 1, Side::Top, 50);
    assert_eq!(seen(&mut world).0, [at(0, 0, 160, 100)]);
}

#[test]
fn the_same_edge_moves_until_you_let_go_of_the_key() {
    // 300 wide, somewhere between two empty places.
    let start = || {
        let mut world = tiled(1);
        pull(&mut world, 1, RIGHT, (-300, 0));
        pull(&mut world, 1, LEFT, (400, 0));
        assert_eq!(seen(&mut world).0, [at(400, 0, 300, 600)]);
        world
    };
    let mut world = start();
    press(&mut world, 1, Side::Right, 20);
    assert_eq!(seen(&mut world).0, [at(400, 0, 600, 600)]);
    press(&mut world, 1, Side::Left, 1);
    // It's what it was before the last step.
    assert_eq!(seen(&mut world).0, [at(400, 0, 420, 600)]);
    // After letting go it's the one that isn't at the edge of the screen.
    let mut world = start();
    press(&mut world, 1, Side::Right, 20);
    world.act(EndPath);
    press(&mut world, 1, Side::Left, 1);
    assert_eq!(seen(&mut world).0, [at(360, 0, 640, 600)]);
    // So it is when the window moved meanwhile.
    let mut world = tiled(1);
    press(&mut world, 1, Side::Left, 5);
    world.act(MoveTile(1, Side::Right));
    press(&mut world, 1, Side::Left, 1);
    assert_eq!(seen(&mut world).0, [at(280, 0, 720, 600)]);
}

#[test]
fn the_arrows_resize_a_floating_window_but_not_one_that_covers_the_others() {
    let mut world = world();
    let id = open(&mut world);
    assert_eq!(world.shown(id), Some(at(200, 105, 600, 390)));
    press(&mut world, id, Side::Left, 2);
    press(&mut world, id, Side::Bottom, 1);
    assert_eq!(world.shown(id), Some(at(200, 105, 520, 430)));
    // Until the edge of the screen, and never too small.
    press(&mut world, id, Side::Right, 50);
    press(&mut world, id, Side::Bottom, 50);
    assert_eq!(world.shown(id), Some(at(200, 105, 800, 495)));
    press(&mut world, id, Side::Left, 50);
    press(&mut world, id, Side::Top, 50);
    assert_eq!(world.shown(id), Some(at(200, 105, 160, 100)));
    for cover in [Maximise, Fullscreen] {
        world.act(cover(id, true));
        press(&mut world, id, Side::Right, 3);
        world.act(cover(id, false));
        draw(&mut world);
        assert_eq!(world.shown(id), Some(at(200, 105, 160, 100)));
    }
}

#[test]
fn pulling_one_edge_never_moves_the_other_one() {
    // Something empty on every side of it.
    let mut world = tiled(1);
    pull(&mut world, 1, RIGHT_BOTTOM, (-300, -200));
    pull(&mut world, 1, LEFT_TOP, (300, 200));
    assert_eq!(seen(&mut world).0, [at(300, 200, 400, 200)]);
    for (edges, by, place) in [
        (RIGHT, (100, 0), at(300, 200, 500, 200)),
        (LEFT, (-100, 0), at(200, 200, 600, 200)),
        (BOTTOM, (0, 50), at(200, 200, 600, 250)),
        (TOP, (0, 50), at(200, 250, 600, 200)),
        (RIGHT_BOTTOM, (-200, -50), at(200, 250, 400, 150)),
    ] {
        pull(&mut world, 1, edges, by);
        assert_eq!(seen(&mut world).0, [place], "{edges:?}");
    }
    // Between two windows too: 1 has something empty on its left, and 2 is on its right.
    let mut world = tiled(2);
    pull(&mut world, 1, LEFT, (200, 0));
    pull(&mut world, 1, RIGHT, (100, 0));
    assert_eq!(seen(&mut world), (vec![at(200, 0, 400, 600), at(600, 0, 400, 600)], vec![at(0, 0, 200, 600)]));
}

#[test]
fn from_a_full_screen_every_arrow_makes_room_behind_it() {
    let start = [
        (Side::Left, at(0, 0, 840, 600), at(840, 0, 160, 600)),
        (Side::Right, at(160, 0, 840, 600), at(0, 0, 160, 600)),
        (Side::Top, at(0, 0, 1000, 500), at(0, 500, 1000, 100)),
        (Side::Bottom, at(0, 100, 1000, 500), at(0, 0, 1000, 100)),
    ];
    for (side, tile, empty) in start {
        let mut world = tiled(1);
        press(&mut world, 1, side, 1);
        assert_eq!(seen(&mut world), (vec![tile], vec![empty]), "{side:?}");
        // The opposite arrow takes it back, and stops there for as long as you hold it.
        press(&mut world, 1, side.opposite(), 20);
        assert_eq!(seen(&mut world), (vec![ALL], vec![]), "{side:?}");
        // Pressed again, it makes room on the other side. You needn't let go of Super for that.
        press(&mut world, 1, side.opposite(), 1);
        let other = start.iter().find(|(other, ..)| *other == side.opposite()).unwrap();
        assert_eq!(seen(&mut world), (vec![other.1], vec![other.2]), "{side:?}");
    }
    // One of two next to each other has its full height too.
    let mut world = tiled(2);
    press(&mut world, 2, Side::Bottom, 3);
    assert_eq!(seen(&mut world), (vec![LEFT_HALF, at(500, 180, 500, 420)], vec![at(500, 0, 500, 180)]));
    press(&mut world, 2, Side::Top, 1);
    assert_eq!(seen(&mut world).0[1], at(500, 140, 500, 460));
}

#[test]
fn a_line_that_you_drag_there_and_back_changes_nothing() {
    let mut world = tiled(1);
    pull(&mut world, 1, RIGHT, (-700, 0));
    open(&mut world);
    pull(&mut world, 2, RIGHT, (-400, 0));
    world.act(MoveTile(2, Side::Right));
    let before = seen(&mut world);
    hold(&mut world, GrabEdges(2, LEFT, (700.0, 300.0)));
    for x in [310.0, 700.0] {
        hold(&mut world, DragTo((x, 300.0)));
    }
    world.act(LetGo);
    assert_eq!(seen(&mut world), before);
}

#[test]
fn a_window_fills_an_empty_strip_next_to_two_tiles() {
    let mut world = tiled(2);
    world.act(TurnSplit(1));
    draw(&mut world);
    (1..=2).for_each(|id| pull(&mut world, id, LEFT, (200, 0)));
    let new = open(&mut world);
    assert_eq!(world.shown(new), Some(at(0, 0, 200, 600)));
}

#[test]
fn with_the_arrows_you_can_take_back_what_you_did_too() {
    // 1 is 300 wide on the left, 2 on the right, and it's empty between them.
    for (id, there, back) in [(1, Side::Right, Side::Left), (2, Side::Left, Side::Right)] {
        for times in 1..15 {
            let mut world = tiled(1);
            pull(&mut world, 1, RIGHT, (-700, 0));
            open(&mut world);
            pull(&mut world, 2, RIGHT, (-400, 0));
            world.act(MoveTile(2, Side::Right));
            let before = seen(&mut world);
            assert_eq!(before.1, [at(300, 0, 400, 600)]);
            // The way there can be shorter: at the end nothing moves any more, and then that doesn't count.
            let mut steps = vec![before.clone()];
            for _ in 0..times {
                world.act(Resize { window: id, side: there, held: false });
                let now = seen(&mut world);
                if steps.last() != Some(&now) {
                    steps.push(now);
                }
            }
            for step in steps.iter().rev().skip(1) {
                world.act(Resize { window: id, side: back, held: false });
                assert_eq!(seen(&mut world), *step, "{id}, {times} times");
            }
        }
    }
}
