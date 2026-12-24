// What happens to a window you're holding when something else changes.

mod common;
use common::*;
use oblio_world::{DesktopNumber, Grip, Shape, World};

type Change = fn(&mut World);

const HERE: (f64, f64) = (500.0, 300.0);

fn holding_a_window() -> (World, Grip) {
    let mut world = world();
    let id = open(&mut world);
    let grip = world.grab(id, HERE).unwrap();
    (world, grip)
}

#[test]
fn a_window_you_cant_see_any_more_is_out_of_your_hand() {
    let hide: [Change; 3] = [|world| world.go_to(DesktopNumber(2)), |world| world.minimise(1), |world| world.close(1)];
    for hide in hide {
        let (mut world, grip) = holding_a_window();
        let before = world.place(1);
        hide(&mut world);
        assert_eq!(world.drag(grip, (900.0, 500.0)), None);
        world.go_to(DesktopNumber(1));
        assert!(world.place(1) == before || world.place(1).is_none());
    }
}

#[test]
fn a_window_that_gets_another_shape_is_out_of_your_hand() {
    let change: [Change; 3] =
        [|world| world.fullscreen(1, true), |world| world.maximise(1, true), |world| world.switch_tiled(1)];
    for change in change {
        let (mut world, grip) = holding_a_window();
        let before = world.place(1);
        change(&mut world);
        assert_eq!(world.drag(grip, (900.0, 500.0)), None);
        world.fullscreen(1, false);
        world.maximise(1, false);
        if world.shape(1) == Shape::Tiled {
            world.switch_tiled(1);
        }
        assert_eq!(world.place(1), before);
    }
}

#[test]
fn another_window_that_opens_doesnt_take_it_out_of_your_hand() {
    let (mut world, grip) = holding_a_window();
    open(&mut world);
    assert!(world.drag(grip, (510.0, 310.0)).is_some());
    assert_eq!(world.place(1), place(210, 115, 600, 390));
}

#[test]
fn a_line_between_tiles_is_out_of_your_hand_when_the_tiles_change() {
    let mut world = world();
    world.switch_mode();
    for _ in 0..2 {
        open(&mut world);
    }
    let grip = world.grab_edges(2, LEFT, HERE).unwrap();
    let grip = world.drag(grip, (600.0, 300.0)).unwrap();
    // It only counts once the others make room.
    open_undrawn(&mut world, MIDDLE);
    assert!(world.is_held(&grip));
    draw(&mut world);
    let before = [1, 2, 3].map(|id| world.place(id));
    assert_eq!(world.drag(grip, (601.0, 300.0)), None);
    assert_eq!([1, 2, 3].map(|id| world.place(id)), before);
}

#[test]
fn a_line_that_turns_is_out_of_your_hand() {
    // 1 | (2 / (3 | 4)): 4 has a line on its left, and still has one when its pair turns. But that's another line.
    let mut world = world();
    world.switch_mode();
    for _ in 0..4 {
        open(&mut world);
    }
    let grip = world.grab_edges(4, LEFT, HERE).unwrap();
    world.turn_split(4);
    draw(&mut world);
    assert!(world.edges_to_pull(4).left);
    assert_eq!(world.drag(grip, (600.0, 300.0)), None);
}

#[test]
fn you_cant_grab_what_you_dont_see_yet() {
    let mut world = world();
    world.switch_mode();
    let id = open(&mut world);
    // It should float now, but its app is stuck and still shows it as a tile.
    world.switch_tiled(id);
    let floating = world.place(id);
    assert_eq!((world.grab(id, HERE), world.grab_nearest_edges(id, HERE)), (None, None));
    draw(&mut world);
    assert_eq!(world.shown(id), floating);
    assert!(world.grab_nearest_edges(id, HERE).is_some());
}
