// Going from window to window with the arrows.
mod common;
use common::*;
use oblio_world::{
    DesktopNumber, Place, Shape,
    Side::{self, Bottom, Left, Right, Top},
    World,
};

/// 1 on the left, 2 on the right above 3. Window 3 is in use.
fn three_tiles() -> World {
    let mut world = world();
    world.act(SwitchMode);
    for _ in 0..3 {
        open_at(&mut world, LOW_RIGHT);
    }
    world
}

/// Windows that float with their middle here. The last one is in use.
fn floating(middles: &[(i32, i32)]) -> World {
    let mut world = world();
    for (x, y) in middles {
        let id = world.create(1);
        world.open(id, (f64::from(*x), f64::from(*y)), true);
        let deal = world.deal(id).unwrap();
        world.learn(id, (0, 0), Some(oblio_world::Drawn { deal, size: (100, 100) }));
        draw(&mut world);
    }
    // They open inside the screen, and then they go where we want them.
    for (id, (x, y)) in (1..).zip(middles) {
        let now = world.shown(id).unwrap().middle();
        drag(&mut world, id, (x - now.0, y - now.1));
    }
    world
}

/// Start at this window and go there. Which one is in use then?
fn go(world: &mut World, from: u64, side: Side) -> u64 {
    world.act(Use(from));
    world.act(UseNeighbour(side));
    world.last_used().unwrap()
}

#[test]
fn from_a_tile_you_go_to_the_one_that_touches_it() {
    let mut world = three_tiles();
    let places = [1, 2, 3].map(|id| world.place(id));
    for (from, side, to) in [(2, Left, 1), (3, Left, 1), (2, Bottom, 3), (3, Top, 2)] {
        assert_eq!(go(&mut world, from, side), to, "{from} {side:?}");
    }
    // Nothing moved.
    assert_eq!([1, 2, 3].map(|id| world.place(id)), places);
}

#[test]
fn you_go_straight_ahead_whatever_you_used_before() {
    let mut world = three_tiles();
    // The middle of window 1 is at the gap between the two: then it's the first.
    for last in [2, 3] {
        world.act(Use(last));
        assert_eq!(go(&mut world, 1, Right), 2);
    }
    // With the line between them higher up, window 3 is straight ahead. And it stays that way.
    pull(&mut world, 2, BOTTOM, (0, -50));
    for last in [2, 3] {
        world.act(Use(last));
        assert_eq!(go(&mut world, 1, Right), 3);
    }
}

/// Press these arrows without letting go in between. Where do you come?
fn walk(world: &mut World, sides: &[Side]) -> Vec<u64> {
    let step = |side: &Side| {
        world.act(UseNeighbour(*side));
        world.last_used().unwrap()
    };
    sides.iter().map(step).collect()
}

#[test]
fn the_opposite_arrow_takes_back_a_step() {
    // 1 on the left, 2 on the right above 3 and 4.
    let mut world = three_tiles();
    open_at(&mut world, LOW_RIGHT);
    assert_eq!(walk(&mut world, &[Top, Left, Right, Bottom]), [2, 1, 2, 4]);
    // At the edge you don't take a step, so there's nothing to take back.
    assert_eq!(walk(&mut world, &[Left, Left, Left, Right, Right, Right]), [3, 1, 1, 3, 4, 4]);
}

#[test]
fn you_can_see_beforehand_where_each_arrow_goes() {
    let mut world = three_tiles();
    world.act(Use(1));
    assert_eq!(world.within_reach(), [2]);
    // The way back counts too: from 3 to 1, and right goes to 3 again.
    world.act(Use(3));
    assert_eq!(world.within_reach(), [1, 2]);
    world.act(UseNeighbour(Left));
    assert_eq!(world.within_reach(), [3]);
    // Looking changes nothing.
    assert_eq!((world.last_used(), walk(&mut world, &[Right])), (Some(1), vec![3]));
}

#[test]
fn the_way_back_ends() {
    let ends: [fn(&mut World); 4] = [
        // You let go of the key.
        |world| world.act(EndPath),
        // You use a window in another way.
        |world| world.act(Use(1)),
        // The tiles change: 3 is above 2 now.
        |world| {
            world.act(MoveTile(3, Top));
            draw(world);
        },
        // What you came from is away.
        |world| {
            world.act(Minimise(3));
            draw(world);
        },
    ];
    for (end, to) in ends.into_iter().zip([2, 2, 3, 2]) {
        let mut world = three_tiles();
        assert_eq!(walk(&mut world, &[Left]), [1]);
        end(&mut world);
        assert_eq!(walk(&mut world, &[Right]), [to]);
    }
}

#[test]
fn it_works_in_any_layout() {
    let mut random = 7_u64;
    let mut random = |below: u64| {
        random = random.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (random >> 33) % below
    };
    let mut walked = 0;
    for layout in 0..300 {
        let mut world = world();
        choose(&mut world, |choices| choices.sizes.inner_gap = [0, 1, 10, 25][layout % 4]);
        world.act(SwitchMode);
        let count = 2 + random(6);
        for _ in 0..count {
            open_at(&mut world, (random(1000) as f64, random(600) as f64));
            if random(3) == 0 {
                world.act(TurnSplit(1 + random(count)));
            }
            draw(&mut world);
            let by = (random(200) as i32 - 100, random(200) as i32 - 100);
            pull(&mut world, 1 + random(count), [RIGHT_BOTTOM, LEFT_TOP][random(2) as usize], by);
        }
        let room = Place { x: 0, y: 0, width: 1000, height: 600 }.inside(world.choices().sizes.outer_gap);
        // So many windows that one has no room at all: then you can't go to it.
        let no_room = |id| world.place(id).is_some_and(|tile| tile.width.min(tile.height) == 0);
        if (1..=count).any(no_room) {
            continue;
        }
        walked += 1;
        let sides = [Left, Right, Top, Bottom];
        for _ in 0..20 {
            world.act(EndPath);
            let mut path = vec![(world.last_used().unwrap(), Left)];
            for _ in 0..5 {
                let (from, side) = (path.last().unwrap().0, sides[random(4) as usize]);
                world.act(UseNeighbour(side));
                let to = world.last_used().unwrap();
                // You only stay at the edge of the screen.
                let (tile, room) = (world.place(from).unwrap().turned(side), room.turned(side));
                assert_eq!(from == to, tile.x + tile.width == room.x + room.width, "{layout}: {from} {side:?}");
                match path.last() {
                    _ if from == to => {}
                    Some((_, went)) if path.len() > 1 && *went == side.opposite() => {
                        path.pop();
                    }
                    _ => path.push((to, side)),
                }
                assert_eq!(path.last().unwrap().0, to, "{layout}: {from} {side:?}");
            }
            // All the way back.
            while path.len() > 1 {
                let (_, went) = path.pop().unwrap();
                assert_eq!(walk(&mut world, &[went.opposite()]), [path.last().unwrap().0], "{layout}");
            }
        }
    }
    assert!(walked > 280, "{walked}");
}

#[test]
fn past_the_last_tile_you_stay() {
    let mut world = three_tiles();
    for (from, side) in [(1, Left), (1, Top), (1, Bottom), (2, Right), (2, Top), (3, Right), (3, Bottom)] {
        assert_eq!(go(&mut world, from, side), from, "{from} {side:?}");
    }
}

#[test]
fn from_a_floating_window_you_go_to_the_nearest_floating_one_there() {
    // 5 in the middle, 1 to 4 around it, and 6 further to the right.
    let mut world = floating(&[(200, 300), (700, 320), (500, 100), (520, 500), (500, 300), (900, 300)]);
    for (side, to) in [(Left, 1), (Right, 2), (Top, 3), (Bottom, 4)] {
        assert_eq!(go(&mut world, 5, side), to, "{side:?}");
    }
    assert_eq!(go(&mut world, 2, Right), 6);
    // Past the last one you stay.
    for (from, side) in [(1, Left), (6, Right), (3, Top), (4, Bottom)] {
        assert_eq!(go(&mut world, from, side), from, "{side:?}");
    }
    // Next to each other, and one is a bit higher. That doesn't make it the one above.
    let mut world = floating(&[(200, 300), (800, 290)]);
    assert_eq!((go(&mut world, 1, Top), go(&mut world, 2, Bottom)), (1, 2));
    assert_eq!((go(&mut world, 1, Right), go(&mut world, 2, Left)), (2, 1));
}

#[test]
fn tiles_and_floating_windows_dont_mix() {
    let mut world = three_tiles();
    world.act(SwitchMode);
    let (left, right) = (open_at(&mut world, (0.0, 300.0)), open_at(&mut world, LOW_RIGHT));
    for side in [Left, Right, Top, Bottom] {
        for from in [1, 2, 3] {
            assert!(go(&mut world, from, side) <= 3);
        }
        for from in [left, right] {
            assert!(go(&mut world, from, side) >= left);
        }
    }
    assert_eq!((go(&mut world, left, Right), go(&mut world, right, Left)), (right, left));
}

#[test]
fn you_only_go_to_windows_that_you_can_see() {
    for change in [Maximise, Fullscreen] {
        let mut world = three_tiles();
        world.act(change(3, true));
        draw(&mut world);
        let shape = world.shape(3);
        for side in [Left, Right, Top, Bottom] {
            assert_eq!((go(&mut world, 3, side), world.shape(3)), (3, shape));
        }
    }
    let mut world = three_tiles();
    world.act(Minimise(1));
    draw(&mut world);
    assert_eq!(go(&mut world, 2, Left), 2);
    // An empty desktop has nothing to go to.
    world.act(GoTo(DesktopNumber(2)));
    world.act(UseNeighbour(Left));
    assert_eq!((world.last_used(), world.shape(2)), (None, Shape::Tiled));
}
