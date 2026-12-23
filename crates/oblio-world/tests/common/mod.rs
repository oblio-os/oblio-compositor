// What the tests have in common: apps that do what they're told, and a mouse.
#![allow(dead_code)]

use oblio_world::{Drawn, Edges, Place, World};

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
    world.arrange((1000, 600), &[]);
    world.sizes.border = 0;
    world
}

/// Open a window, and its app draws it.
pub fn open(world: &mut World) -> u64 {
    let id = world.open();
    draw(world);
    id
}

/// Every app draws exactly what we asked for.
pub fn draw(world: &mut World) {
    for id in 1..1000 {
        if let Some(deal) = world.deal(id) {
            world.learn(id, (0, 0), Some(Drawn { deal, size: deal.room }));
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
    if let Some(grip) = world.grab_edges(id, edges, (0.0, 0.0)) {
        world.drag(grip, (by.0.into(), by.1.into()));
        draw(world);
    }
}

/// Drag a window by this much, and let go.
pub fn drag(world: &mut World, id: u64, by: (i32, i32)) {
    let grip = world.grab(id, (500.0, 300.0)).unwrap();
    world.drag(grip, (500.0 + f64::from(by.0), 300.0 + f64::from(by.1)));
}

pub fn place(x: i32, y: i32, width: i32, height: i32) -> Option<Place> {
    Some(Place { x, y, width, height })
}
