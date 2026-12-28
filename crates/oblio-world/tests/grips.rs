// What happens to a window you're holding when something else changes.

mod common;
use common::*;
use oblio_world::{DesktopNumber, Shape, World};

type Change = fn(&mut World);

const HERE: (f64, f64) = (500.0, 300.0);

fn holding_a_window() -> World {
    let mut world = world();
    let id = open(&mut world);
    hold(&mut world, Grab(id, HERE));
    world
}

#[test]
fn a_window_you_cant_see_any_more_is_out_of_your_hand() {
    let hide: [Change; 3] =
        [|world| world.act(GoTo(DesktopNumber(2))), |world| world.act(Minimise(1)), |world| world.happens(Closed(1))];
    for hide in hide {
        let mut world = holding_a_window();
        let before = world.place(1);
        hide(&mut world);
        assert_eq!(world.holding(), None);
        world.act(DragTo((900.0, 500.0)));
        world.act(GoTo(DesktopNumber(1)));
        assert!(world.place(1) == before || world.place(1).is_none());
    }
}

#[test]
fn a_window_that_gets_another_shape_is_out_of_your_hand() {
    let change: [Change; 3] = [
        |world| world.act(Fullscreen(1, true)),
        |world| world.act(Maximise(1, true)),
        |world| world.act(SwitchTiled(1)),
    ];
    for change in change {
        let mut world = holding_a_window();
        let before = world.place(1);
        change(&mut world);
        assert_eq!(world.holding(), None);
        world.act(DragTo((900.0, 500.0)));
        world.act(Fullscreen(1, false));
        world.act(Maximise(1, false));
        if world.shape(1) == Shape::Tiled {
            world.act(SwitchTiled(1));
        }
        assert_eq!(world.place(1), before);
    }
}

#[test]
fn another_window_that_opens_doesnt_take_it_out_of_your_hand() {
    let mut world = holding_a_window();
    open(&mut world);
    hold(&mut world, DragTo((510.0, 310.0)));
    assert_eq!(world.place(1), place(210, 115, 600, 390));
}

#[test]
fn a_line_between_tiles_is_out_of_your_hand_when_the_tiles_change() {
    let mut world = world();
    world.act(SwitchMode);
    for _ in 0..2 {
        open(&mut world);
    }
    hold(&mut world, GrabEdges(2, LEFT, HERE));
    hold(&mut world, DragTo((600.0, 300.0)));
    open(&mut world);
    let before = [1, 2, 3].map(|id| world.place(id));
    assert_eq!(world.holding(), None);
    world.act(DragTo((601.0, 300.0)));
    assert_eq!([1, 2, 3].map(|id| world.place(id)), before);
}

#[test]
fn a_line_that_turns_is_out_of_your_hand() {
    // 1 | (2 / (3 | 4)): 4 has a line on its left, and still has one when its pair turns. But that's another line.
    let mut world = world();
    world.act(SwitchMode);
    for _ in 0..4 {
        open(&mut world);
    }
    hold(&mut world, GrabEdges(4, LEFT, HERE));
    world.act(TurnSplit(4));
    draw(&mut world);
    assert!(world.edges_to_pull(4).left);
    assert_eq!(world.holding(), None);
}

#[test]
fn you_cant_grab_what_you_dont_see_yet() {
    let mut world = world();
    world.act(SwitchMode);
    let id = open(&mut world);
    // It should float now, but its app is stuck and still shows it as a tile.
    world.act(SwitchTiled(id));
    let floating = world.place(id);
    for grab in [Grab(id, HERE), GrabEdgesFrom(id, HERE)] {
        world.act(grab);
        assert_eq!(world.holding(), None);
    }
    draw(&mut world);
    assert_eq!(world.shown(id), floating);
    hold(&mut world, GrabEdgesFrom(id, HERE));
}

#[test]
fn an_app_can_change_its_size_while_you_hold_its_window() {
    let mut world = holding_a_window();
    draw_in(&mut world, 1, (700, 450));
    let now = world.place(1);
    assert_ne!(now, place(200, 105, 600, 390));
    world.act(LetGo);
    assert_eq!(world.place(1), now);

    // And when you're dragging it.
    let mut world = holding_a_window();
    hold(&mut world, DragTo((510.0, 310.0)));
    draw_in(&mut world, 1, (700, 450));
    let size = |world: &World| world.place(1).map(|place| (place.width, place.height));
    assert_eq!(size(&world), now.map(|place| (place.width, place.height)));
    world.act(LetGo);
    assert_eq!(size(&world), now.map(|place| (place.width, place.height)));
}

#[test]
fn you_have_one_hand() {
    let mut world = world();
    world.act(SwitchMode);
    (0..2).for_each(|_| _ = open(&mut world));
    hold(&mut world, Grab(1, HERE));
    hold(&mut world, DragTo((900.0, 300.0)));
    draw(&mut world);
    // The first one is down again before you hold the other.
    hold(&mut world, Grab(2, HERE));
    assert_eq!(world.holding().unwrap().window(), 2);
    assert_eq!(world.shape(1), Shape::Tiled);
}

#[test]
fn a_tile_that_leaves_your_hand_isnt_behind_a_maximised_window() {
    let mut world = world();
    world.act(SwitchMode);
    (0..2).for_each(|_| _ = open(&mut world));
    world.act(Use(1));
    hold(&mut world, Grab(1, HERE));
    hold(&mut world, DragTo((900.0, 300.0)));
    draw(&mut world);
    // Its app does that, behind the one you hold.
    world.act(Maximise(2, true));
    world.act(Use(1));
    draw(&mut world);
    world.act(GoTo(DesktopNumber(2)));
    let once = [1, 2].map(|id| world.shape(id));
    world.act(Use(1));
    assert_eq!([1, 2].map(|id| world.shape(id)), once);
}
