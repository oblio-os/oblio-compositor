// What has to be true at any moment, whatever you do. Each rule is written down here once, and checked after every step of a lot of
// random ones, with every action there is.
mod common;
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};

use common::*;
use oblio_world::{DesktopNumber, Edges, Grip, Keeps, Margin, Panel, Place, Shape, Side, State, World};
use serde_json::Value;

/// The windows in this tile, and in the ones inside it.
fn windows_in(tile: &Value) -> Vec<u64> {
    match (tile.get("Window"), tile.get("Pair")) {
        (Some(id), _) => vec![id.as_u64().unwrap()],
        (_, Some(pair)) => pair["both"].as_array().unwrap().iter().flat_map(windows_in).collect(),
        _ => Vec::new(),
    }
}

fn numbers(list: &Value) -> Vec<u64> {
    list.as_array().unwrap().iter().map(|id| id.as_u64().unwrap()).collect()
}

/// Every rule that's broken. This looks inside, at what the world writes down for after a restart: there, one fact can be in several
/// places, and they have to say the same.
fn broken(world: &World) -> Vec<String> {
    let inside = serde_json::to_value(world).unwrap();
    let windows: BTreeMap<u64, &Value> =
        inside["windows"].as_array().unwrap().iter().map(|window| (window["id"].as_u64().unwrap(), window)).collect();
    let mut broken = Vec::new();

    for name in ["recent", "minimised", "away_together"] {
        let list = numbers(&inside[name]);
        if list.iter().collect::<BTreeSet<_>>().len() != list.len() {
            broken.push(format!("a window is twice in {name}"));
        }
        if !list.iter().all(|id| windows.contains_key(id)) {
            broken.push(format!("a window that's gone is still in {name}"));
        }
    }
    let minimised = numbers(&inside["minimised"]);
    if !numbers(&inside["away_together"]).iter().all(|id| minimised.contains(id)) {
        broken.push("something is away to show the desktop, but not minimised".into());
    }
    if minimised.iter().any(|id| !windows[id]["owner"].is_null()) {
        broken.push("a dialog is minimised by itself, without the window it belongs to".into());
    }

    let mut tiles = BTreeMap::new();
    for (desktop, about) in inside["desktops"].as_object().unwrap() {
        let mut there = windows_in(&about["tiles"]["all"]);
        let mut order = numbers(&about["tiles"]["order"]);
        tiles.extend(there.iter().map(|id| (*id, desktop.clone())));
        there.sort_unstable();
        order.sort_unstable();
        if there != order {
            broken.push(format!("on desktop {desktop} there are tiles {there:?}, but the order says {order:?}"));
        }
    }
    for (id, window) in &windows {
        let desktop = window["desktop"].to_string();
        match (tiles.get(id), window["tiled"] == true) {
            (None, true) => broken.push(format!("{id} is tiled, but has no tile")),
            (Some(_), false) => broken.push(format!("{id} floats, but has a tile")),
            (Some(there), true) if *there != desktop => broken.push(format!("the tile of {id} is on another desktop")),
            _ => {}
        }
    }
    broken
}

/// The rules about what you see. They count once every app has drawn what we asked: before that, a new tile takes no room yet.
fn broken_in_sight(world: &World) -> Vec<String> {
    let (visible, mut broken) = (world.visible(), Vec::new());
    if world.last_used().is_some_and(|id| !visible.contains(&id)) {
        broken.push("you can't see the window that you use".into());
    }
    let tile =
        |id: &u64| (world.shape(*id) == Shape::Tiled).then(|| world.place(*id)).flatten().map(|place| (*id, place));
    let tiles: Vec<_> = visible.iter().filter_map(tile).collect();
    for (at, (one, place)) in tiles.iter().enumerate() {
        for (other, there) in &tiles[at + 1..] {
            let apart = place.x + place.width <= there.x
                || there.x + there.width <= place.x
                || place.y + place.height <= there.y
                || there.y + there.height <= place.y;
            if !apart {
                broken.push(format!("tiles {one} and {other} overlap: {place:?} and {there:?}"));
            }
        }
    }
    broken
}

/// How wide or tall this tile has to be for all windows in it that you see. Nothing if there's none, and nothing empty.
fn needs(tile: &Value, sideways: bool, visible: &[u64]) -> Option<i32> {
    if tile == "Empty" {
        return Some(0);
    }
    if let Some(id) = tile.get("Window") {
        return visible.contains(&id.as_u64().unwrap()).then_some(if sideways { SMALLEST.0 } else { SMALLEST.1 });
    }
    let pair = &tile["Pair"];
    match [0, 1].map(|at| needs(&pair["both"][at], sideways, visible)) {
        [Some(one), Some(other)] if pair["side_by_side"] == sideways => Some(one + GAP + other),
        [one, other] => one.max(other),
    }
}

/// When there's room for all of them, no tile is too small to use. You can have more tiles than fit, and then there's nothing better.
fn too_small(world: &World) -> Vec<String> {
    let (all, room) = (serde_json::to_value(world).unwrap(), world.window_space());
    let tree = &all["desktops"][world.desktop().0.to_string()]["tiles"]["all"];
    let tiles: Vec<u64> = world.on_screen().into_iter().filter(|id| windows_in(tree).contains(id)).collect();
    if tree.is_null() {
        return Vec::new();
    }
    let fits = |sideways, length: i32| needs(tree, sideways, &tiles).unwrap_or_default() <= length - 2 * OUTER_GAP;
    let (wide, tall) = (fits(true, room.width), fits(false, room.height));
    let is_small = |place: &Place| (wide && place.width < SMALLEST.0) || (tall && place.height < SMALLEST.1);
    let tiled = tiles.into_iter().filter(|id| world.shape(*id) == Shape::Tiled);
    let small = tiled.filter_map(|id| world.place(id).filter(is_small).map(|place| (id, place)));
    small.map(|(id, place)| format!("{id} is too small: {place:?}")).collect()
}

/// The compositor starts again, and each app brings its windows back. Some of them don't, or change their title first.
fn restart(world: &World, random: &mut impl FnMut(usize) -> usize) -> World {
    let mut new: World = serde_json::from_str(&serde_json::to_string(world).unwrap()).unwrap();
    new.choose(world.choices().clone());
    arrange(&mut new, SCREEN, &[]);
    let (mut windows, mut last) = (new.awaited().len(), None);
    windows -= random(windows + 1) / 3;
    for _ in 0..windows {
        let id = new.create(1);
        new.set_title(id, ["", "one", "two"][random(3)].into());
        new.happens(HasOwner(id, last.filter(|_| random(2) == 0)));
        last = Some(new.open(id, MIDDLE, false));
    }
    new.happens(StaysAway { process: 1 });
    new
}

const SMALLEST: (i32, i32) = (160, 100);
const GAP: i32 = 10;
const OUTER_GAP: i32 = 20;
const SCREEN: (i32, i32) = (1000, 600);

const BAR: Panel = Panel {
    edges: Edges { left: true, right: true, top: true, bottom: false },
    size: (0, 35),
    margin: Margin { left: 0, right: 0, top: 0, bottom: 0 },
    keeps: Keeps::Room(35),
    drawn: true,
};

/// Everything that a person or an app can do.
fn go(seed: u64, steps: usize) {
    let mut random = seed;
    let mut random = |below: usize| {
        random = random.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (random >> 33) as usize % below
    };
    let mut world = world();
    let mut written = written_down(&mut world);
    let (mut mouse, mut did) = (MIDDLE, Vec::new());
    for _ in 0..steps {
        let on_screen = world.on_screen();
        let any = (!on_screen.is_empty()).then(|| on_screen[random(on_screen.len())]);
        let side = [Side::Left, Side::Right, Side::Top, Side::Bottom][random(4)];
        let what = random(28);
        did.push(format!("{what} with {any:?} to {side:?}, the mouse at {mouse:?}"));
        match (what, any) {
            (0 | 1, _) if on_screen.len() < 7 => {
                let new = world.create(1);
                world.happens(HasOwner(new, any.filter(|_| random(3) == 0)));
                world.open(new, mouse, random(10) == 0);
            }
            (2, Some(id)) => world.happens(Closed(id)),
            (3, Some(id)) => world.act(Minimise(id)),
            (4, _) => world.act(BringBackLast),
            (5, Some(id)) => world.act(SwitchTiled(id)),
            (6, Some(id)) => world.act(SwitchMaximised(id)),
            (7, Some(id)) => world.act(SwitchFullscreen(id)),
            (8, Some(id)) => world.act(TurnSplit(id)),
            (9, _) => world.act(FillUp),
            (10, Some(id)) => world.act(MoveTile(id, side)),
            (11, Some(id)) => world.act(Resize { window: id, side, held: random(2) == 0 }),
            (12, _) => world.act(UseNeighbour(side)),
            (13, _) => world.act(EndPath),
            (14, Some(id)) => world.act(Use(id)),
            // Any window there is, also when it's minimised or on another desktop. Then you're there, and it's the one in use.
            (26, _) => {
                let open = numbers(&serde_json::to_value(&world).unwrap()["recent"]);
                if let Some(id) = (!open.is_empty()).then(|| open[random(open.len())]) {
                    world.act(Use(id));
                    assert_eq!(world.last_used(), Some(id), "seed {seed}");
                }
            }
            (15, _) => world.act(GoTo(DesktopNumber(1 + random(3) as u64))),
            (16, Some(id)) => world.act(SendTo(id, DesktopNumber(1 + random(3) as u64))),
            (17, _) => world.act(ShowDesktop),
            (18, _) => choose(&mut world, |choices| choices.desktops = 1 + random(5) as i32),
            (19, _) => _ = arrange(&mut world, SCREEN, if random(2) == 0 { &[] } else { &[BAR] }),
            (20, _) => world.act(SwitchMode),
            // Also when you still hold something: you have one hand.
            (21, Some(id)) => {
                world.act(if random(2) == 0 { Grab(id, mouse) } else { GrabEdgesFrom(id, mouse) });
            }
            (22, _) => world.act(LetGo),
            (23, _) => draw(&mut world),
            (24, Some(id)) => {
                let owner = on_screen[random(on_screen.len())];
                world.happens(HasOwner(id, (random(3) > 0).then_some(owner)));
            }
            (25, _) if random(4) == 0 => {
                assert_eq!(played_again(&written), as_text(&world), "seed {seed}");
                world = restart(&world, &mut random);
                written = written_down(&mut world);
            }
            _ => {
                mouse = (random(SCREEN.0 as usize) as f64, random(SCREEN.1 as usize) as f64);
                let was_tile = matches!(world.holding(), Some(Grip::Fixed { shape: Shape::Tiled, .. }));
                world.act(DragTo(mouse));
                // The mode of its desktop says what a tile is once it's loose.
                if let (true, Some(Grip::Window { id, lifted, .. })) = (was_tile, world.holding()) {
                    let stays = world.tiles_new_windows(world.desktop_of(*id).unwrap());
                    assert_eq!(lifted.is_some(), stays, "seed {seed}");
                }
            }
        }
        let mut broken = broken(&world);
        if what == 23 {
            broken.extend(broken_in_sight(&world));
            broken.extend(too_small(&world));
        }
        // The rules ran already, so running them again changes nothing.
        let before = serde_json::to_value(&world).unwrap();
        world.set_title(0, String::new());
        if before != serde_json::to_value(&world).unwrap() {
            broken.push("the rules aren't done after one time".into());
        }
        assert_eq!(broken, [""; 0], "seed {seed}, after {:#?}", &did[did.len().saturating_sub(10)..]);
    }
    // What was written down is all of it: it ends in the same way when it happens again.
    assert_eq!(played_again(&written), as_text(&world), "seed {seed}");
}

/// How it was, and everything that happened after that, as text.
type Written = Rc<RefCell<Vec<String>>>;

fn written_down(world: &mut World) -> Written {
    let written = Rc::new(RefCell::new(vec![as_text(world)]));
    let to = written.clone();
    world.listen(Rc::new(move |event, _| to.borrow_mut().push(serde_json::to_string(event).unwrap())));
    written
}

/// Everything there is to know, also what isn't there any more after a restart.
fn as_text(world: &World) -> String {
    let state: &State = world;
    serde_json::to_string(state).unwrap()
}

fn played_again(written: &Written) -> String {
    let written = written.borrow();
    let mut world = World::of(serde_json::from_str(&written[0]).unwrap());
    written[1..].iter().for_each(|event| world.happens(serde_json::from_str(event).unwrap()));
    as_text(&world)
}

#[test]
fn whatever_you_do_no_rule_is_broken() {
    // SEEDS=1-1000 tries others, or more of them.
    let seeds = std::env::var("SEEDS").unwrap_or("1-60".into());
    let (first, last) = seeds.split_once('-').unwrap();
    (first.parse().unwrap()..=last.parse().unwrap()).for_each(|seed| go(seed, 300));
}
