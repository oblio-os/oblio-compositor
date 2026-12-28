mod common;
use common::*;
use oblio_world::{Edges, Keeps, Margin, Panel, Place, World};

const SCREEN: (i32, i32) = (1000, 600);

fn at(x: i32, y: i32, width: i32, height: i32) -> Place {
    Place { x, y, width, height }
}

/// "ltr" sticks to the left, the top and the right.
fn panel(edges: &str, size: (i32, i32), keeps: Keeps) -> Panel {
    let on = |edge| edges.contains(edge);
    let edges = Edges { left: on('l'), right: on('r'), top: on('t'), bottom: on('b') };
    Panel { edges, size, keeps, margin: Margin::default(), drawn: true }
}

#[test]
fn panels_on_the_sides_fit_between_the_ones_at_the_top_and_bottom() {
    let mut world = World::new();
    // In the order they opened: the side came first, and still gives way.
    let side = panel("ltb", (50, 0), Keeps::Room(50));
    let wallpaper = panel("lrtb", (0, 0), Keeps::NothingAndIgnoresOthers);
    let bar = panel("lrt", (0, 30), Keeps::Room(30));
    let dock = Panel { margin: Margin { bottom: 8, ..Margin::default() }, ..panel("b", (400, 60), Keeps::Room(60)) };
    let message = panel("rt", (200, 80), Keeps::Nothing);
    let places = arrange(&mut world, SCREEN, &[side, wallpaper, bar, dock, message]);
    assert_eq!(places[0], at(0, 30, 50, 502));
    assert_eq!(places[1], at(0, 0, 1000, 600));
    assert_eq!(places[2], at(0, 0, 1000, 30));
    assert_eq!(places[3], at(300, 532, 400, 60));
    assert_eq!(places[4], at(800, 30, 200, 80));
    assert_eq!(world.window_space(), at(50, 30, 950, 502));
}

#[test]
fn a_panel_keeps_no_room_until_you_see_it_or_when_its_edge_isnt_clear() {
    let mut world = World::new();
    let bar = panel("lrt", (0, 30), Keeps::Room(30));
    let places = arrange(&mut world, SCREEN, &[Panel { drawn: false, ..bar }]);
    assert_eq!((places[0], world.window_space()), (at(0, 0, 1000, 30), at(0, 0, 1000, 600)));
    for edges in ["", "lt", "lr", "lrtb"] {
        arrange(&mut world, SCREEN, &[panel(edges, (40, 40), Keeps::Room(40))]);
        assert_eq!(world.window_space(), at(0, 0, 1000, 600), "for {edges:?}");
    }
}

#[test]
fn windows_use_the_room_and_only_fullscreen_covers_the_panels() {
    let mut world = World::new();
    arrange(&mut world, SCREEN, &[]);
    let id = open(&mut world);
    drag(&mut world, id, (-9000, -9000));
    let bars = [panel("lrt", (0, 30), Keeps::Room(30)), panel("ltb", (50, 0), Keeps::Room(50))];
    arrange(&mut world, SCREEN, &bars);
    // Its title bar would be under the bar.
    assert_eq!(world.place(id).unwrap().y, 30);
    world.act(Maximise(id, true));
    assert_eq!(world.place(id), Some(at(70, 50, 910, 530)));
    world.act(Fullscreen(id, true));
    assert_eq!(world.place(id), Some(at(0, 0, 1000, 600)));
    // The bars go away, and everything is as it was.
    world.act(Fullscreen(id, false));
    world.act(Maximise(id, false));
    arrange(&mut world, SCREEN, &[]);
    assert_eq!(world.place(id).unwrap().y, 0);
}

#[test]
fn a_panel_that_would_leave_nothing_gets_nothing() {
    let mut world = World::new();
    let far = Panel { margin: Margin { top: 9000, ..Margin::default() }, ..panel("lrt", (0, 30), Keeps::Room(30)) };
    let bar = panel("lrb", (0, 40), Keeps::Room(40));
    arrange(&mut world, SCREEN, &[far, bar, panel("ltb", (1000, 0), Keeps::Room(1000))]);
    assert_eq!(world.window_space(), at(0, 0, 1000, 560));
}

#[test]
fn every_window_follows_when_the_window_space_changes_and_comes_back_after() {
    let mut world = World::new();
    let bar = |edges, size| panel(edges, if edges.contains("lr") { (0, size) } else { (size, 0) }, Keeps::Room(size));
    arrange(&mut world, SCREEN, &[]);
    let (one, two, floats) = (open(&mut world), open(&mut world), open(&mut world));
    world.act(SwitchTiled(one));
    world.act(SwitchTiled(two));
    draw(&mut world);
    let places = |world: &World| [one, two, floats].map(|id| world.place(id).unwrap());
    let before = places(&world);
    for panels in [[bar("lrt", 35), bar("lrb", 52)], [bar("ltb", 24), bar("rtb", 96)], [bar("lrt", 56), bar("rtb", 40)]]
    {
        arrange(&mut world, SCREEN, &panels);
        draw(&mut world);
        let space = world.window_space();
        let inside = space.inside(world.choices().sizes.outer_gap);
        for tile in &places(&world)[..2] {
            assert!(tile.x >= inside.x && tile.x + tile.width <= inside.x + inside.width, "{tile:?} in {inside:?}");
            assert!(tile.y >= inside.y && tile.y + tile.height <= inside.y + inside.height, "{tile:?} in {inside:?}");
        }
        // One that floats keeps its size, and stays where it was as long as you can reach it.
        assert_eq!(places(&world)[2], before[2]);
    }
    arrange(&mut world, SCREEN, &[]);
    draw(&mut world);
    assert_eq!(places(&world), before);
}
