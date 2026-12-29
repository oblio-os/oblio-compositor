//! Dragging a window against an edge of the screen: a half, a quarter, or maximised. And where the others go.

mod common;
use common::*;
use oblio_world::{DesktopNumber, Drawn, Place, Shape, World};

const fn at(x: i32, y: i32, width: i32, height: i32) -> Place {
    Place { x, y, width, height }
}

const ALL: Place = at(0, 0, 1000, 600);
const LEFT_HALF: Place = at(0, 0, 500, 600);
const RIGHT_HALF: Place = at(500, 0, 500, 600);
const UPPER_LEFT: Place = at(0, 0, 500, 300);
const LOWER_LEFT: Place = at(0, 300, 500, 300);
const UPPER_RIGHT: Place = at(500, 0, 500, 300);
const LOWER_RIGHT: Place = at(500, 300, 500, 300);

/// Where the mouse is for each of them.
const ON_THE_LEFT: (f64, f64) = (0.0, 300.0);
const ON_THE_RIGHT: (f64, f64) = (999.0, 300.0);
const AT_THE_TOP: (f64, f64) = (500.0, 0.0);

/// This many tiles without gaps, so that the numbers are easy, and then a window that floats: the last one. After that new windows are
/// tiles again, so a tile that you drag stays one.
fn tiles_and_a_floating_one(tiles: u64) -> (World, u64) {
    let mut world = world();
    choose(&mut world, |choices| (choices.sizes.inner_gap, choices.sizes.outer_gap) = (0, 0));
    world.act(SwitchMode);
    (0..tiles).for_each(|_| _ = open_at(&mut world, LOW_RIGHT));
    world.act(SwitchMode);
    let floating = open(&mut world);
    world.act(SwitchMode);
    (world, floating)
}

/// Drag it here and let go. Returns the place that it was going to get, just before that.
fn drop_at(world: &mut World, id: u64, mouse: (f64, f64)) -> Option<Place> {
    hold(world, Grab(id, MIDDLE));
    // On its way it comes loose, if it was a tile.
    hold(world, DragTo((510.0, 310.0)));
    hold(world, DragTo(mouse));
    let landing = world.landing();
    world.act(LetGo);
    draw(world);
    landing
}

fn shown(world: &World) -> Vec<Place> {
    (1..100).filter(|id| world.on_screen().contains(id)).map(|id| world.shown(id).unwrap()).collect()
}

#[test]
fn the_sides_are_halves_and_near_a_corner_its_a_quarter() {
    for (mouse, part) in [
        ((0.0, 300.0), LEFT_HALF),
        ((19.0, 151.0), LEFT_HALF),
        ((0.0, 449.0), LEFT_HALF),
        ((999.0, 300.0), RIGHT_HALF),
        ((980.0, 200.0), RIGHT_HALF),
        ((0.0, 149.0), UPPER_LEFT),
        ((0.0, 0.0), UPPER_LEFT),
        ((5.0, 450.0), LOWER_LEFT),
        ((0.0, 599.0), LOWER_LEFT),
        ((999.0, 0.0), UPPER_RIGHT),
        ((990.0, 599.0), LOWER_RIGHT),
    ] {
        let (mut world, id) = tiles_and_a_floating_one(0);
        assert_eq!(drop_at(&mut world, id, mouse), Some(part), "{mouse:?}");
        assert_eq!((world.shown(id), world.shape(id)), (Some(part), Shape::Tiled), "{mouse:?}");
    }
    // Anywhere else it just floats, also at the bottom.
    for mouse in [(20.0, 300.0), (979.0, 300.0), (500.0, 20.0), (500.0, 599.0)] {
        let (mut world, id) = tiles_and_a_floating_one(0);
        assert_eq!(drop_at(&mut world, id, mouse), None, "{mouse:?}");
        assert_eq!(world.shape(id), Shape::Normal);
    }
}

#[test]
fn the_top_maximises_and_the_window_stays_what_it_was() {
    let (mut world, id) = tiles_and_a_floating_one(2);
    // A floating one goes back to where it was before you dragged it.
    let before = shown(&world);
    assert_eq!(drop_at(&mut world, id, AT_THE_TOP), Some(ALL));
    assert_eq!((world.shape(id), world.shown(id)), (Shape::Maximised, Some(ALL)));
    world.act(Maximise(id, false));
    draw(&mut world);
    assert_eq!((world.shape(id), shown(&world)), (Shape::Normal, before));

    // And a tile to exactly its own tile, also with sizes of your own.
    world.happens(Closed(id));
    pull(&mut world, 1, RIGHT, (130, 0));
    pull(&mut world, 1, BOTTOM, (0, -200));
    let before = (shown(&world), world.empty_places());
    for tile in [1, 2] {
        world.act(Use(tile));
        assert_eq!(drop_at(&mut world, tile, AT_THE_TOP), Some(ALL));
        assert_eq!(world.shape(tile), Shape::Maximised);
        world.act(Maximise(tile, false));
        draw(&mut world);
        assert_eq!((shown(&world), world.empty_places()), before, "for {tile}");
    }
}

#[test]
fn for_a_half_the_others_go_to_the_other_half() {
    // Two next to each other go one above the other, and don't become strips.
    for (mouse, half, others) in
        [(ON_THE_LEFT, LEFT_HALF, [UPPER_RIGHT, LOWER_RIGHT]), (ON_THE_RIGHT, RIGHT_HALF, [UPPER_LEFT, LOWER_LEFT])]
    {
        let (mut world, id) = tiles_and_a_floating_one(2);
        drop_at(&mut world, id, mouse);
        assert_eq!(shown(&world), [others[0], others[1], half]);
        assert_eq!(world.empty_places(), []);
    }
    // One gets all of it.
    let (mut world, id) = tiles_and_a_floating_one(1);
    drop_at(&mut world, id, ON_THE_LEFT);
    assert_eq!(shown(&world), [RIGHT_HALF, LEFT_HALF]);
    // 1 is on the left, 2 on the right above 3.
    let (mut world, id) = tiles_and_a_floating_one(3);
    drop_at(&mut world, id, ON_THE_LEFT);
    assert_eq!(shown(&world), [UPPER_RIGHT, at(500, 300, 250, 300), at(750, 300, 250, 300), LEFT_HALF]);
}

#[test]
fn what_was_empty_between_the_others_isnt_after_it() {
    // 1 is small in the upper left, and 2 is on the right. Both have something empty under them.
    let (mut world, id) = tiles_and_a_floating_one(2);
    pull(&mut world, 1, BOTTOM, (0, -400));
    pull(&mut world, 2, BOTTOM, (0, -200));
    drop_at(&mut world, id, ON_THE_LEFT);
    assert_eq!(shown(&world), [UPPER_RIGHT, LOWER_RIGHT, LEFT_HALF]);
    assert_eq!(world.empty_places(), []);
}

#[test]
fn a_quarter_moves_only_what_is_in_that_half() {
    // 1 is on the left, 2 on the right.
    for (mouse, quarter, left, right) in [
        ((0.0, 0.0), UPPER_LEFT, LOWER_LEFT, RIGHT_HALF),
        ((0.0, 599.0), LOWER_LEFT, UPPER_LEFT, RIGHT_HALF),
        ((999.0, 0.0), UPPER_RIGHT, LEFT_HALF, LOWER_RIGHT),
        ((999.0, 599.0), LOWER_RIGHT, LEFT_HALF, UPPER_RIGHT),
    ] {
        let (mut world, id) = tiles_and_a_floating_one(2);
        drop_at(&mut world, id, mouse);
        assert_eq!((shown(&world), world.empty_places()), (vec![left, right, quarter], vec![]), "{mouse:?}");
    }
    // 1 is on the left, 2 on the right above 3. Those two share the quarter that's left, and 1 stays.
    let (mut world, id) = tiles_and_a_floating_one(3);
    drop_at(&mut world, id, (999.0, 0.0));
    assert_eq!(shown(&world), [LEFT_HALF, at(500, 300, 250, 300), at(750, 300, 250, 300), UPPER_RIGHT]);
    // On the other side they stay exactly as they are, with sizes of their own and what's empty.
    let (mut world, id) = tiles_and_a_floating_one(3);
    pull(&mut world, 2, BOTTOM, (0, 70));
    pull(&mut world, 3, RIGHT, (-200, 0));
    let before = shown(&world);
    drop_at(&mut world, id, (0.0, 0.0));
    assert_eq!(shown(&world), [LOWER_LEFT, before[1], before[2], UPPER_LEFT]);
}

#[test]
fn next_to_a_quarter_one_that_had_everything_gets_the_other_half() {
    let (mut world, id) = tiles_and_a_floating_one(1);
    drop_at(&mut world, id, (0.0, 0.0));
    assert_eq!((shown(&world), world.empty_places()), (vec![RIGHT_HALF, UPPER_LEFT], vec![LOWER_LEFT]));
    // So four corners are four drags.
    for corner in [(0.0, 599.0), (999.0, 0.0)] {
        let new = open(&mut world);
        drop_at(&mut world, new, corner);
    }
    assert_eq!(shown(&world), [LOWER_RIGHT, UPPER_LEFT, LOWER_LEFT, UPPER_RIGHT]);
}

#[test]
fn where_its_empty_nobody_moves() {
    // 1 is 300 wide on the right.
    let (mut world, id) = tiles_and_a_floating_one(1);
    pull(&mut world, 1, LEFT, (700, 0));
    drop_at(&mut world, id, ON_THE_LEFT);
    assert_eq!(
        (shown(&world), world.empty_places()),
        (vec![at(700, 0, 300, 600), LEFT_HALF], vec![at(500, 0, 200, 600)])
    );
}

#[test]
fn a_tile_can_go_to_an_edge_too() {
    // Its own size doesn't matter there: that's the difference with letting go of it anywhere else.
    let (mut world, id) = tiles_and_a_floating_one(2);
    world.happens(Closed(id));
    pull(&mut world, 1, RIGHT, (-200, 0));
    drop_at(&mut world, 1, ON_THE_RIGHT);
    assert_eq!(shown(&world), [RIGHT_HALF, LEFT_HALF]);
    drop_at(&mut world, 1, (999.0, 0.0));
    assert_eq!(shown(&world), [UPPER_RIGHT, LEFT_HALF]);
}

#[test]
fn the_edge_where_you_grab_a_window_counts_only_when_you_come_back_to_it() {
    let (mut world, id) = tiles_and_a_floating_one(1);
    drag(&mut world, id, (-200, 0));
    draw(&mut world);
    let start = (5.0, 300.0);
    // A click, and moving it a bit along the edge.
    for to in [start, (3.0, 320.0)] {
        hold(&mut world, Grab(id, start));
        hold(&mut world, DragTo(to));
        assert_eq!(world.landing(), None);
        world.act(LetGo);
        assert_eq!(world.shape(id), Shape::Normal);
    }
    // To the corner is another part, and there and back counts too.
    hold(&mut world, Grab(id, start));
    hold(&mut world, DragTo((5.0, 20.0)));
    assert_eq!(world.landing(), Some(UPPER_LEFT));
    hold(&mut world, DragTo(MIDDLE));
    hold(&mut world, DragTo(start));
    assert_eq!(world.landing(), Some(LEFT_HALF));
}

#[test]
fn a_window_that_left_your_hand_lands_nowhere() {
    let away: [fn(&mut World, u64); 3] = [
        |world, _| world.act(GoTo(DesktopNumber(2))),
        |world, id| world.act(Minimise(id)),
        |world, id| world.happens(Closed(id)),
    ];
    for away in away {
        let (mut world, id) = tiles_and_a_floating_one(1);
        hold(&mut world, Grab(id, MIDDLE));
        hold(&mut world, DragTo(ON_THE_LEFT));
        away(&mut world, id);
        assert_eq!(world.landing(), None);
        world.act(LetGo);
        draw(&mut world);
        assert_eq!((world.shown(1), world.shape(id)), (Some(ALL), Shape::Normal));
    }
}

#[test]
fn a_minimised_tile_still_comes_back_as_a_tile() {
    for mouse in [ON_THE_LEFT, ON_THE_RIGHT, (0.0, 0.0), (999.0, 599.0)] {
        for minimised in [1, 2, 3] {
            let (mut world, id) = tiles_and_a_floating_one(3);
            world.act(Minimise(minimised));
            draw(&mut world);
            drop_at(&mut world, id, mouse);
            world.act(BringBackLast);
            draw(&mut world);
            let tiles: Vec<Place> = shown(&world).into_iter().chain(world.empty_places()).collect();
            assert_eq!(tiles.iter().map(|tile| tile.width * tile.height).sum::<i32>(), 1000 * 600, "{tiles:?}");
            assert!(tiles.iter().all(|tile| tile.width >= 160 && tile.height >= 100), "{mouse:?}: {tiles:?}");
        }
    }
}

/// The app has a new picture for what we asked. You see it at once, unless it waits for others.
fn app_draws(world: &mut World, id: u64, ready: &mut Vec<u64>) {
    let Some(deal) = world.deal(id) else { return };
    if world.has_ready(id, deal) {
        ready.push(id);
    } else {
        world.learn(id, (0, 0), Some(Drawn { deal, size: deal.room }));
    }
}

/// Everything is ready, or time is up: you see the change, with the pictures that waited for it.
fn change(world: &mut World, ready: &mut Vec<u64>) {
    let deals: Vec<_> = ready.drain(..).map(|id| (id, world.deal(id).unwrap())).collect();
    world.show_change();
    for (id, deal) in deals {
        world.learn(id, (0, 0), Some(Drawn { deal, size: deal.room }));
    }
    world.start_change();
}

#[test]
fn after_you_let_go_it_stays_in_your_hand_until_its_in_its_place() {
    let edges = [ON_THE_LEFT, ON_THE_RIGHT, AT_THE_TOP, (0.0, 0.0), (0.0, 599.0), (999.0, 0.0), (999.0, 599.0)];
    // Also in the middle, on another tile: there it was right already, or it seemed so.
    for mouse in edges.into_iter().chain([(300.0, 200.0)]) {
        for (dragged, slow) in [(4, false), (4, true), (1, false), (1, true), (2, false), (3, false)] {
            // The apps draw in this order.
            for order in [[1, 2, 3, 4], [4, 3, 2, 1], [2, 4, 1, 3]] {
                let (mut world, _) = tiles_and_a_floating_one(3);
                hold(&mut world, Grab(dragged, MIDDLE));
                hold(&mut world, DragTo((510.0, 310.0)));
                if slow {
                    // The others fill its place, but its own app hasn't drawn what we asked when you let go of it already.
                    world.start_change();
                    let mut ready = Vec::new();
                    order.into_iter().filter(|id| *id != dragged).for_each(|id| app_draws(&mut world, id, &mut ready));
                    change(&mut world, &mut ready);
                } else {
                    draw(&mut world);
                }
                hold(&mut world, DragTo(mouse));
                let what = format!("{dragged} to {mouse:?}, slow {slow}, order {order:?}");
                let all = |world: &World| [1, 2, 3, 4].map(|id| world.shown(id));
                let before = all(&world);
                assert!(before.iter().all(Option::is_some), "{what}");
                world.act(LetGo);
                world.start_change();

                let (mut pictures, mut ready) = (vec![all(&world)], Vec::new());
                for id in order {
                    app_draws(&mut world, id, &mut ready);
                    if world.change_is_ready() {
                        change(&mut world, &mut ready);
                    }
                    pictures.push(all(&world));
                }
                draw(&mut world);
                pictures.push(all(&world));
                // Nobody is ever anywhere else than before and after it, and each goes only once.
                for (at, before) in before.into_iter().enumerate() {
                    let places: Vec<_> = pictures.iter().map(|all| all[at]).collect();
                    let moved = places.iter().position(|place| *place != before).unwrap_or(places.len());
                    let last = places.last().copied().flatten();
                    let of = at + 1;
                    assert!(
                        places[moved..].iter().all(|place| *place == last),
                        "{what}: {of} from {before:?}: {places:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn it_gets_exactly_what_the_outline_showed() {
    let mut random = 7_u64;
    let mut next = |below: u64| {
        random = random.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (random >> 33) % below
    };
    for _ in 0..1500 {
        let (mut world, id) = tiles_and_a_floating_one(next(5));
        choose(&mut world, |choices| {
            (choices.sizes.inner_gap, choices.sizes.outer_gap) = [(0, 0), (10, 20), (7, 3)][next(3) as usize]
        });
        draw(&mut world);
        for _ in 0..next(6) {
            let (some, by) = (1 + next(4), (next(900) as i32 - 450, next(500) as i32 - 250));
            if world.shape(some) == Shape::Tiled {
                pull(&mut world, some, [LEFT, RIGHT, TOP, BOTTOM][next(4) as usize], by);
            }
        }
        let dragged = if next(2) == 0 { id } else { 1 };
        world.act(Use(dragged));
        let mouse = ([0.0, 999.0][next(2) as usize], next(600) as f64);
        let outline = drop_at(&mut world, dragged, mouse).unwrap();
        assert_eq!(world.shown(dragged), Some(outline), "{:?}", shown(&world));
    }
    // Like when a strip would be left that's too small for any window: then the other one gets that.
    let (mut world, id) = tiles_and_a_floating_one(1);
    pull(&mut world, 1, LEFT, (560, 0));
    drop_at(&mut world, id, ON_THE_LEFT);
    assert_eq!(shown(&world), [RIGHT_HALF, LEFT_HALF]);
}
