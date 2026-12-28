// The compositor stops, and the next one goes on where it was.

use super::desk::{Desk, SUPER, V};

#[test]
fn windows_come_back_where_they_were() {
    let mut desk = Desk::new();
    let app = desk.app();
    desk.open(app, "one");
    desk.open(app, "two");
    desk.keys(&[SUPER, V]);
    let before = desk.seen();
    let mut desk = desk.restart();
    desk.open(0, "one");
    desk.open(0, "two");
    let mut after = desk.seen();
    after.sort_by_key(|(title, _)| title != &before[0].0);
    assert_eq!(after, before);
}

#[test]
fn a_dialog_with_the_title_of_its_window_comes_back_too() {
    let mut desk = Desk::new();
    let app = desk.app();
    let with_dialog = |desk: &mut Desk| {
        let window = desk.open(app, "same");
        desk.of(app).window_that("same", |app, dialog| dialog.set_parent(Some(app.toplevel_of(window))));
        desk.settle();
    };
    with_dialog(&mut desk);
    let mut desk = desk.restart();
    with_dialog(&mut desk);
    assert_eq!(desk.titles().len(), 2);
}
