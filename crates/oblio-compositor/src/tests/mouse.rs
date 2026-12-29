// The mouse: who hears a click, and what dragging does.

use oblio_world::Shape;

use super::{
    app::Heard,
    desk::{C, Desk, LEFT, ONE, RIGHT, SCREEN, SHIFT, SUPER, T, TWO, V},
};

/// The keyboard and the mouse that this app heard, without what the windows look like.
fn clicks(heard: Vec<Heard>) -> Vec<Heard> {
    heard
        .into_iter()
        .filter(|heard| matches!(heard, Heard::Click(..) | Heard::MouseOn(_) | Heard::MouseOff(_)))
        .collect()
}

#[test]
fn a_click_uses_the_window_and_then_the_app_hears_it() {
    let mut desk = Desk::new();
    let (first, second) = (desk.app(), desk.app());
    let behind = desk.open(first, "behind");
    desk.keys(&[SUPER, V]);
    desk.open(second, "front");
    desk.keys(&[SUPER, V]);
    // Two tiles now, next to each other.
    let place = desk.place("behind");
    desk.forget();
    desk.click(place.x + place.width / 2, place.y + place.height / 2);
    assert_eq!(desk.titles()[0], "behind");
    let heard = desk.heard(first);
    let keyboard = heard.iter().position(|heard| *heard == Heard::KeyboardOn(behind)).unwrap();
    let click = heard.iter().position(|heard| *heard == Heard::Click(LEFT, true)).unwrap();
    assert!(keyboard < click);
    assert_eq!(clicks(heard), [Heard::MouseOn(behind), Heard::Click(LEFT, true), Heard::Click(LEFT, false)]);
    assert_eq!(clicks(desk.heard(second)).iter().filter(|heard| matches!(heard, Heard::Click(..))).count(), 0);
}

#[test]
fn dragging_a_title_bar_moves_the_window_and_no_app_hears_it() {
    let mut desk = Desk::new();
    let app = desk.app();
    desk.open(app, "one");
    let before = desk.place("one");
    let (x, y) = (before.x + 100, before.y + 20);
    desk.forget();
    desk.move_to(x, y);
    desk.press(LEFT);
    desk.move_to(x + 60, y + 30);
    desk.let_go(LEFT);
    let after = desk.place("one");
    assert_eq!((after.x - before.x, after.y - before.y), (60, 30));
    assert!(!desk.heard(app).iter().any(|heard| matches!(heard, Heard::Click(..))));
}

/// Drag a floating window to the left edge.
fn drag_to_the_left(desk: &mut Desk, title: &str) {
    let place = desk.place(title);
    desk.move_to(place.x + 100, place.y + 20);
    desk.press(LEFT);
    desk.move_to(0, 300);
    desk.let_go(LEFT);
}

#[test]
fn a_window_dragged_to_the_left_edge_gets_the_left_half() {
    let mut desk = Desk::new();
    let app = desk.app();
    desk.open(app, "one");
    desk.keys(&[SUPER, V]);
    desk.keys(&[SUPER, V]);
    drag_to_the_left(&mut desk, "one");
    let place = desk.place("one");
    assert!(place.x <= 20 && (place.width - SCREEN.0 / 2).abs() <= 30, "{place:?}");
}

#[test]
fn also_on_a_desktop_where_nothing_was_ever_tiled() {
    let mut desk = Desk::new();
    let app = desk.app();
    desk.keys(&[SUPER, TWO]);
    desk.open(app, "one");
    drag_to_the_left(&mut desk, "one");
    let place = desk.place("one");
    assert!((place.width - SCREEN.0 / 2).abs() <= 30, "{place:?}");
}

#[test]
fn a_tile_that_you_drag_floats_where_new_windows_float_and_only_there() {
    // By its title bar, and by anything else with Super.
    for (tiles, by_its_bar) in [(false, true), (false, false), (true, true), (true, false)] {
        let mut desk = Desk::new();
        let app = desk.app();
        desk.keys(&[SUPER, T]);
        desk.open(app, "one");
        desk.open(app, "two");
        if !tiles {
            desk.keys(&[SUPER, T]);
        }
        let tile = desk.place("two");
        let y = if by_its_bar { tile.y + 20 } else { tile.y + tile.height / 2 };
        desk.move_to(tile.x + 100, y);
        if !by_its_bar {
            desk.key(SUPER, true);
        }
        desk.press(LEFT);
        desk.move_to(500, 300);
        desk.let_go(LEFT);
        if !by_its_bar {
            desk.key(SUPER, false);
        }
        let id = desk.id("two");
        let what = format!("tiles {tiles}, by its bar {by_its_bar}");
        assert_eq!(desk.oblio.world.shape(id) == Shape::Tiled, tiles, "{what}");
    }
}

#[test]
fn a_window_that_closes_while_you_drag_it_leaves_nothing_behind() {
    let mut desk = Desk::new();
    let app = desk.app();
    desk.open(app, "one");
    let two = desk.open(app, "two");
    let place = desk.place("two");
    desk.move_to(place.x + 100, place.y + 20);
    desk.press(LEFT);
    desk.of(app).close(two);
    desk.settle();
    desk.move_to(200, 200);
    desk.let_go(LEFT);
    desk.forget();
    let place = desk.place("one");
    desk.click(place.x + place.width / 2, place.y + place.height / 2);
    assert!(clicks(desk.heard(app)).contains(&Heard::Click(LEFT, true)));
}

#[test]
fn a_tile_that_comes_back_under_the_mouse_hears_that_its_there() {
    let mut desk = Desk::new();
    let app = desk.app();
    let window = desk.open(app, "one");
    desk.keys(&[SUPER, V]);
    desk.move_to(500, 300);
    assert_eq!(desk.of(app).has().1, Some(window));
    desk.keys(&[SUPER, C]);
    assert_eq!(desk.of(app).has().1, None);
    desk.keys(&[SUPER, SHIFT, C]);
    assert_eq!(desk.of(app).has().1, Some(window));
}

#[test]
fn the_buttons_on_a_title_bar_do_what_they_say_when_you_let_go_on_them() {
    let mut desk = Desk::new();
    let app = desk.app();
    let window = desk.open(app, "one");
    let place = desk.place("one");
    let (close, y) = (place.x + place.width - 18, place.y + 18);
    // Sliding off it before you let go changes your mind.
    desk.move_to(close, y);
    desk.press(LEFT);
    desk.move_to(close, y + 100);
    desk.let_go(LEFT);
    assert!(!desk.heard(app).contains(&Heard::Close(window)));
    desk.click(close, y);
    assert!(desk.heard(app).contains(&Heard::Close(window)));
}

#[test]
fn a_double_click_on_a_title_bar_maximises_and_the_next_one_goes_back() {
    let mut desk = Desk::new();
    let app = desk.app();
    desk.open(app, "one");
    let before = desk.place("one");
    let double_click = |desk: &mut Desk| {
        let place = desk.place("one");
        desk.click(place.x + 100, place.y + 20);
        desk.press(LEFT);
        desk.let_go(LEFT);
    };
    double_click(&mut desk);
    assert!(desk.place("one").width > before.width);
    double_click(&mut desk);
    assert_eq!(desk.place("one"), before);
}

#[test]
fn what_you_select_goes_on_outside_the_window() {
    let mut desk = Desk::new();
    let app = desk.app();
    desk.open(app, "one");
    let place = desk.place("one");
    desk.move_to(place.x + 50, place.y + 100);
    desk.press(LEFT);
    desk.of(app).moves();
    // Past the window there's nobody else, and still each step counts.
    desk.move_to(place.x - 20, place.y + 100);
    desk.move_to(place.x - 40, place.y + 100);
    let steps: Vec<f64> = desk.of(app).moves().into_iter().map(|(x, _)| x).collect();
    assert_eq!(steps, [-22.0, -42.0]);
    desk.let_go(LEFT);
    assert_eq!(desk.of(app).has().1, None);
}

#[test]
fn an_app_hears_where_the_mouse_is_once() {
    let mut desk = Desk::new();
    let app = desk.app();
    let window = desk.open(app, "one");
    let place = desk.place("one");
    desk.move_to(place.x + 50, place.y + 100);
    desk.move_to(place.x + 60, place.y + 100);
    desk.of(app).moves();
    for _ in 0..5 {
        desk.of(app).draw(window, (300, 200));
        desk.settle();
    }
    assert_eq!(desk.of(app).moves(), []);
}

#[test]
fn a_button_that_you_press_is_forgotten_when_its_window_goes_away() {
    let mut desk = Desk::new();
    let app = desk.app();
    let window = desk.open(app, "one");
    let place = desk.place("one");
    desk.move_to(place.x + place.width - 18, place.y + 18);
    desk.press(LEFT);
    // There and back: you're on the button again, but that's another moment.
    desk.keys(&[SUPER, TWO]);
    desk.keys(&[SUPER, ONE]);
    desk.let_go(LEFT);
    assert!(!desk.heard(app).contains(&Heard::Close(window)));
}

/// Super and the right button in each of the nine parts, and then towards the middle, far enough to leave room for a window at the edge
/// of the screen. Only the edges of that part move, and it makes no difference whether the window floats or is a tile.
#[test]
fn super_and_the_right_button_pull_the_edges_of_the_part_that_youre_in() {
    for (tiled, part) in [false, true].into_iter().flat_map(|tiled| (0..9).map(move |part| (tiled, part))) {
        let mut desk = Desk::new();
        let app = desk.app();
        for title in ["one", "two"] {
            desk.open(app, title);
            if tiled {
                desk.keys(&[SUPER, V]);
            }
        }
        let before = desk.place("two");
        let (column, row) = (part % 3, part / 3);
        // A bit left of the middle of each part, so in the middle one it's the left half.
        let at = |part: i32, start: i32, length: i32| start + length * (2 * part + 1) / 6 - 5;
        let (x, y) = (at(column, before.x, before.width), at(row, before.y, before.height));
        desk.move_to(x, y);
        desk.key(SUPER, true);
        desk.press(RIGHT);
        let to_the_middle = |part: i32| if part == 2 { -180 } else { 180 };
        desk.move_to(x + to_the_middle(column), y + to_the_middle(row));
        desk.let_go(RIGHT);
        desk.key(SUPER, false);

        let after = desk.place("two");
        let moved = |before: i32, after: i32| after - before;
        let edges = [
            moved(before.x, after.x),
            moved(before.x + before.width, after.x + after.width),
            moved(before.y, after.y),
            moved(before.y + before.height, after.y + after.height),
        ];
        let (left, right, top) = (column == 0 || part == 4, column == 2, row == 0);
        let wanted =
            [(left, 180), (right, -180), (top, 180), (row == 2, -180)].map(|(moves, by)| i32::from(moves) * by);
        assert_eq!(edges, wanted, "part {part}, tiled: {tiled}");
    }
}
