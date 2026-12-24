// What's in front of what: tiles at the back, then a maximised window, then the floating ones, and a fullscreen one before all. And
// who makes way for the window that you use.
mod common;
use common::*;
use oblio_world::{DesktopNumber, Drawn, Place, Shape, World};

/// What all tiles together take on this screen, and so a maximised window too.
const TILED_SPACE: Place = Place { x: 20, y: 20, width: 960, height: 560 };

/// These windows, in the order that they opened: true is a tile. The last one is in use.
fn windows(tiled: &[bool]) -> World {
    let mut world = world();
    for tile in tiled {
        add(&mut world, *tile);
    }
    world
}

fn add(world: &mut World, tile: bool) -> u64 {
    let id = open(world);
    if (world.shape(id) == Shape::Tiled) != tile {
        world.switch_tiled(id);
    }
    draw(world);
    id
}

/// A window that arrives as a tile, or floating. That's another way than switching it after it came.
fn arrive(world: &mut World, tile: bool) -> u64 {
    if tile {
        world.switch_mode();
    }
    let id = open(world);
    if tile {
        world.switch_mode();
    }
    id
}

fn own_shape(tile: bool) -> Shape {
    if tile { Shape::Tiled } else { Shape::Normal }
}

#[test]
fn a_maximised_window_is_over_the_tiles_and_under_the_floating_ones() {
    // 1 and 2 are tiles, 3 and 4 float.
    let mut world = windows(&[true, true, false, false]);
    assert_eq!(world.visible(), [4, 3, 2, 1]);
    for tile_or_floating in [1, 3] {
        world.use_window(tile_or_floating);
        world.maximise(tile_or_floating, true);
        draw(&mut world);
        assert_eq!(world.shown(tile_or_floating), Some(TILED_SPACE));
        let floating: Vec<u64> = [4, 3].into_iter().filter(|id| *id != tile_or_floating).collect();
        assert_eq!(world.visible(), [floating, vec![tile_or_floating]].concat());
        world.maximise(tile_or_floating, false);
        draw(&mut world);
    }
    // Using a tile doesn't bring it in front of what floats, and you can still click that.
    world.use_window(1);
    assert_eq!((world.last_used(), world.visible()), (Some(1), vec![3, 4, 1, 2]));
    let Place { x, y, .. } = world.place(3).unwrap();
    assert_eq!(world.window_at(x + 5, y + 5), Some(3));
    // Only a fullscreen one is over everything.
    world.fullscreen(1, true);
    draw(&mut world);
    assert_eq!((world.visible(), world.shown(1)), (vec![1], Some(world.screen())));
}

#[test]
fn only_a_new_tile_sends_a_maximised_window_back_to_its_place() {
    for tile in [true, false] {
        let mut world = windows(&[true, tile]);
        let floats_at = world.place(2);
        world.maximise(2, true);
        draw(&mut world);
        let new = arrive(&mut world, false);
        assert_eq!((world.shape(2), world.visible()), (Shape::Maximised, vec![new, 2]));
        let new = arrive(&mut world, true);
        assert_eq!((world.shape(2), world.shape(new)), (own_shape(tile), Shape::Tiled));
        assert!(tile || world.place(2) == floats_at);
    }
}

#[test]
fn the_next_one_that_you_maximise_takes_over() {
    for (first, second) in [(true, false), (false, false), (true, true), (false, true)] {
        let mut world = windows(&[true, first, second]);
        let before = world.place(2);
        world.use_window(2);
        world.maximise(2, true);
        draw(&mut world);
        world.use_window(3);
        world.maximise(3, true);
        draw(&mut world);
        assert_eq!((world.shape(2), world.place(2)), (own_shape(first), before), "{first} {second}");
        assert_eq!((world.shape(3), world.place(3)), (Shape::Maximised, Some(TILED_SPACE)));
        // One that floats is in front of it again.
        assert_eq!(world.visible(), if first { vec![3] } else { vec![2, 3] });
    }
}

#[test]
fn a_fullscreen_window_gets_maximised_whatever_appears() {
    for tile in [true, false] {
        let appear: [fn(&mut World) -> u64; 3] = [
            |world| arrive(world, false),
            |world| {
                world.use_window(1);
                1
            },
            |world| {
                world.bring_back_last();
                2
            },
        ];
        for appear in appear {
            // 1 and 2 float, and 2 is minimised.
            let mut world = windows(&[false, false, true, tile]);
            world.minimise(2);
            let before = world.place(4);
            world.switch_fullscreen(4);
            draw(&mut world);
            assert_eq!(world.visible(), [4]);
            let new = appear(&mut world);
            draw(&mut world);
            assert_eq!((world.shape(4), world.place(4)), (Shape::Maximised, Some(TILED_SPACE)));
            assert_eq!(world.visible().first(), Some(&new));
            // And from there it goes back like any other.
            world.maximise(4, false);
            assert_eq!((world.shape(4), world.place(4)), (own_shape(tile), before));
        }
        // A tile would be behind it then, so it goes all the way back.
        let mut world = windows(&[true, tile]);
        world.switch_fullscreen(2);
        draw(&mut world);
        arrive(&mut world, true);
        assert_eq!(world.shape(2), own_shape(tile));
    }
}

#[test]
fn a_fullscreen_window_that_gets_maximised_takes_over_from_the_one_that_was() {
    let mut world = windows(&[true, false]);
    world.use_window(1);
    world.maximise(1, true);
    world.use_window(2);
    world.fullscreen(2, true);
    draw(&mut world);
    // Until something appears, 1 is still maximised behind it.
    assert_eq!((world.shape(1), world.visible()), (Shape::Maximised, vec![2]));
    let new = arrive(&mut world, false);
    draw(&mut world);
    assert_eq!([1, 2].map(|id| world.shape(id)), [Shape::Tiled, Shape::Maximised]);
    assert_eq!(world.visible(), [new, 2]);
}

#[test]
fn using_a_tile_that_is_hidden_shows_it() {
    let mut world = windows(&[true, true]);
    world.maximise(2, true);
    draw(&mut world);
    world.use_previous();
    assert_eq!((world.last_used(), world.shape(2)), (Some(1), Shape::Tiled));
    // One that's minimised or on another desktop hides nothing, so it stays what it is.
    world.maximise(1, true);
    world.minimise(1);
    world.use_window(2);
    assert_eq!(world.shape(1), Shape::Maximised);
    world.bring_back_last();
    world.go_to(DesktopNumber(2));
    arrive(&mut world, true);
    assert_eq!(world.shape(1), Shape::Maximised);
}

#[test]
fn an_app_cant_hide_the_window_that_you_use() {
    let mut world = windows(&[true, true, true]);
    world.maximise(1, true);
    world.fullscreen(2, true);
    assert_eq!([1, 2, 3].map(|id| world.shape(id)), [Shape::Tiled; 3]);
    let mut world = windows(&[false, false]);
    world.fullscreen(1, true);
    draw(&mut world);
    assert_eq!((world.shape(1), world.visible()), (Shape::Maximised, vec![2, 1]));
}

/// This app has drawn what we asked, and the others not yet.
fn draws(world: &mut World, id: u64) {
    let deal = world.deal(id).unwrap();
    world.learn(id, (0, 0), Some(Drawn { deal, size: deal.room }));
}

#[test]
fn while_windows_change_nothing_disappears_for_a_moment() {
    // 1 floats and is maximised, 2 and 3 float over it.
    let mut world = windows(&[false, false, false]);
    world.use_window(1);
    world.maximise(1, true);
    draw(&mut world);
    world.use_window(2);
    world.maximise(2, true);
    // 1 is still big, and stays behind until it's small. 2 is still small, and in front.
    assert_eq!(world.visible(), [2, 3, 1]);
    draws(&mut world, 2);
    // Now you can't see 1, but it still has to draw. Only then it can be in front.
    assert_eq!((world.visible(), world.awake()), (vec![3, 2], vec![1, 2, 3]));
    draws(&mut world, 1);
    assert_eq!(world.visible(), [1, 3, 2]);
    // 3 becomes a tile, so 2 makes way. You keep seeing 3 while they draw.
    world.use_window(3);
    world.switch_tiled(3);
    assert_eq!(world.visible(), [3, 1, 2]);
    draw(&mut world);
    assert_eq!(world.visible(), [2, 1, 3]);
}

#[test]
fn a_slow_app_never_hides_what_you_use() {
    for tile in [true, false] {
        for change in [World::maximise, World::fullscreen] {
            let mut world = windows(&[true, true]);
            change(&mut world, 2, true);
            draw(&mut world);
            let new = arrive(&mut world, tile);
            // 2 draws nothing new, so it's still big.
            draws(&mut world, new);
            assert_eq!(world.visible().first(), Some(&new));
        }
    }
}

#[test]
fn a_hidden_tile_draws_its_new_size_first_and_then_rests() {
    // 1 is on the left, 2 on the right above 3.
    let mut world = world();
    for _ in 0..3 {
        arrive(&mut world, true);
    }
    world.maximise(3, true);
    draw(&mut world);
    assert_eq!(world.visible(), [3]);
    // 2 gets wider behind the maximised window. If it only drew that later, you'd see it stretched first.
    world.close(1);
    assert!(world.start_change());
    assert_eq!((world.visible(), world.awake()), (vec![3], vec![2, 3]));
    // Nobody waits for one that you can't see.
    assert!(world.change_is_ready());
    draw(&mut world);
    assert_eq!(world.awake(), [3]);
}

#[test]
fn whatever_you_do_the_order_is_right_and_you_see_what_you_use() {
    let mut world = windows(&[true, false, true]);
    let mut random = 7_u64;
    let mut next = |below: u64| {
        random = random.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (random >> 33) % below
    };
    let mut seen = [0; 4];
    for step in 0..6000 {
        let some = world.on_screen().get(next(5) as usize).copied();
        match (next(13), some) {
            (0, Some(id)) => world.close(id),
            (1, Some(id)) => world.minimise(id),
            (2, _) => world.bring_back_last(),
            (3, Some(id)) => world.switch_tiled(id),
            (4, Some(id)) => world.switch_maximised(id),
            (5, Some(id)) => world.switch_fullscreen(id),
            (6, Some(id)) => world.use_window(id),
            (7, _) => world.go_to(DesktopNumber(1 + next(2))),
            // An app may ask, whether you use it or not.
            (8, Some(id)) => world.maximise(id, true),
            (9, Some(id)) => world.fullscreen(id, true),
            _ if world.on_screen().len() < 8 => {
                arrive(&mut world, next(2) == 0);
            }
            _ => {}
        }
        draw(&mut world);
        let depth = |id: &u64| match world.shape(*id) {
            Shape::Fullscreen => 0,
            Shape::Normal => 1,
            Shape::Maximised => 2,
            Shape::Tiled => 3,
        };
        let (used, visible) = (world.on_screen(), world.visible());
        let depths: Vec<usize> = visible.iter().map(depth).collect();
        assert!(depths.is_sorted(), "step {step}: {depths:?}");
        assert!(used.first().is_none_or(|id| visible.contains(id)), "step {step}: {depths:?}");
        // Nothing is behind one that hides it, there's one maximised window at most, and you use the fullscreen one.
        let hides = depths.iter().position(|depth| [0, 2].contains(depth));
        assert!(hides.is_none_or(|at| at + 1 == depths.len()), "step {step}: {depths:?}");
        assert!(used.iter().filter(|id| depth(id) == 2).count() <= 1, "step {step}");
        assert!(used.iter().skip(1).all(|id| depth(id) != 0), "step {step}");
        depths.into_iter().for_each(|depth| seen[depth] += 1);
    }
    assert!(seen.iter().all(|times| *times > 500), "{seen:?}");
}
