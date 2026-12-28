//! After a restart of the compositor, windows come back to where they were.

mod common;

use common::*;
use oblio_world::{DesktopNumber, Place, Shape, World};

/// The compositor stops, and the next one reads what this one wrote down.
fn restart(world: &World) -> World {
    let mut new: World = serde_json::from_str(&serde_json::to_string(world).unwrap()).unwrap();
    arrange(&mut new, (1000, 600), &[]);
    new.choose(world.choices().clone());
    new
}

/// An app makes a window, and it opens. It isn't drawn yet.
fn make(world: &mut World, process: i32) -> u64 {
    make_called(world, process, "")
}

fn make_called(world: &mut World, process: i32, title: &str) -> u64 {
    let id = world.create(process);
    world.set_title(id, title.to_owned());
    world.open(id, MIDDLE, false)
}

fn places(world: &World, windows: &[u64]) -> Vec<Option<Place>> {
    windows.iter().map(|id| world.shown(*id)).collect()
}

/// Three tiles of different sizes, each from its own app.
fn three_tiles() -> (World, [u64; 3]) {
    let mut world = world();
    world.act(SwitchMode);
    let windows = [1, 2, 3].map(|process| {
        let id = make(&mut world, process);
        draw(&mut world);
        id
    });
    pull(&mut world, windows[0], RIGHT, (120, 0));
    (world, windows)
}

#[test]
fn tiles_come_back_whatever_app_is_first() {
    let (old, windows) = three_tiles();
    let mut world = restart(&old);
    for process in [3, 1, 2] {
        assert_eq!(make(&mut world, process), windows[process as usize - 1]);
        draw(&mut world);
    }
    assert_eq!(places(&world, &windows), places(&old, &windows));
    assert_eq!(world.on_screen(), old.on_screen());
}

#[test]
fn a_tile_has_its_size_before_the_others_are_back() {
    let (old, windows) = three_tiles();
    let mut world = restart(&old);
    make(&mut world, 2);
    assert_eq!(world.deal(windows[1]), old.deal(windows[1]));
    draw(&mut world);
    assert_eq!(world.shown(windows[1]), old.shown(windows[1]));
}

#[test]
fn a_floating_window_comes_back_also_when_it_was_partly_off_the_screen() {
    let mut old = world();
    let id = make(&mut old, 1);
    draw(&mut old);
    drag(&mut old, id, (450, 200));
    pull(&mut old, id, LEFT, (-37, 0));
    let mut world = restart(&old);
    make(&mut world, 1);
    draw(&mut world);
    assert_eq!(world.shown(id), old.shown(id));
}

#[test]
fn windows_with_the_same_title_come_back_newest_first() {
    let mut old = world();
    let windows = [make(&mut old, 7), make(&mut old, 7), make(&mut old, 7)];
    draw(&mut old);
    old.act(Use(windows[0]));
    old.happens(Closed(windows[1]));
    let mut world = restart(&old);
    assert_eq!([make(&mut world, 7), make(&mut world, 7)], [windows[2], windows[0]]);
    assert_eq!(world.last_used(), Some(windows[0]));
    // What it opens from now on is new.
    assert!(!windows.contains(&make(&mut world, 7)));
}

#[test]
fn a_title_says_which_window_it_is_whatever_order_they_come_in() {
    let mut old = world();
    let windows = ["one", "two", "three"].map(|title| make_called(&mut old, 7, title));
    let mut world = restart(&old);
    // This one has another title by now. It gets what's left.
    let back = ["two", "one", "new"].map(|title| make_called(&mut world, 7, title));
    assert_eq!(back, [windows[1], windows[0], windows[2]]);
}

#[test]
fn a_dialog_and_its_window_find_each_other_whoever_is_first() {
    let mut old = world();
    let main = make_called(&mut old, 7, "main");
    let dialog = old.create(7);
    old.set_title(dialog, "dialog".to_owned());
    old.happens(HasOwner(dialog, Some(main)));
    old.open(dialog, MIDDLE, false);
    old.act(Minimise(dialog));
    assert!(old.on_screen().is_empty());

    // The dialog opens first, and its window has only been made.
    let mut world = restart(&old);
    let new = world.create(7);
    world.set_title(new, "main".to_owned());
    let its_dialog = world.create(7);
    world.set_title(its_dialog, "dialog".to_owned());
    world.happens(HasOwner(its_dialog, Some(new)));
    assert_eq!(world.open(its_dialog, MIDDLE, false), dialog);
    assert_eq!(world.open(new, MIDDLE, false), main);
    assert!(world.on_screen().is_empty());
    world.act(BringBackLast);
    assert_eq!(world.on_screen(), [dialog, main]);
}

#[test]
fn desktops_minimised_and_covering_windows_stay_what_they_were() {
    let mut old = world();
    let [away, big, other] = [1, 2, 3].map(|process| make(&mut old, process));
    old.happens(Closed(other));
    old.act(Minimise(away));
    old.act(SwitchMaximised(big));
    old.act(GoTo(DesktopNumber(3)));
    old.act(SwitchMode);
    let full = make(&mut old, 4);
    old.act(SwitchFullscreen(full));
    draw(&mut old);

    let mut world = restart(&old);
    assert_eq!(world.desktop(), DesktopNumber(3));
    [1, 2, 4].into_iter().for_each(|process| _ = make(&mut world, process));
    draw(&mut world);
    assert_eq!(world.visible(), [full]);
    assert_eq!(world.shape(full), Shape::Fullscreen);
    world.act(GoTo(DesktopNumber(1)));
    assert_eq!(world.on_screen(), [big]);
    assert_eq!(world.shape(big), Shape::Maximised);
    world.act(BringBackLast);
    assert_eq!(world.last_used(), Some(away));
}

#[test]
fn an_app_that_is_gone_leaves_its_place_to_the_others() {
    let (old, windows) = three_tiles();
    let mut world = restart(&old);
    make(&mut world, 1);
    draw(&mut world);
    assert_eq!(world.awaited(), [2, 3]);
    world.happens(StaysAway { process: 2 });
    world.happens(StaysAway { process: 3 });
    draw(&mut world);
    assert_eq!(world.shown(windows[0]), place(0, 0, 1000, 600).map(|all| all.inside(world.choices().sizes.outer_gap)));
}

#[test]
fn a_window_that_did_not_come_back_yet_is_not_there() {
    let (old, windows) = three_tiles();
    let mut world = restart(&old);
    assert!(world.on_screen().is_empty() && world.visible().is_empty() && world.awake().is_empty());
    assert_eq!(world.last_used(), None);
    world.act(BringBackLast);
    world.act(UsePrevious);
    assert!(windows.iter().all(|id| world.deal(*id).is_none() && world.shown(*id).is_none()));
}

#[test]
fn two_restarts_in_a_row_lose_nothing() {
    let (old, windows) = three_tiles();
    let mut halfway = restart(&old);
    make(&mut halfway, 2);
    draw(&mut halfway);
    let mut world = restart(&halfway);
    [1, 2, 3].into_iter().for_each(|process| _ = make(&mut world, process));
    draw(&mut world);
    assert_eq!(places(&world, &windows), places(&old, &windows));
}

#[test]
fn what_you_opened_in_the_meantime_is_not_hidden_by_what_comes_back() {
    let mut old = world();
    let big = make(&mut old, 1);
    old.act(SwitchMaximised(big));
    draw(&mut old);
    let mut world = restart(&old);
    world.act(SwitchMode);
    let new = make(&mut world, 2);
    draw(&mut world);
    make(&mut world, 1);
    draw(&mut world);
    assert!(world.visible().contains(&new));
}

#[test]
fn a_world_from_before_you_could_show_the_desktop_still_comes_back() {
    let (old, windows) = three_tiles();
    let mut text: serde_json::Value = serde_json::to_value(&old).unwrap();
    assert!(text.as_object_mut().unwrap().remove("away_together").is_some());
    let world: World = serde_json::from_value(text).unwrap();
    assert_eq!(windows.map(|id| world.desktop_of(id)), [Some(DesktopNumber(1)); 3]);
}
