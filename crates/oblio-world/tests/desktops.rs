mod common;
use common::*;
use oblio_world::{DesktopNumber, Place, Shape, World};

/// Desktop 1 has windows 1 and 2, desktop 2 has window 3. Desktop 2 is on screen.
fn two_desktops() -> World {
    let mut world = World::new();
    open_undrawn(&mut world, (0.0, 0.0));
    open_undrawn(&mut world, (0.0, 0.0));
    world.act(GoTo(DesktopNumber(2)));
    open_undrawn(&mut world, (0.0, 0.0));
    world
}

#[test]
fn a_window_opens_on_the_desktop_on_screen() {
    let world = two_desktops();
    assert_eq!(world.desktop_of(1), Some(DesktopNumber(1)));
    assert_eq!(world.desktop_of(3), Some(DesktopNumber(2)));
}

#[test]
fn each_desktop_remembers_which_window_was_used_last() {
    let mut world = two_desktops();
    world.act(GoTo(DesktopNumber(1)));
    world.act(Use(1));
    world.act(GoTo(DesktopNumber(2)));
    assert_eq!(world.last_used(), Some(3));
    world.act(GoTo(DesktopNumber(1)));
    assert_eq!(world.last_used(), Some(1));
}

#[test]
fn on_an_empty_desktop_no_window_is_in_front() {
    let mut world = two_desktops();
    world.act(GoTo(DesktopNumber(3)));
    assert_eq!(world.last_used(), None);
}

#[test]
fn closing_the_last_window_of_a_desktop_stays_on_that_desktop() {
    let mut world = two_desktops();
    world.happens(Closed(3));
    assert_eq!(world.desktop(), DesktopNumber(2));
    assert_eq!(world.last_used(), None);
}

#[test]
fn using_a_window_on_another_desktop_goes_there() {
    let mut world = two_desktops();
    world.act(Use(1));
    assert_eq!(world.desktop(), DesktopNumber(1));
    assert_eq!(world.desktop_of(1), Some(DesktopNumber(1)));
    assert_eq!(world.last_used(), Some(1));
}

#[test]
fn previous_stays_on_this_desktop() {
    let mut world = two_desktops();
    world.act(UsePrevious);
    assert_eq!((world.desktop(), world.last_used()), (DesktopNumber(2), Some(3)));
    world.act(GoTo(DesktopNumber(3)));
    world.act(UsePrevious);
    assert_eq!((world.desktop(), world.last_used()), (DesktopNumber(3), None));
}

#[test]
fn only_windows_on_this_desktop_are_on_screen_the_used_one_first() {
    let mut world = two_desktops();
    assert_eq!(world.on_screen(), [3]);
    world.act(GoTo(DesktopNumber(1)));
    world.act(Use(1));
    assert_eq!(world.on_screen(), [1, 2]);
}

/// The places of these windows on desktop 2, once every app has drawn.
fn on_the_second(world: &mut World, windows: [u64; 2]) -> [Option<Place>; 2] {
    world.act(GoTo(DesktopNumber(2)));
    draw(world);
    windows.map(|id| world.shown(id))
}

#[test]
fn a_window_you_send_goes_alone_and_waits_in_front() {
    let mut world = two_desktops();
    world.act(GoTo(DesktopNumber(1)));
    world.act(SendTo(2, DesktopNumber(2)));
    assert_eq!((world.desktop(), world.on_screen()), (DesktopNumber(1), vec![1]));
    world.act(GoTo(DesktopNumber(2)));
    assert_eq!(world.on_screen(), [2, 3]);
}

#[test]
fn a_floating_window_you_send_keeps_its_place() {
    let mut world = world();
    let id = open(&mut world);
    drag(&mut world, id, (-100, 20));
    let before = world.shown(id);
    world.act(SendTo(id, DesktopNumber(2)));
    assert_eq!(on_the_second(&mut world, [id, id])[0], before);
}

#[test]
fn a_tile_you_send_leaves_its_room_to_the_others_and_shares_a_tile_there() {
    let mut world = world();
    choose(&mut world, |choices| (choices.sizes.inner_gap, choices.sizes.outer_gap) = (0, 0));
    world.act(GoTo(DesktopNumber(2)));
    world.act(SwitchMode);
    let there = open(&mut world);
    world.act(GoTo(DesktopNumber(1)));
    world.act(SwitchMode);
    // The one that's sent is small. A big one leaves an empty place: see empty.rs.
    let [_, stays, sent] = [open(&mut world), open(&mut world), open(&mut world)];

    world.act(SendTo(sent, DesktopNumber(2)));
    draw(&mut world);
    assert_eq!(world.shown(stays), place(500, 0, 500, 600));
    let halves = [place(0, 0, 500, 600), place(500, 0, 500, 600)];
    assert_eq!(on_the_second(&mut world, [there, sent]), halves);

    // An empty desktop: then it has all of it.
    world.act(SendTo(sent, DesktopNumber(3)));
    world.act(GoTo(DesktopNumber(3)));
    draw(&mut world);
    assert_eq!(world.shown(sent), place(0, 0, 1000, 600));
}

#[test]
fn a_maximised_or_fullscreen_window_arrives_like_that_and_the_ones_there_make_way() {
    for (shape, there_becomes) in [(Shape::Maximised, Shape::Normal), (Shape::Fullscreen, Shape::Maximised)] {
        let mut world = world();
        let sent = open(&mut world);
        world.act(GoTo(DesktopNumber(2)));
        let there = open(&mut world);
        for id in [sent, there] {
            world.act(Maximise(id, shape == Shape::Maximised));
            world.act(Fullscreen(id, shape == Shape::Fullscreen));
        }
        world.act(GoTo(DesktopNumber(1)));
        world.act(SendTo(sent, DesktopNumber(2)));
        assert_eq!((world.shape(sent), world.shape(there)), (shape, there_becomes));
    }
}

#[test]
fn a_window_takes_its_dialogs_along_and_a_dialog_its_window() {
    for sent in [1, 2] {
        let mut world = world();
        let window = open(&mut world);
        let dialog = world.create(1);
        world.happens(HasOwner(dialog, Some(window)));
        world.open(dialog, MIDDLE, false);
        assert_eq!((window, dialog), (1, 2));
        world.act(SendTo(sent, DesktopNumber(2)));
        assert_eq!(world.on_screen(), [0; 0]);
        world.act(GoTo(DesktopNumber(2)));
        assert_eq!(world.on_screen(), [dialog, window]);
    }
}

#[test]
fn sending_a_window_to_where_it_is_or_to_no_desktop_changes_nothing() {
    let mut world = two_desktops();
    world.act(GoTo(DesktopNumber(1)));
    choose(&mut world, |choices| choices.desktops = 3);
    for desktop in [0, 1, 4] {
        world.act(SendTo(1, DesktopNumber(desktop)));
        assert_eq!(world.on_screen(), [2, 1], "to {desktop}");
    }
}

#[test]
fn there_are_as_many_desktops_as_you_chose() {
    let mut world = World::new();
    choose(&mut world, |choices| choices.desktops = 3);
    for (to, on) in [(3, 3), (4, 3), (0, 3), (1, 1)] {
        world.act(GoTo(DesktopNumber(to)));
        assert_eq!(world.desktop(), DesktopNumber(on), "to {to}");
    }
}

#[test]
fn next_and_previous_stop_at_the_ends() {
    let mut world = World::new();
    choose(&mut world, |choices| choices.desktops = 3);
    let mut going = |way: Action| {
        world.act(way);
        world.desktop().0
    };
    assert_eq!([(); 3].map(|()| going(GoToNext)), [2, 3, 3]);
    assert_eq!([(); 3].map(|()| going(GoToPrevious)), [2, 1, 1]);
}

#[test]
fn with_fewer_desktops_no_window_gets_lost() {
    let mut world = world();
    world.act(GoTo(DesktopNumber(5)));
    world.act(SwitchMode);
    let [tile, away] = [open(&mut world), open(&mut world)];
    world.act(Minimise(away));
    choose(&mut world, |choices| choices.desktops = 2);
    assert_eq!(world.desktop(), DesktopNumber(2));
    assert_eq!([tile, away].map(|id| world.desktop_of(id)), [Some(DesktopNumber(2)); 2]);
    // What was minimised still is, and it's still a tile when it comes back.
    assert_eq!(world.on_screen(), [tile]);
    world.act(BringBackLast);
    draw(&mut world);
    assert_eq!([tile, away].map(|id| world.shape(id)), [Shape::Tiled; 2]);
    assert_ne!(world.shown(tile), world.shown(away));
}

#[test]
fn the_empty_desktop_is_the_first_without_any_window() {
    let mut world = two_desktops();
    choose(&mut world, |choices| choices.desktops = 4);
    world.act(GoToEmpty);
    assert_eq!(world.desktop(), DesktopNumber(3));
    // It's empty here already.
    world.act(GoTo(DesktopNumber(4)));
    world.act(GoToEmpty);
    assert_eq!(world.desktop(), DesktopNumber(4));
    // A minimised window is still there, so desktop 2 isn't empty.
    world.act(GoTo(DesktopNumber(2)));
    world.act(Minimise(3));
    world.act(GoToEmpty);
    assert_eq!(world.desktop(), DesktopNumber(3));
    // And without an empty one you stay.
    choose(&mut world, |choices| choices.desktops = 2);
    world.act(GoTo(DesktopNumber(1)));
    world.act(GoToEmpty);
    assert_eq!(world.desktop(), DesktopNumber(1));
}

/// Four windows: a floating one, two tiles and one that you minimised yourself. The first tile is in use.
fn busy_desktop() -> World {
    let mut world = world();
    let [_, away] = [open(&mut world), open(&mut world)];
    world.act(Minimise(away));
    world.act(SwitchMode);
    let [tile, _] = [open(&mut world), open(&mut world)];
    world.act(Use(tile));
    draw(&mut world);
    world
}

fn seen(world: &World) -> Vec<(u64, Option<Place>)> {
    world.visible().into_iter().map(|id| (id, world.shown(id))).collect()
}

#[test]
fn everything_goes_away_together_and_comes_back_as_it_was() {
    let mut world = busy_desktop();
    let before = (seen(&world), world.last_used());
    world.act(ShowDesktop);
    draw(&mut world);
    assert_eq!((seen(&world), world.last_used()), (vec![], None));
    world.act(ShowDesktop);
    draw(&mut world);
    assert_eq!((seen(&world), world.last_used()), before);
}

#[test]
fn a_window_that_opens_meanwhile_goes_and_comes_back_with_the_rest() {
    let mut world = busy_desktop();
    world.act(ShowDesktop);
    let new = open(&mut world);
    assert_eq!(world.on_screen(), [new]);
    world.act(ShowDesktop);
    assert_eq!(world.on_screen(), [0; 0]);
    world.act(ShowDesktop);
    assert_eq!(world.on_screen(), [new, 3, 4, 1]);
}

#[test]
fn a_window_you_brought_back_yourself_isnt_one_of_them_any_more() {
    let mut world = busy_desktop();
    world.act(ShowDesktop);
    world.act(BringBackLast);
    assert_eq!(world.on_screen(), [3]);
    world.act(Minimise(3));
    world.act(ShowDesktop);
    assert_eq!(world.on_screen(), [4, 1]);
}

#[test]
fn each_desktop_shows_itself_alone() {
    let mut world = two_desktops();
    world.act(ShowDesktop);
    world.act(GoTo(DesktopNumber(1)));
    assert_eq!(world.on_screen(), [2, 1]);
    world.act(ShowDesktop);
    world.act(ShowDesktop);
    assert_eq!(world.on_screen(), [2, 1]);
    world.act(GoTo(DesktopNumber(2)));
    assert_eq!(world.on_screen(), [0; 0]);
    world.act(ShowDesktop);
    assert_eq!(world.on_screen(), [3]);
}
