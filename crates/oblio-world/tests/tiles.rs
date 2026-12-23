use oblio_world::{Edges, Gaps, Keeps, Margin, Panel, Place, Shape, World};

/// A tiled desktop on a screen of 1000 x 600, with this many windows. The last one is in use.
fn tiled(windows: u64) -> World {
    let mut world = World::new();
    world.arrange((1000, 600), &[]);
    world.gaps = Gaps { inner: 10, outer: 20 };
    world.switch_tiled();
    (0..windows).for_each(|_| open(&mut world));
    world
}

fn open(world: &mut World) {
    let id = world.open(String::from("files"));
    world.set_drawn(id, true);
}

fn place(x: i32, y: i32, width: i32, height: i32) -> Option<Place> {
    Some(Place { x, y, width, height })
}

/// All windows here that take room lie inside the outer gap, exactly fill it, and stay the inner gap away from each other.
fn check(world: &World) {
    let (room, gaps) = (world.room, world.gaps);
    let places: Vec<Place> = world.on_screen().into_iter().map(|id| world.place(id).unwrap()).collect();
    let mut covered = 0;
    for (at, a) in places.iter().enumerate() {
        assert!(a.x >= room.x + gaps.outer && a.x + a.width <= room.x + room.width - gaps.outer, "{places:?}");
        assert!(a.y >= room.y + gaps.outer && a.y + a.height <= room.y + room.height - gaps.outer, "{places:?}");
        for b in &places[at + 1..] {
            let sideways = (b.x - a.x - a.width).max(a.x - b.x - b.width);
            let up_down = (b.y - a.y - a.height).max(a.y - b.y - b.height);
            assert!(sideways.max(up_down) >= gaps.inner, "{a:?} and {b:?}");
        }
        // With half a gap on every side, the tiles are a puzzle without holes.
        covered += (a.width + gaps.inner) * (a.height + gaps.inner);
    }
    if !places.is_empty() {
        let (width, height) = (room.width - 2 * gaps.outer, room.height - 2 * gaps.outer);
        assert_eq!(covered, (width + gaps.inner) * (height + gaps.inner), "{places:?}");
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
        // Open, close, minimise and use windows in an order that looks random, but is the same every time.
        for step in 1..200_u64 {
            let some = world.on_screen().get(step as usize * 7 % 5).copied();
            match (step * step / 3 % 7, some) {
                (0, Some(id)) => world.close(id),
                (1, Some(id)) => world.minimise(id),
                (2, _) => world.bring_back_last(),
                (3 | 4, Some(id)) => world.use_window(id),
                _ if world.on_screen().len() < 7 => open(&mut world),
                _ => {}
            }
            check(&world);
        }
        assert!(world.windows.len() > 5);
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
fn tiled_and_floating_never_change_each_other() {
    let mut world = tiled(3);
    let tiles = [1, 2, 3].map(|id| world.place(id));
    world.switch_tiled();
    assert_eq!(world.shape(1), Shape::Normal);
    world.move_window(1, 33, 44);
    let from = world.place(2).unwrap();
    world.resize_window(2, from, Edges { right: true, ..Edges::default() }, (70, 0), (160, 100));
    let floating = [1, 2, 3].map(|id| world.place(id));

    world.switch_tiled();
    assert_eq!((world.shape(1), [1, 2, 3].map(|id| world.place(id))), (Shape::Tiled, tiles));
    world.switch_tiled();
    assert_eq!([1, 2, 3].map(|id| world.place(id)), floating);
}

#[test]
fn windows_opened_while_floating_have_a_tile_too() {
    let mut world = tiled(0);
    world.switch_tiled();
    (0..3).for_each(|_| open(&mut world));
    world.switch_tiled();
    let opened_tiled = tiled(3);
    assert_eq!([1, 2, 3].map(|id| world.place(id)), [1, 2, 3].map(|id| opened_tiled.place(id)));
}

#[test]
fn each_desktop_has_its_own_mode_and_tiles() {
    let mut world = tiled(1);
    world.go_to(2);
    open(&mut world);
    assert_eq!((world.shape(1), world.shape(2)), (Shape::Tiled, Shape::Normal));
    world.switch_tiled();
    assert_eq!(world.place(1), world.place(2));
}

#[test]
fn others_only_make_room_for_a_window_that_is_drawn() {
    let mut world = tiled(1);
    let id = world.open(String::from("slow"));
    assert_eq!((world.place(1), world.place(id)), (place(20, 20, 960, 560), place(505, 20, 475, 560)));
    world.set_drawn(id, true);
    assert_eq!(world.place(1), place(20, 20, 475, 560));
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
    let (tile, floating) = (world.place(2), world.windows[1].place);
    world.maximise(2, true);
    assert_eq!(world.pull_loose(2, (500.0, 10.0)), None);
    assert_eq!((world.shape(2), world.place(2), world.windows[1].place), (Shape::Tiled, tile, floating));
}

#[test]
fn a_tile_is_never_less_than_nothing() {
    let mut world = tiled(12);
    world.gaps = Gaps { inner: 60, outer: 60 };
    for screen in [(300, 200), (90, 50), (1, 1)] {
        world.arrange(screen, &[]);
        for id in 1..=12 {
            let place = world.place(id).unwrap();
            assert!(place.width >= 0 && place.height >= 0, "{place:?} on {screen:?}");
        }
    }
}
