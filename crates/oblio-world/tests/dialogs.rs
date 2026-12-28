// Dialogs float above the window they belong to, and go where it goes.
mod common;
use common::*;
use oblio_world::{DesktopNumber, Drawn, Shape, World};

/// Desktop 1 tiles new windows, and has two: 1 and 2. Window 2 is in use.
fn two_tiles() -> World {
    let mut world = world();
    world.act(SwitchMode);
    open(&mut world);
    open(&mut world);
    world
}

/// A window of this size that belongs to another one. Its app draws it, and it does what it's told after that.
fn open_dialog(world: &mut World, owner: u64, size: (i32, i32)) -> u64 {
    let id = world.create(1);
    world.happens(HasOwner(id, Some(owner)));
    world.open(id, (0.0, 0.0), false);
    let deal = world.deal(id).unwrap();
    world.learn(id, (0, 0), Some(Drawn { deal, size }));
    draw(world);
    id
}

#[test]
fn a_dialog_floats_in_the_middle_of_its_window_and_the_tiles_stay() {
    let mut world = two_tiles();
    let tiles = [1, 2].map(|id| world.place(id));
    for (owner, x) in [(1, 157), (2, 642)] {
        let dialog = open_dialog(&mut world, owner, (200, 100));
        assert_eq!((world.shape(dialog), world.shown(dialog)), (Shape::Normal, place(x, 250, 200, 100)));
        assert_eq!((world.last_used(), [1, 2].map(|id| world.place(id))), (Some(dialog), tiles));
        world.happens(Closed(dialog));
        assert_eq!(world.last_used(), Some(2));
    }
    // At the edge of the screen it stays inside.
    let wide = open_dialog(&mut world, 1, (700, 100));
    assert_eq!(world.shown(wide), place(0, 250, 700, 100));
    // And one that wants too much gets what there is.
    let huge = open_dialog(&mut world, 1, (700, 900));
    assert_eq!(world.shown(huge), place(0, 0, 700, 600));
}

#[test]
fn a_window_that_cant_change_its_size_floats_where_the_mouse_is() {
    let mut world = two_tiles();
    let id = world.create(1);
    world.open(id, (600.0, 200.0), true);
    let deal = world.deal(id).unwrap();
    world.learn(id, (0, 0), Some(Drawn { deal, size: (100, 50) }));
    assert_eq!(world.shape(id), Shape::Normal);
    assert_eq!(world.window_at(600, 200), Some(id));
}

#[test]
fn a_window_isnt_anywhere_until_it_opens() {
    let mut world = two_tiles();
    world.act(Fullscreen(2, true));
    draw(&mut world);
    let id = world.create(1);
    draw(&mut world);
    assert_eq!((world.last_used(), world.visible(), world.shape(2)), (Some(2), vec![2], Shape::Fullscreen));
    world.open(id, MIDDLE, false);
    world.open(id, MIDDLE, false);
    assert_eq!((world.last_used(), world.on_screen().len()), (Some(id), 3));
}

#[test]
fn a_dialog_leaves_a_maximised_window_as_it_is_and_is_above_it() {
    let mut world = two_tiles();
    world.act(Maximise(2, true));
    draw(&mut world);
    let dialog = open_dialog(&mut world, 2, (200, 100));
    assert_eq!((world.shape(2), world.visible()), (Shape::Maximised, vec![dialog, 2]));
    // It belongs to a fullscreen window too.
    world.act(Use(2));
    world.act(Fullscreen(2, true));
    draw(&mut world);
    assert_eq!((world.shape(2), world.visible()), (Shape::Fullscreen, vec![dialog, 2]));
}

#[test]
fn a_dialog_stays_above_its_own_window_only() {
    let mut world = world();
    for _ in 0..3 {
        open(&mut world);
    }
    let dialog = open_dialog(&mut world, 1, (200, 100));
    let another = open_dialog(&mut world, dialog, (100, 50));
    assert_eq!(world.visible(), [another, dialog, 3, 2, 1]);
    // You can use the window under it, and it's still above that. Also a dialog of a dialog.
    world.act(Use(1));
    assert_eq!((world.last_used(), world.visible()), (Some(1), vec![another, dialog, 1, 3, 2]));
    world.act(Use(dialog));
    assert_eq!(world.visible(), [another, dialog, 1, 3, 2]);
    world.act(Use(3));
    assert_eq!(world.visible(), [3, another, dialog, 1, 2]);
    // One that you tile yourself is a tile like any other.
    world.act(SwitchTiled(dialog));
    draw(&mut world);
    assert_eq!(world.visible(), [3, 1, another, 2, dialog]);
}

#[test]
fn a_dialog_goes_away_and_comes_back_with_its_window() {
    let mut world = two_tiles();
    let dialog = open_dialog(&mut world, 1, (200, 100));
    for minimised in [1, dialog] {
        world.act(Minimise(minimised));
        world.act(Minimise(1));
        assert_eq!(world.on_screen(), [2]);
        world.act(BringBackLast);
        assert_eq!((world.last_used(), world.on_screen()), (Some(dialog), vec![dialog, 2, 1]));
    }
    // One that comes while its window is away waits there. It doesn't take you anywhere.
    world.act(Minimise(1));
    let second = open_dialog(&mut world, 1, (100, 50));
    assert_eq!((world.last_used(), world.on_screen()), (Some(2), vec![2]));
    world.act(GoTo(DesktopNumber(2)));
    let third = open_dialog(&mut world, 2, (100, 50));
    assert_eq!((world.desktop(), world.on_screen()), (DesktopNumber(2), vec![]));
    world.act(GoTo(DesktopNumber(1)));
    assert_eq!(world.on_screen(), [third, 2]);
    world.act(BringBackLast);
    assert_eq!(world.last_used(), Some(second));
}

#[test]
fn a_dialog_can_lose_its_window_and_windows_never_belong_to_each_other() {
    let mut world = two_tiles();
    let dialog = open_dialog(&mut world, 1, (200, 100));
    let another = open_dialog(&mut world, dialog, (100, 50));
    for (id, owner) in [(1, another), (1, 1), (dialog, another)] {
        world.happens(HasOwner(id, Some(owner)));
        world.act(Use(id));
        assert_eq!(world.visible().len(), 4);
    }
    // When the one between them closes, the other one belongs to window 1.
    let mut world = two_tiles();
    let dialog = open_dialog(&mut world, 1, (200, 100));
    let another = open_dialog(&mut world, dialog, (100, 50));
    world.happens(Closed(dialog));
    world.act(Minimise(another));
    assert_eq!(world.on_screen(), [2]);
    world.happens(Closed(1));
    assert_eq!(world.on_screen(), [another, 2]);
}
