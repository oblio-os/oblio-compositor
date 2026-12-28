// Our tiles against the ones of Hyprland 0.57.2: the same random actions, on the same screen with the same gaps. `hyprland.txt`
// has the tiles that the real program made after each of them, as x, y, width and height.

mod common;
use std::collections::BTreeMap;

use common::*;
use oblio_world::{Edges, Keeps, Panel, Side, World};

/// Hyprland rounds and places its gaps a little differently, and that adds up in tiles inside tiles.
const CLOSE_ENOUGH: i32 = 12;

#[test]
fn whatever_you_do_with_tiles_they_go_where_hyprland_puts_them() {
    let sessions = include_str!("hyprland.txt").split("start").skip(1);
    assert_eq!(sessions.map(compare).sum::<usize>(), 300);
}

/// Returns how many actions there were.
fn compare(session: &str) -> usize {
    let mut world = World::new();
    let (start, session) = session.split_once('\n').unwrap();
    let bar = |top, size| Panel {
        edges: Edges { left: true, right: true, top, bottom: !top },
        size: (0, size),
        keeps: Keeps::Room(size),
        drawn: true,
        ..Panel::default()
    };
    // One session is with bars.
    let bars = if start.is_empty() { Vec::new() } else { vec![bar(true, 35), bar(false, 52)] };
    arrange(&mut world, (1280, 800), &bars);
    // Hyprland has no smallest size.
    choose(&mut world, |choices| choices.sizes.smallest = (0, 0));
    world.act(SwitchMode);
    let mut windows: BTreeMap<&str, u64> = BTreeMap::new();
    // Hyprland can have several of these at once. We have one hand, so the others float meanwhile.
    let (mut lifted, mut in_hand): (Vec<&str>, Option<&str>) = (Vec::new(), None);
    for (step, line) in session.lines().enumerate() {
        let (action, tiles) = line.split_once('|').unwrap();
        let words: Vec<&str> = action.split_whitespace().collect();
        let (name, at) = (words[1], words.get(3).map(|at| spot(at)).unwrap_or_default());
        if matches!(words[0], "close" | "lift" | "drop")
            && let Some(other) = in_hand.take_if(|other| *other != name)
        {
            world.happens(Closed(windows[other]));
            let floating = world.create(1);
            windows.insert(other, world.open(floating, (0.0, 0.0), true));
            draw(&mut world);
        }
        // The window in use: the one that something happens to, or for a new one, the one that it says.
        if let Some(id) = words.get(5).or(Some(&name)).and_then(|name| windows.get(name)) {
            world.act(Use(*id));
        }
        match words[0] {
            "open" => drop(windows.insert(name, open_at(&mut world, at))),
            // Hyprland always fills the place of a closed window. We leave a big one empty, but not one that you hold: so lift it first.
            "close" => {
                let id = windows.remove(name).unwrap();
                lift(&mut world, id);
                world.happens(Closed(id));
            }
            "turn" => world.act(TurnSplit(windows[name])),
            "move" => {
                let side = match words[2] {
                    "l" => Side::Left,
                    "r" => Side::Right,
                    "u" => Side::Top,
                    _ => Side::Bottom,
                };
                world.act(MoveTile(windows[name], side));
            }
            "lift" => {
                lift(&mut world, windows[name]);
                lifted.push(name);
                in_hand = Some(name);
            }
            "drop" => {
                if in_hand.take().is_none() {
                    world.act(SwitchTiled(windows[name]));
                    draw(&mut world);
                    lift(&mut world, windows[name]);
                }
                lifted.retain(|other| *other != name);
                world.act(DragTo(at));
                world.act(LetGo);
            }
            other => panic!("{other}?"),
        }
        draw(&mut world);
        assert_eq!(tiles.split_whitespace().count() + lifted.len(), windows.len(), "step {step}");
        for tile in tiles.split_whitespace() {
            let (name, theirs) = tile.split_once(':').unwrap();
            let theirs: Vec<i32> = theirs.split(',').map(|number| number.parse().unwrap()).collect();
            let ours = world.place(windows[name]).unwrap();
            for (ours, theirs) in [ours.x, ours.y, ours.width, ours.height].into_iter().zip(theirs) {
                assert!(
                    (ours - theirs).abs() <= CLOSE_ENOUGH,
                    "step {step}, {action}: {name} is at {ours}, not {theirs}"
                );
            }
        }
    }
    session.lines().count()
}

fn lift(world: &mut World, id: u64) {
    hold(world, Grab(id, (0.0, 0.0)));
    hold(world, DragTo((640.0, 400.0)));
}

fn spot(at: &str) -> (f64, f64) {
    let (x, y) = at.split_once(',').unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}
