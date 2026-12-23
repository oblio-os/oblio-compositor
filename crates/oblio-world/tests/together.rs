mod common;
use common::*;
use oblio_world::{Deal, Drawn, Place, Shape, Side, World};

fn tiled(windows: u64) -> World {
    let mut world = world();
    world.switch_mode();
    for _ in 0..windows {
        open(&mut world);
    }
    world
}

/// The app has a new picture for what we asked. You see it at once, unless it waits for others.
fn app_draws(world: &mut World, id: u64) {
    if let Some(deal) = world.deal(id)
        && !world.has_ready(id, deal)
    {
        world.learn(id, (0, 0), Some(Drawn { deal, size: deal.room }));
    }
}

/// Show the change, and with it the pictures that waited for it.
fn show(world: &mut World) {
    let ready: Vec<(u64, Option<Deal>)> = (1..1000).map(|id| (id, world.deal(id))).collect();
    for id in world.show_change() {
        if let Some((_, Some(deal))) = ready.iter().find(|(ready, _)| *ready == id) {
            world.learn(id, (0, 0), Some(Drawn { deal: *deal, size: deal.room }));
        }
    }
}

/// Where you see the tiles, also of windows that are gone but not filled in yet.
fn tiles_seen(world: &World) -> Vec<Place> {
    // Not one that floats now, but whose app is late and still draws a tile.
    let tile = |id: &u64| {
        world.frame_shown(*id).is_some_and(|frame| frame.shape == Shape::Tiled) && world.tile_shown(*id).is_some()
    };
    let there = world.on_screen().into_iter().filter(tile).filter_map(|id| world.shown(id));
    there.chain(world.leaving().into_iter().filter_map(|id| world.tile_shown(id))).collect()
}

#[test]
fn everything_changes_in_one_step_when_the_last_app_is_ready() {
    let mut world = tiled(2);
    let before = [1, 2].map(|id| world.shown(id));
    let new = open_undrawn(&mut world, MIDDLE);
    // Its app hasn't drawn anything, so nobody has to make room.
    assert!(!world.start_change());
    let deal = world.deal(new).unwrap();
    assert!(world.has_ready(new, deal));
    assert!(world.start_change() && !world.change_is_ready());
    assert_eq!([1, 2].map(|id| world.shown(id)), before);
    app_draws(&mut world, 2);
    assert!(world.change_is_ready());
    assert_eq!([1, 2, new].map(|id| world.shown(id)), [before[0], before[1], None]);
    show(&mut world);
    world.learn(new, (0, 0), Some(Drawn { deal, size: deal.room }));
    assert_eq!([2, new].map(|id| world.shown(id)), [place(505, 20, 475, 275), place(505, 305, 475, 275)]);
}

#[test]
fn a_closed_window_stays_until_its_tile_is_filled() {
    let mut world = tiled(2);
    let before = world.shown(1);
    world.close(2);
    assert!(world.start_change());
    assert_eq!((world.leaving(), world.shown(1), world.change_is_ready()), (vec![2], before, false));
    app_draws(&mut world, 1);
    show(&mut world);
    assert_eq!((world.leaving(), world.shown(1)), (vec![], place(20, 20, 960, 560)));
    // The last one leaves nothing to wait for.
    world.minimise(1);
    assert_eq!(world.leaving(), [1]);
    assert!(world.start_change() && world.change_is_ready());
    world.show_change();
    assert!(world.leaving().is_empty());
}

#[test]
fn a_tile_behind_a_window_that_goes_back_is_waited_for_too() {
    // 1 is a tile, and 2 floats and is maximised over it.
    let mut world = tiled(2);
    world.switch_tiled(2);
    world.maximise(2, true);
    draw(&mut world);
    assert_eq!(world.visible(), [2]);
    let new = open_undrawn(&mut world, MIDDLE);
    assert_eq!(world.shape(2), Shape::Normal);
    app_draws(&mut world, new);
    app_draws(&mut world, 2);
    // Now 1 has to make room, or you'd see it stretched.
    assert!(world.start_change() && !world.change_is_ready());
    app_draws(&mut world, 1);
    assert!(world.change_is_ready());
}

#[test]
fn what_you_do_during_a_change_is_the_next_one() {
    let mut world = tiled(2);
    world.switch_tiled(2);
    assert!(world.start_change());
    let asked = [1, 2].map(|id| world.deal(id));
    world.switch_tiled(2);
    assert_eq!([1, 2].map(|id| world.deal(id)), asked);
    [1, 2].into_iter().for_each(|id| app_draws(&mut world, id));
    assert!(world.change_is_ready());
    show(&mut world);
    assert_eq!(world.shown(1), place(20, 20, 960, 560));
    assert!(world.start_change());
}

#[test]
fn an_app_that_is_too_late_is_waited_for_only_once() {
    let mut world = tiled(3);
    world.close(3);
    assert!(world.start_change() && !world.change_is_ready());
    // Time is up: its old picture fills the new place.
    world.show_change();
    assert_eq!(world.shown(2), place(505, 20, 475, 560));
    pull_only(&mut world, 60);
    assert!(world.start_change() && !world.change_is_ready());
    app_draws(&mut world, 1);
    assert!(world.change_is_ready());
    show(&mut world);
    // It draws again, so from now on it counts again.
    app_draws(&mut world, 2);
    pull_only(&mut world, 60);
    assert!(world.start_change());
    app_draws(&mut world, 1);
    assert!(!world.change_is_ready());
}

fn pull_only(world: &mut World, by: i32) {
    let grip = world.grab_edges(1, RIGHT, (0.0, 0.0)).unwrap();
    world.drag(grip, (by.into(), 0.0));
}

#[test]
fn another_screen_size_never_waits() {
    let mut world = tiled(2);
    world.arrange((2000, 600), &[]);
    assert_eq!([1, 2].map(|id| world.shown(id)), [place(20, 20, 975, 560), place(1005, 20, 975, 560)]);
}

#[test]
fn whatever_happens_you_never_see_a_hole_or_an_overlap() {
    let mut world = tiled(1);
    let (inner, outer) = (world.sizes.inner_gap, world.sizes.outer_gap);
    let mut random = 7_u64;
    let mut next = |below: u64| {
        random = random.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (random >> 33) % below
    };
    let (mut changes, mut open_windows, mut held) = (0, 1..=1, None);
    for step in 0..20_000 {
        let some = world.on_screen().get(next(6) as usize).copied();
        let mouse = (next(1000) as f64, next(600) as f64);
        match (next(15), some) {
            (0, Some(id)) => world.close(id),
            (1, Some(id)) => world.minimise(id),
            (2, _) => world.bring_back_last(),
            (3, Some(id)) => world.switch_tiled(id),
            (4, Some(id)) => pull_an_edge(&mut world, id, next(400) as i32 - 200),
            (6, Some(id)) => world.turn_split(id),
            (7, Some(id)) => world.move_tile(id, [Side::Left, Side::Right, Side::Top, Side::Bottom][next(4) as usize]),
            (8, Some(id)) if held.is_none() => held = world.grab(id, mouse),
            (9, _) => held.take().into_iter().for_each(|grip| world.let_go(grip, mouse)),
            (10, _) => held = held.and_then(|grip| world.drag(grip, mouse)),
            (5, _) if world.on_screen().len() < 7 => open_windows = 1..=open_undrawn(&mut world, mouse),
            // Mostly the apps, in any order.
            _ => app_draws(&mut world, 1 + next(*open_windows.end())),
        }
        if world.change_is_ready() {
            show(&mut world);
            changes += u32::from(world.start_change());
        }
        let tiles = tiles_seen(&world);
        let mut covered = 0;
        for (at, a) in tiles.iter().enumerate() {
            for b in &tiles[at + 1..] {
                let sideways = (b.x - a.x - a.width).max(a.x - b.x - b.width);
                let up_down = (b.y - a.y - a.height).max(a.y - b.y - b.height);
                assert!(sideways.max(up_down) >= inner, "step {step}: {tiles:?}");
            }
            covered += (a.width + inner) * (a.height + inner);
        }
        let all = (1000 - 2 * outer + inner) * (600 - 2 * outer + inner);
        assert!(tiles.is_empty() || covered == all, "step {step}: {tiles:?}");
    }
    assert!(changes > 250, "{changes}");
}

fn pull_an_edge(world: &mut World, id: u64, by: i32) {
    if world.shape(id) == Shape::Tiled
        && let Some(grip) = world.grab_edges(id, world.edges_to_pull(id), (0.0, 0.0))
    {
        world.drag(grip, (by.into(), by.into()));
    }
}
