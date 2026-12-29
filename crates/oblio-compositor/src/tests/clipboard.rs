// Copy and paste.

use super::{
    app::Heard,
    desk::{Desk, LEFT, MIDDLE, SUPER, T, TWO},
};

/// It asks, both apps get their turn, and then the text is there.
fn paste(desk: &mut Desk, app: usize) -> Option<String> {
    let pasted = desk.of(app).paste();
    desk.settle();
    pasted.map(|pasted| pasted.text())
}

/// Two apps next to each other. You use the first one, and copied "hello" there.
fn two_apps() -> (Desk, usize, usize) {
    let mut desk = Desk::new();
    desk.keys(&[SUPER, T]);
    let (one, two) = (desk.app(), desk.app());
    desk.open(one, "one");
    desk.open(two, "two");
    let (x, y) = desk.place("one").middle();
    desk.click(x, y);
    desk.of(one).copy("hello");
    desk.settle();
    (desk, one, two)
}

#[test]
fn only_the_app_that_you_use_can_paste_and_copy() {
    let (mut desk, one, two) = two_apps();
    assert_eq!(paste(&mut desk, one).as_deref(), Some("hello"));
    assert_eq!(paste(&mut desk, two), None);
    let (x, y) = desk.place("two").middle();
    desk.click(x, y);
    assert_eq!(paste(&mut desk, two).as_deref(), Some("hello"));
    // The first one can't put something else there now.
    desk.of(one).copy("not now");
    desk.settle();
    assert_eq!(paste(&mut desk, two).as_deref(), Some("hello"));
    desk.of(two).copy("another");
    desk.settle();
    assert_eq!(paste(&mut desk, two).as_deref(), Some("another"));
}

#[test]
fn an_app_that_opens_later_or_on_another_desktop_can_paste_too() {
    let (mut desk, _, _) = two_apps();
    desk.keys(&[SUPER, TWO]);
    let late = desk.app();
    desk.open(late, "late");
    assert_eq!(paste(&mut desk, late).as_deref(), Some("hello"));
}

#[test]
fn it_goes_with_the_app_that_had_it() {
    let (mut desk, one, two) = two_apps();
    desk.crash(one);
    // It's the second one in the list no longer.
    let two = two - 1;
    let (x, y) = desk.place("two").middle();
    desk.click(x, y);
    assert_eq!(paste(&mut desk, two), None);
}

/// No app hears a click of ours, and still the window you clicked on is the one that may paste now.
#[test]
fn moving_a_window_loses_nothing() {
    let (mut desk, _, two) = two_apps();
    let (x, y) = desk.place("two").middle();
    desk.move_to(x, y);
    desk.key(SUPER, true);
    desk.press(LEFT);
    desk.move_to(x - 60, y + 40);
    desk.let_go(LEFT);
    desk.key(SUPER, false);
    assert_eq!(paste(&mut desk, two).as_deref(), Some("hello"));
}

/// The rule is `APP-8`: not what you selected, in any app, and not what you copied instead.
#[test]
fn the_middle_button_doesnt_paste() {
    let (mut desk, one, two) = two_apps();
    let click = |desk: &mut Desk, title: &str| {
        let (x, y) = desk.place(title).middle();
        desk.move_to(x, y);
        desk.forget();
        desk.press(MIDDLE);
    };
    for (app, title) in [(two, "two"), (one, "one")] {
        desk.of(one).select("selected");
        desk.settle();
        click(&mut desk, title);
        assert!(desk.heard(app).contains(&Heard::Click(MIDDLE, true)), "it's still a click");
        assert!(desk.of(app).paste_selected().is_none(), "{title}");
        desk.let_go(MIDDLE);
        assert_eq!(paste(&mut desk, app).as_deref(), Some("hello"), "what you copied stays");
        let (x, y) = desk.place("one").middle();
        desk.click(x, y);
    }
    // Firefox pastes what you copied when there's no such thing as selected text.
    assert!(desk.of(one).offered("zwp_primary_selection_device_manager_v1").is_some());
}

/// With the keys for it, some terminals paste what's selected.
#[test]
fn what_you_select_and_what_you_copy_are_two_things() {
    let (mut desk, one, two) = two_apps();
    desk.of(one).select("selected");
    desk.settle();
    let (x, y) = desk.place("two").middle();
    desk.click(x, y);
    let selected = desk.of(two).paste_selected();
    desk.settle();
    assert_eq!(selected.map(|selected| selected.text()).as_deref(), Some("selected"));
    assert_eq!(paste(&mut desk, two).as_deref(), Some("hello"));
}
