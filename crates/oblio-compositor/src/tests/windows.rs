// Windows come, go, and hear what they should look like.

use oblio_settings::Settings;
use wayland_protocols::xdg::shell::client::xdg_toplevel::State;

use super::{
    app::Heard,
    desk::{ARROWS, Desk, ONE, Q, SHIFT, SUPER, TWO, V},
};

#[test]
fn a_new_window_is_in_front_and_has_the_keyboard() {
    let mut desk = Desk::new();
    let app = desk.app();
    let one = desk.open(app, "one");
    desk.forget();
    let two = desk.open(app, "two");
    assert_eq!(desk.titles(), ["two", "one"]);
    let heard = desk.heard(app);
    let keyboard: Vec<_> =
        heard.into_iter().filter(|heard| matches!(heard, Heard::KeyboardOn(_) | Heard::KeyboardOff(_))).collect();
    assert_eq!(keyboard, [Heard::KeyboardOff(one), Heard::KeyboardOn(two)]);
}

#[test]
fn only_the_window_in_use_hears_that_it_is() {
    let mut desk = Desk::new();
    let app = desk.app();
    let windows = [desk.open(app, "one"), desk.open(app, "two")];
    let in_use = |desk: &mut Desk| windows.map(|id| desk.of(app).asked(id).states.contains(&State::Activated));
    assert_eq!(in_use(&mut desk), [false, true]);
    let window = windows[1];
    desk.of(app).close(window);
    desk.settle();
    assert!(desk.of(app).asked(windows[0]).states.contains(&State::Activated));
}

#[test]
fn super_q_asks_and_the_app_closes_its_window() {
    let mut desk = Desk::new();
    let app = desk.app();
    let (one, two) = (desk.open(app, "one"), desk.open(app, "two"));
    desk.forget();
    desk.keys(&[SUPER, Q]);
    assert!(desk.heard(app).contains(&Heard::Close(two)));
    // Only a question.
    assert_eq!(desk.titles(), ["two", "one"]);
    desk.of(app).close(two);
    desk.settle();
    assert_eq!(desk.titles(), ["one"]);
    assert!(desk.heard(app).contains(&Heard::KeyboardOn(one)));
}

#[test]
fn an_app_that_disappears_takes_its_windows_with_it() {
    let mut desk = Desk::new();
    let (stays, goes) = (desk.app(), desk.app());
    let window = desk.open(stays, "stays");
    desk.open(goes, "goes");
    desk.forget();
    desk.crash(goes);
    assert_eq!(desk.titles(), ["stays"]);
    assert!(desk.heard(stays).contains(&Heard::KeyboardOn(window)));
}

#[test]
fn a_window_keeps_its_look_until_its_app_has_drawn_the_new_one() {
    let mut desk = Desk::new();
    let app = desk.app();
    let window = desk.open(app, "one");
    let before = desk.place("one");
    desk.of(app).answers = false;
    desk.of(app).toplevel_of(window).set_maximized();
    desk.settle();
    assert_eq!(desk.place("one"), before);
    let asked = desk.of(app).asked(window).clone();
    assert!(asked.states.contains(&State::Maximized) && asked.size.0 > before.width, "{asked:?}");
    desk.of(app).answers = true;
    desk.settle();
    assert!(desk.place("one").width > before.width);
}

#[test]
fn a_game_that_starts_fullscreen_hides_nothing_until_it_has_drawn() {
    let mut desk = Desk::new();
    let app = desk.app();
    desk.open(app, "one");
    desk.of(app).answers = false;
    let game = desk.of(app).window_that("game", |_, window| window.set_fullscreen(None));
    desk.settle();
    assert_eq!(desk.titles(), ["one"]);
    desk.of(app).answers = true;
    desk.settle();
    assert_eq!(desk.titles(), ["game"]);
    assert!(desk.of(app).asked(game).states.contains(&State::Fullscreen));
}

#[test]
fn a_window_that_its_app_made_smaller_stays_small() {
    let mut desk = Desk::new();
    let app = desk.app();
    let window = desk.open(app, "one");
    desk.of(app).draw(window, (320, 240));
    desk.settle();
    let small = desk.place("one");
    desk.of(app).toplevel_of(window).set_maximized();
    desk.settle();
    desk.of(app).toplevel_of(window).unset_maximized();
    desk.settle();
    assert_eq!(desk.place("one"), small);
}

#[test]
fn a_window_that_comes_back_on_the_same_surface_works_as_before() {
    let mut desk = Desk::new();
    let app = desk.app();
    let window = desk.open(app, "one");
    desk.of(app).close(window);
    desk.settle();
    assert_eq!(desk.titles(), [""; 0]);
    desk.of(app).window_on(window, "again");
    desk.settle();
    desk.keys(&[SUPER, V]);
    let (place, asked) = (desk.place("again"), desk.of(app).asked(window).clone());
    assert!(asked.states.contains(&State::Activated));
    // Every picture counts once: what we think it was drawn for is what it was drawn for.
    let on_its_way = desk.oblio.windows.get(desk.id("again")).unwrap().on_their_way();
    assert_eq!((on_its_way, place.width), (0, asked.size.0 + 4));
}

#[test]
fn other_settings_count_at_once_and_the_apps_hear_it() {
    let mut desk = Desk::new();
    let app = desk.app();
    let window = desk.open(app, "one");
    desk.keys(&[SUPER, V]);
    let before = desk.place("one");
    let mut choices = desk.oblio.world.choices().clone();
    choices.sizes.outer_gap += 30;
    desk.oblio.use_settings(Settings::default(), choices);
    desk.settle();
    let after = desk.place("one");
    assert_eq!((after.x - before.x, before.width - after.width), (30, 60));
    assert_eq!(desk.of(app).asked(window).size.0, after.width - 4);
}

#[test]
fn two_tiles_of_the_same_size_change_places_at_once() {
    let mut desk = Desk::new();
    let app = desk.app();
    for title in ["one", "two"] {
        desk.open(app, title);
        desk.keys(&[SUPER, V]);
    }
    let before = ["one", "two"].map(|title| desk.place(title));
    let towards_one = if before[0].x < before[1].x { ARROWS[1] } else { ARROWS[2] };
    // Neither app has to draw anything, so nothing else tells us to go on.
    [SUPER, SHIFT, towards_one].iter().for_each(|key| desk.key(*key, true));
    assert_eq!(["two", "one"].map(|title| desk.place(title)), before);
}

#[test]
fn an_app_that_asks_for_what_it_has_still_gets_an_answer() {
    let mut desk = Desk::new();
    let app = desk.app();
    let window = desk.open(app, "one");
    desk.of(app).answers = false;
    assert_eq!(desk.of(app).unanswered(window), 0);
    // It isn't maximised.
    desk.of(app).toplevel_of(window).unset_maximized();
    desk.settle();
    assert_eq!(desk.of(app).unanswered(window), 1);
}

/// It tells an app how fast the screen is, and how big things should be.
#[test]
fn an_app_knows_which_of_its_windows_are_on_the_screen() {
    let mut desk = Desk::new();
    let app = desk.app();
    let (one, two) = (desk.open(app, "one"), desk.open(app, "two"));
    let menu = desk.of(app).menu(two);
    desk.settle();
    let know = |desk: &mut Desk| [one, two].map(|window| desk.of(app).is_on_a_screen(window));
    assert_eq!(know(&mut desk), [true, true]);
    assert!(desk.of(app).is_on_a_screen(menu));
    // Another desktop, and back.
    desk.keys(&[SUPER, TWO]);
    assert_eq!(know(&mut desk), [false, false]);
    desk.keys(&[SUPER, ONE]);
    assert_eq!(know(&mut desk), [true, true]);
    // Behind something that fills the screen.
    desk.of(app).toplevel_of(two).set_fullscreen(None);
    desk.settle();
    assert_eq!(know(&mut desk), [false, true]);
    // The shell's things too.
    let shell = desk.shell();
    desk.of(app).toplevel_of(two).unset_fullscreen();
    let bar = desk.of(shell).bar(40);
    desk.settle();
    assert!(desk.of(shell).is_on_a_screen(bar));
}
