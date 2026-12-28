// What the tests have in common: apps that do what they're told, and a mouse.
#![allow(dead_code)]

pub use oblio_world::Action::{self, *};
#[allow(unused_imports)]
pub use oblio_world::Event::*;
use oblio_world::{Choices, Drawn, Edges, Panel, Place, World};

pub const NONE: Edges = Edges { left: false, right: false, top: false, bottom: false };
pub const LEFT: Edges = Edges { left: true, ..NONE };
pub const RIGHT: Edges = Edges { right: true, ..NONE };
pub const TOP: Edges = Edges { top: true, ..NONE };
pub const BOTTOM: Edges = Edges { bottom: true, ..NONE };
pub const LEFT_TOP: Edges = Edges { left: true, ..TOP };
pub const RIGHT_BOTTOM: Edges = Edges { right: true, ..BOTTOM };

/// A screen of 1000 x 600, and windows without a border: then their places are easy to read.
pub fn world() -> World {
    let mut world = World::new();
    arrange(&mut world, (1000, 600), &[]);
    choose(&mut world, |choices| choices.sizes.border = 0);
    world
}

/// The screen has this size, and these are on it. Returns where each of them goes.
pub fn arrange(world: &mut World, size: (i32, i32), panels: &[Panel]) -> Vec<Place> {
    let (places, space) = oblio_world::arrange(size, panels);
    world.resize_screen(size, space);
    places
}

/// Change something in the settings.
pub fn choose(world: &mut World, change: impl FnOnce(&mut Choices)) {
    let mut choices = world.choices().clone();
    change(&mut choices);
    world.choose(choices);
}

/// Where the mouse can be on that screen.
pub const MIDDLE: (f64, f64) = (500.0, 300.0);
pub const LOW_RIGHT: (f64, f64) = (999.0, 599.0);

/// Open a window with the mouse in the middle, and its app draws it.
pub fn open(world: &mut World) -> u64 {
    open_at(world, MIDDLE)
}

/// The same with the mouse somewhere else.
pub fn open_at(world: &mut World, mouse: (f64, f64)) -> u64 {
    let id = open_undrawn(world, mouse);
    draw(world);
    id
}

/// A window that opens, but its app hasn't drawn anything yet.
pub fn open_undrawn(world: &mut World, mouse: (f64, f64)) -> u64 {
    let id = world.create(1);
    world.open(id, mouse, false);
    id
}

/// Every app draws exactly what we asked for.
pub fn draw(world: &mut World) {
    loop {
        for id in 1..1000 {
            if let Some(deal) = world.deal(id) {
                world.learn(id, (0, 0), Some(Drawn { deal, size: deal.room }));
            }
        }
        world.show_change();
        if !world.start_change() {
            return;
        }
    }
}

/// The app draws its window in the shape we asked for, but in another size.
pub fn draw_in(world: &mut World, id: u64, size: (i32, i32)) {
    let deal = world.deal(id).unwrap();
    world.learn(id, (0, 0), Some(Drawn { deal, size }));
}

/// Pull some edges of a window by this much, and let go.
pub fn pull(world: &mut World, id: u64, edges: Edges, by: (i32, i32)) {
    world.act(GrabEdges(id, edges, (0.0, 0.0)));
    if world.holding().is_some() {
        world.act(DragTo((by.0.into(), by.1.into())));
        world.act(LetGo);
        draw(world);
    }
}

/// Drag a window by this much, and let go. The mouse ends in the middle, far from the edges of the screen, because those do more.
pub fn drag(world: &mut World, id: u64, by: (i32, i32)) {
    let start = (MIDDLE.0 - f64::from(by.0), MIDDLE.1 - f64::from(by.1));
    hold(world, Grab(id, start));
    world.act(DragTo(MIDDLE));
    world.act(LetGo);
}

/// This is about something that you hold after it.
pub fn hold(world: &mut World, action: Action) {
    world.act(action.clone());
    assert!(world.holding().is_some(), "you hold nothing after {action:?}");
}

pub fn place(x: i32, y: i32, width: i32, height: i32) -> Option<Place> {
    Some(Place { x, y, width, height })
}
