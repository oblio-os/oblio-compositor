mod common;
use common::*;
use oblio_world::{Deal, Drawn, Place, Shape, Side, World};

fn tiled(windows: u64) -> World {
    let mut world = world();
    world.act(SwitchMode);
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
    let ready: Vec<(u64, Option<Deal>)> = (1..3000).map(|id| (id, world.deal(id))).collect();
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
    // One that you see maximised has nothing in its own tile, but it's over all of them.
    let all = place(20, 20, 960, 560);
    let is_over_it = |id: &u64| {
        world.frame_shown(*id).is_some_and(|frame| frame.shape == Shape::Maximised) && world.shown(*id) == all
    };
    let behind_itself = world.visible().into_iter().filter(is_over_it).filter_map(|id| world.tile_shown(id));
    there.chain(behind_itself).chain(world.leaving().into_iter().filter_map(|id| world.tile_shown(id))).collect()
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
    // 2 is on the right above 3, and gets its place.
    let mut world = tiled(3);
    let before = world.shown(2);
    world.happens(Closed(3));
    assert!(world.start_change());
    assert_eq!((world.leaving(), world.shown(2), world.change_is_ready()), (vec![3], before, false));
    app_draws(&mut world, 2);
    show(&mut world);
    assert_eq!((world.leaving(), world.shown(2)), (vec![], place(505, 20, 475, 560)));
    // A big one leaves an empty place, so there's nothing to wait for. Neither is there after the last one.
    let leave: [fn(&mut World); 2] = [|world| world.happens(Closed(2)), |world| world.act(Minimise(1))];
    for (id, leave) in [2, 1].into_iter().zip(leave) {
        leave(&mut world);
        assert_eq!(world.leaving(), [id]);
        assert!(world.start_change() && world.change_is_ready());
        world.show_change();
        assert!(world.leaving().is_empty());
        assert_eq!(world.shown(1).filter(|_| id == 2), place(20, 20, 475, 560).filter(|_| id == 2));
    }
}

#[test]
fn a_tile_behind_a_window_that_goes_back_is_waited_for_too() {
    // 1 is a tile, and 2 floats and is maximised over it.
    let mut world = tiled(1);
    world.act(SwitchMode);
    open(&mut world);
    world.act(SwitchMode);
    world.act(Maximise(2, true));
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
    let mut world = tiled(3);
    world.act(SwitchTiled(3));
    assert!(world.start_change());
    let asked = [2, 3].map(|id| world.deal(id));
    world.act(SwitchTiled(3));
    assert_eq!([2, 3].map(|id| world.deal(id)), asked);
    [2, 3].into_iter().for_each(|id| app_draws(&mut world, id));
    assert!(world.change_is_ready());
    show(&mut world);
    assert_eq!(world.shown(2), place(505, 20, 475, 560));
    assert!(world.start_change());
}

#[test]
fn an_app_that_is_too_late_is_waited_for_only_once() {
    let mut world = tiled(3);
    world.happens(Closed(3));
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
    hold(world, GrabEdges(1, RIGHT, (0.0, 0.0)));
    world.act(DragTo((by.into(), 0.0)));
}

#[test]
fn another_screen_size_never_waits() {
    let mut world = tiled(2);
    arrange(&mut world, (2000, 600), &[]);
    assert_eq!([1, 2].map(|id| world.shown(id)), [place(20, 20, 975, 560), place(1005, 20, 975, 560)]);
}

#[test]
fn whatever_happens_you_never_see_a_hole_or_an_overlap() {
    let mut world = tiled(1);
    let (inner, outer) = (world.choices().sizes.inner_gap, world.choices().sizes.outer_gap);
    let mut random = 7_u64;
    let mut next = |below: u64| {
        random = random.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (random >> 33) % below
    };
    let (mut changes, mut open_windows) = (0, 1..=1);
    // The empty places that belong to the tiles you see, and to the ones that come next.
    let (mut empty, mut next_empty, mut holes) = (Vec::new(), None, 0);
    for step in 0..20_000 {
        let some = world.on_screen().get(next(6) as usize).copied();
        let mouse = (next(1000) as f64, next(600) as f64);
        match (next(15), some) {
            (0, Some(id)) => world.happens(Closed(id)),
            (1, Some(id)) => world.act(Minimise(id)),
            (2, _) => world.act(BringBackLast),
            (3, Some(id)) => world.act(SwitchTiled(id)),
            (4, Some(id)) => pull_an_edge(&mut world, id, next(4), next(400) as i32 - 200),
            (6, Some(id)) => world.act(TurnSplit(id)),
            (7, Some(id)) => {
                world.act(MoveTile(id, [Side::Left, Side::Right, Side::Top, Side::Bottom][next(4) as usize]))
            }
            (8, Some(id)) if world.holding().is_none() => world.act(Grab(id, mouse)),
            (9, _) => {
                // Now and then against the left or right edge, or at the top.
                let mouse = [mouse, mouse, (0.0, mouse.1), (999.0, mouse.1), (mouse.0, 0.0)][next(5) as usize];
                world.act(DragTo(mouse));
                world.act(LetGo);
            }
            (10, _) => world.act(DragTo(mouse)),
            (5, _) if world.on_screen().len() < 7 => open_windows = 1..=open_undrawn(&mut world, mouse),
            (13, Some(id)) if mouse.0 < 400.0 => {
                world.act(Resize {
                    window: id,
                    side: [Side::Left, Side::Right, Side::Top, Side::Bottom][mouse.1 as usize % 4],
                    held: mouse.0 < 200.0,
                });
            }
            (14, _) if mouse.0 < 100.0 => world.act(FillUp),
            // Mostly the apps, in any order.
            _ => app_draws(&mut world, 1 + next(*open_windows.end())),
        }
        if world.change_is_ready() {
            show(&mut world);
            empty = next_empty.take().unwrap_or(empty);
            if world.start_change() {
                (changes, next_empty) = (changes + 1, Some(world.empty_places()));
            }
        }
        holes += u32::from(!empty.is_empty());
        let seen = tiles_seen(&world);
        let tiles: Vec<Place> = seen.iter().copied().chain(empty.iter().copied()).collect();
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
        assert!(seen.is_empty() || covered == all, "step {step}: {tiles:?}");
    }
    assert!(changes > 250 && holes > 1000, "{changes} {holes}");
}

fn pull_an_edge(world: &mut World, id: u64, edge: u64, by: i32) {
    if world.shape(id) == Shape::Tiled {
        world.act(GrabEdges(id, [LEFT, RIGHT, TOP, BOTTOM][edge as usize], (0.0, 0.0)));
        world.act(DragTo((by.into(), by.into())));
        world.act(LetGo);
    }
}

#[test]
fn a_picture_for_an_older_change_holds_nobody_up() {
    let mut world = tiled(2);
    pull_only(&mut world, 60);
    assert!(world.start_change());
    let old = world.deal(2).unwrap();
    // Its app was too late.
    world.show_change();
    pull_only(&mut world, 60);
    assert!(world.start_change());
    app_draws(&mut world, 1);
    assert!(world.change_is_ready());
    assert!(!world.has_ready(2, old));
    assert!(world.change_is_ready());
}
