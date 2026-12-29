//! What a desktop's mode does to a tile that you grab: where new windows float it floats, and where they're tiles it stays one.

mod common;
use common::*;
use oblio_world::{DesktopNumber, Grip, Place, Shape, World};

/// How big a window floats that never had another size.
const OWN: (i32, i32) = (600, 390);
const TILED: DesktopNumber = DesktopNumber(2);

/// A desktop with this many tiles, where new windows float from now on.
fn floating(tiles: u64) -> World {
    let mut world = world();
    world.act(SwitchMode);
    (0..tiles).for_each(|_| _ = open_at(&mut world, LOW_RIGHT));
    world.act(SwitchMode);
    world
}

fn size(place: Option<Place>) -> (i32, i32) {
    place.map(|place| (place.width, place.height)).unwrap()
}

/// Grab it in the middle of its title bar, and pull it to here.
fn pull_to(world: &mut World, id: u64, to: (f64, f64)) {
    let tile = world.shown(id).unwrap();
    world.act(Use(id));
    hold(world, Grab(id, (f64::from(tile.x + tile.width / 2), f64::from(tile.y + 10))));
    hold(world, DragTo(to));
    draw(world);
}

fn others(world: &World, id: u64) -> Vec<Option<Place>> {
    (1..10).filter(|other| *other != id).map(|other| world.shown(other)).collect()
}

#[test]
fn a_tile_floats_once_you_really_pull_it() {
    let mut world = floating(3);
    let before = [1, 2, 3].map(|id| world.shown(id));
    // A click, or holding it a bit unsteady, does nothing.
    hold(&mut world, Grab(1, (100.0, 25.0)));
    hold(&mut world, DragTo((105.0, 29.0)));
    world.act(LetGo);
    draw(&mut world);
    assert_eq!([1, 2, 3].map(|id| world.shown(id)), before);

    hold(&mut world, Grab(1, (100.0, 25.0)));
    hold(&mut world, DragTo((100.0, 33.0)));
    draw(&mut world);
    // You hold the same part of it: near the left of its title bar.
    let place = world.shown(1).unwrap();
    assert_eq!((world.shape(1), size(Some(place))), (Shape::Normal, OWN));
    assert!(place.contains(100, 33) && 33 - place.y <= 10 && 100 - place.x < OWN.0 / 4, "{place:?}");
    hold(&mut world, DragTo((400.0, 133.0)));
    let place = world.shown(1).unwrap();
    world.act(LetGo);
    draw(&mut world);
    assert_eq!((world.shape(1), world.shown(1)), (Shape::Normal, Some(place)));
}

#[test]
fn the_others_do_what_they_do_when_the_keys_let_it_float() {
    for tiles in 1..=5 {
        for id in 1..=tiles {
            let (mut pulled, mut keys) = (floating(tiles), floating(tiles));
            pull_to(&mut pulled, id, MIDDLE);
            pulled.act(LetGo);
            draw(&mut pulled);
            keys.act(Use(id));
            keys.act(SwitchTiled(id));
            draw(&mut keys);
            assert_eq!(others(&pulled, id), others(&keys, id), "{id} of {tiles}");
            assert_eq!(pulled.empty_places(), keys.empty_places(), "{id} of {tiles}");
            assert_eq!(pulled.shape(id), Shape::Normal);
        }
    }
}

#[test]
fn it_has_the_size_that_it_floated_with_last() {
    let mut world = floating(2);
    world.act(SwitchTiled(2));
    draw(&mut world);
    pull(&mut world, 2, RIGHT_BOTTOM, (-250, -150));
    let own = size(world.shown(2));
    assert_ne!(own, OWN);
    world.act(SwitchTiled(2));
    draw(&mut world);
    assert_eq!(world.shape(2), Shape::Tiled);
    pull_to(&mut world, 2, MIDDLE);
    assert_eq!(size(world.shown(2)), own);
}

#[test]
fn a_maximised_tile_floats_too() {
    let mut world = floating(2);
    world.act(Maximise(2, true));
    draw(&mut world);
    pull_to(&mut world, 2, MIDDLE);
    world.act(LetGo);
    draw(&mut world);
    assert_eq!((world.shape(2), size(world.shown(2))), (Shape::Normal, OWN));
}

#[test]
fn against_the_edges_its_like_any_floating_window() {
    let mut world = floating(2);
    pull_to(&mut world, 1, MIDDLE);
    hold(&mut world, DragTo((500.0, 0.0)));
    world.act(LetGo);
    draw(&mut world);
    assert_eq!(world.shape(1), Shape::Maximised);
    // It was floating already, so that's what it goes back to.
    world.act(Maximise(1, false));
    draw(&mut world);
    assert_eq!((world.shape(1), size(world.shown(1))), (Shape::Normal, OWN));
    // On the side it's a tile, and pulling that lets it float again.
    hold(&mut world, Grab(1, MIDDLE));
    hold(&mut world, DragTo((999.0, 300.0)));
    let outline = world.landing();
    world.act(LetGo);
    draw(&mut world);
    assert_eq!((world.shape(1), world.shown(1)), (Shape::Tiled, outline));
    pull_to(&mut world, 1, MIDDLE);
    world.act(LetGo);
    assert_eq!(world.shape(1), Shape::Normal);
}

#[test]
fn pulling_the_edge_of_a_tile_leaves_it_one() {
    let mut world = floating(2);
    pull(&mut world, 1, RIGHT, (100, 0));
    assert_eq!([1, 2].map(|id| world.shape(id)), [Shape::Tiled; 2]);
    assert_eq!((size(world.shown(1)).0, size(world.shown(2)).0), (575, 375));
}

#[test]
fn each_desktop_has_its_own_mode() {
    let mut world = floating(2);
    world.act(GoTo(TILED));
    world.act(SwitchMode);
    (0..2).for_each(|_| _ = open(&mut world));
    for (desktop, id, shape) in [(TILED, 3, Shape::Tiled), (DesktopNumber(1), 1, Shape::Normal)] {
        world.act(GoTo(desktop));
        assert_eq!(world.tiles_new_windows(desktop), shape == Shape::Tiled);
        pull_to(&mut world, id, (900.0, 300.0));
        world.act(LetGo);
        draw(&mut world);
        assert_eq!(world.shape(id), shape, "on {desktop:?}");
    }
}

#[test]
fn switching_the_mode_changes_nothing_in_your_hand() {
    // It was still a tile when you pulled it loose, so it lands as one. And one that floats keeps floating.
    for (tiled_first, shape) in [(true, Shape::Tiled), (false, Shape::Normal)] {
        let mut world = floating(2);
        if tiled_first {
            world.act(SwitchMode);
        }
        pull_to(&mut world, 1, (900.0, 300.0));
        let place = world.shown(1);
        world.act(SwitchMode);
        draw(&mut world);
        assert!(matches!(world.holding(), Some(Grip::Window { id: 1, .. })));
        assert_eq!(world.shown(1), place);
        world.act(LetGo);
        draw(&mut world);
        assert_eq!(world.shape(1), shape);
    }
    // Switched before it comes loose, the new mode counts.
    let mut world = floating(2);
    world.act(SwitchMode);
    hold(&mut world, Grab(1, MIDDLE));
    world.act(SwitchMode);
    hold(&mut world, DragTo((700.0, 300.0)));
    world.act(LetGo);
    assert_eq!(world.shape(1), Shape::Normal);
}

#[test]
fn you_still_see_it_when_its_app_is_stuck() {
    let mut world = floating(2);
    hold(&mut world, Grab(1, (100.0, 100.0)));
    hold(&mut world, DragTo((600.0, 300.0)));
    world.start_change();
    // Time is up, and it never drew.
    world.show_change();
    assert!(world.on_screen().contains(&1) && world.shown(1).is_some());
    world.act(LetGo);
    draw(&mut world);
    assert_eq!((world.shape(1), size(world.shown(1))), (Shape::Normal, OWN));
}
