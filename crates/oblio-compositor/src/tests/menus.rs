// Menus and other popups.

use super::{
    app::Heard,
    desk::{Desk, F, LEFT, RIGHT, SCREEN, SUPER, TWO, V},
};

/// A window, and a click in the middle of it that's still down.
fn pressed_in_a_window(desk: &mut Desk, app: usize) -> usize {
    let window = desk.open(app, "one");
    let place = desk.place("one");
    desk.move_to(place.x + place.width / 2, place.y + place.height / 2);
    desk.press(RIGHT);
    window
}

#[test]
fn a_menu_gets_the_keyboard_and_gives_it_back() {
    let mut desk = Desk::new();
    let app = desk.app();
    let window = pressed_in_a_window(&mut desk, app);
    desk.forget();
    let menu = desk.of(app).menu(window);
    desk.settle();
    desk.let_go(RIGHT);
    assert!(desk.heard(app).contains(&Heard::KeyboardOn(menu)));
    desk.of(app).close(menu);
    desk.settle();
    assert!(desk.heard(app).contains(&Heard::KeyboardOn(window)));
}

#[test]
fn a_click_somewhere_else_closes_it() {
    let mut desk = Desk::new();
    let app = desk.app();
    let window = pressed_in_a_window(&mut desk, app);
    let menu = desk.of(app).menu(window);
    desk.settle();
    desk.let_go(RIGHT);
    desk.forget();
    desk.click(2, 598);
    assert!(desk.heard(app).contains(&Heard::MenuGone(menu)));
}

#[test]
fn a_popup_moves_over_to_stay_on_the_screen() {
    let mut desk = Desk::new();
    let app = desk.app();
    let window = desk.open(app, "one");
    desk.keys(&[SUPER, V]);
    let place = desk.place("one");
    // In the middle it just goes where the app wants it: the picture starts at the place's corner, inside the border and the bar.
    desk.of(app).popups_at = (100, 100);
    let popup = desk.of(app).popup(|_| window, false);
    desk.settle();
    let (x, y) = desk.popups()[0];
    assert!((100..150).contains(&(x - place.x)) && (100..150).contains(&(y - place.y)), "{x}, {y} in {place:?}");
    desk.of(app).close(popup);
    // In the corner there's no room for it. It's 100 x 80.
    desk.of(app).popups_at = (place.width - 10, place.height - 50);
    desk.of(app).popup(|_| window, false);
    desk.settle();
    assert_eq!(desk.popups(), [(SCREEN.0 - 100, SCREEN.1 - 80)]);
}

#[test]
fn a_popup_stays_out_of_the_bars_room_except_over_a_fullscreen_window() {
    let mut desk = Desk::new();
    let (app, shell) = (desk.app(), desk.shell());
    desk.of(shell).bar(40);
    let window = desk.open(app, "one");
    desk.keys(&[SUPER, V]);
    desk.of(app).popups_at = (10, -400);
    let popup = desk.of(app).popup(|_| window, false);
    desk.settle();
    assert_eq!(desk.popups()[0].1, 40);
    desk.of(app).close(popup);
    desk.keys(&[SUPER, F]);
    desk.of(app).popup(|_| window, false);
    desk.settle();
    assert_eq!(desk.popups()[0].1, 0);
}

#[test]
fn a_menu_closes_when_you_go_to_another_desktop() {
    let mut desk = Desk::new();
    let app = desk.app();
    let window = pressed_in_a_window(&mut desk, app);
    let menu = desk.of(app).menu(window);
    desk.settle();
    desk.let_go(RIGHT);
    assert!(!desk.heard(app).contains(&Heard::MenuGone(menu)));
    desk.keys(&[SUPER, TWO]);
    assert!(desk.heard(app).contains(&Heard::MenuGone(menu)));
}

#[test]
fn a_window_that_you_dont_use_cant_open_a_menu() {
    let mut desk = Desk::new();
    let (app, other) = (desk.app(), desk.app());
    let window = pressed_in_a_window(&mut desk, app);
    desk.let_go(RIGHT);
    let used = desk.open(other, "two");
    let menu = desk.of(app).menu(window);
    desk.settle();
    assert!(desk.heard(app).contains(&Heard::MenuGone(menu)));
    assert_eq!(desk.of(other).has().0, Some(used));
}

#[test]
fn a_submenu_that_opens_by_itself_gets_the_keyboard() {
    let mut desk = Desk::new();
    let app = desk.app();
    let window = pressed_in_a_window(&mut desk, app);
    let menu = desk.of(app).menu(window);
    desk.settle();
    desk.let_go(RIGHT);
    desk.forget();
    let inside = desk.of(app).menu(menu);
    desk.settle();
    let mut keyboard = desk.heard(app).into_iter().filter(|heard| matches!(heard, Heard::KeyboardOn(_)));
    assert_eq!(keyboard.next_back(), Some(Heard::KeyboardOn(inside)));
}

#[test]
fn a_menu_that_comes_too_late_is_refused_and_its_app_lives() {
    let mut desk = Desk::new();
    let (slow, shell) = (desk.app(), desk.shell());
    let background = desk.of(shell).bar(40);
    desk.settle();
    let window = pressed_in_a_window(&mut desk, slow);
    desk.let_go(RIGHT);
    // The slow app is still busy when you ask the bar for its menu.
    desk.move_to(500, 20);
    desk.press(LEFT);
    let menu = desk.of(shell).menu(background);
    desk.settle();
    desk.let_go(LEFT);
    let late = desk.of(slow).menu(window);
    desk.settle();
    assert!(!desk.of(slow).cut_off);
    assert!(desk.heard(slow).contains(&Heard::MenuGone(late)));
    assert!(!desk.heard(shell).contains(&Heard::MenuGone(menu)));
}

#[test]
fn a_menu_that_you_pressed_in_hears_when_you_let_go_outside_of_it() {
    let mut desk = Desk::new();
    let app = desk.app();
    let window = pressed_in_a_window(&mut desk, app);
    let menu = desk.of(app).menu(window);
    desk.settle();
    desk.let_go(RIGHT);
    let place = desk.place("one");
    // It starts at 10, 10 in the picture and is 100 x 80.
    let on_the_menu = (place.x + 50, place.y + 32 + 40);
    desk.move_to(on_the_menu.0, on_the_menu.1);
    desk.forget();
    desk.press(LEFT);
    desk.move_to(2, 598);
    desk.let_go(LEFT);
    let heard = desk.heard(app);
    let pressed_and_let_go = [Heard::Click(LEFT, true), Heard::Click(LEFT, false)];
    assert!(pressed_and_let_go.iter().all(|click| heard.contains(click)), "{heard:?}");
    assert!(!heard.contains(&Heard::MenuGone(menu)));
}

#[test]
fn with_a_button_down_you_can_go_from_a_menu_to_the_one_that_came_out_of_it() {
    let mut desk = Desk::new();
    let app = desk.app();
    let window = pressed_in_a_window(&mut desk, app);
    let menu = desk.of(app).menu(window);
    desk.settle();
    desk.let_go(RIGHT);
    desk.of(app).popups_at = (100, 10);
    let inside = desk.of(app).menu(menu);
    desk.settle();
    // The one in front is first. Each is 100 x 80.
    let places = desk.popups();
    let on = |(x, y): (i32, i32), desk: &mut Desk| desk.move_to(x + 50, y + 40);
    on(places[1], &mut desk);
    assert_eq!(desk.of(app).has().1, Some(menu));
    desk.press(LEFT);
    on(places[0], &mut desk);
    assert_eq!(desk.of(app).has().1, Some(inside));
    // Beside both of them, it's still for the one that you pressed.
    desk.move_to(2, 598);
    assert_eq!(desk.of(app).has().1, Some(menu));
    desk.let_go(LEFT);
    assert_eq!(desk.of(app).has().1, None);
}

#[test]
fn an_app_can_close_a_menu_and_open_the_next_one_at_once() {
    let mut desk = Desk::new();
    let app = desk.app();
    let window = pressed_in_a_window(&mut desk, app);
    let first = desk.of(app).menu(window);
    desk.settle();
    desk.let_go(RIGHT);
    desk.of(app).close(first);
    let second = desk.of(app).menu(window);
    desk.settle();
    assert!(!desk.heard(app).contains(&Heard::MenuGone(second)));
    assert_eq!(desk.of(app).has().0, Some(second));
}

#[test]
fn a_menu_that_was_closed_a_moment_ago_isnt_in_the_way_of_another() {
    let mut desk = Desk::new();
    // Only the shell has a bar.
    let app = desk.shell();
    let bar = desk.of(app).bar(40);
    let window = desk.open(app, "one");
    desk.move_to(500, 20);
    desk.press(LEFT);
    let of_the_bar = desk.of(app).menu(bar);
    desk.settle();
    desk.let_go(LEFT);
    desk.of(app).close(of_the_bar);
    let of_the_window = desk.of(app).menu(window);
    desk.settle();
    assert!(!desk.heard(app).contains(&Heard::MenuGone(of_the_window)));
    assert_eq!(desk.of(app).has().0, Some(of_the_window));
}
