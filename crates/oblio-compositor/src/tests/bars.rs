// Bars and other things on a layer.

use wayland_protocols_wlr::layer_shell::v1::client::{
    zwlr_layer_shell_v1::Layer, zwlr_layer_surface_v1::KeyboardInteractivity,
};

use super::{
    app::Heard,
    desk::{Desk, F, ONE, SCREEN, SUPER, V},
};

#[test]
fn a_bar_is_as_wide_as_the_screen_and_tiles_leave_it_its_room() {
    let mut desk = Desk::new();
    let (app, shell) = (desk.app(), desk.shell());
    desk.open(app, "one");
    desk.keys(&[SUPER, V]);
    let before = desk.place("one");
    let bar = desk.of(shell).bar(40);
    desk.settle();
    assert_eq!(desk.of(shell).asked(bar).size, (SCREEN.0, 40));
    let after = desk.place("one");
    assert_eq!((after.y - before.y, before.height - after.height), (40, 40));
    desk.of(shell).close(bar);
    desk.settle();
    assert_eq!(desk.place("one"), before);
}

#[test]
fn a_launcher_takes_the_keyboard_and_gives_it_back() {
    let mut desk = Desk::new();
    let (app, shell) = (desk.app(), desk.shell());
    let window = desk.open(app, "one");
    desk.forget();
    let launcher = desk.of(shell).on_layer(Layer::Overlay, 200, KeyboardInteractivity::Exclusive);
    desk.settle();
    assert!(desk.heard(shell).contains(&Heard::KeyboardOn(launcher)));
    assert!(desk.heard(app).contains(&Heard::KeyboardOff(window)));
    desk.of(shell).close(launcher);
    desk.settle();
    assert!(desk.heard(app).contains(&Heard::KeyboardOn(window)));
}

#[test]
fn a_fullscreen_window_covers_the_bar_and_gets_the_clicks_there() {
    let mut desk = Desk::new();
    let (app, shell) = (desk.app(), desk.shell());
    let bar = desk.of(shell).bar(40);
    let window = desk.open(app, "one");
    desk.move_to(500, 10);
    assert_eq!((desk.of(shell).has().1, desk.of(app).has().1), (Some(bar), None));
    desk.keys(&[SUPER, F]);
    assert_eq!((desk.of(shell).has().1, desk.of(app).has().1), (None, Some(window)));
    desk.keys(&[SUPER, F]);
    assert_eq!((desk.of(shell).has().1, desk.of(app).has().1), (Some(bar), None));
}

#[test]
fn a_bar_that_hides_gives_its_room_away_and_can_come_back() {
    let mut desk = Desk::new();
    let (app, shell) = (desk.app(), desk.shell());
    desk.open(app, "one");
    desk.keys(&[SUPER, V]);
    let without = desk.place("one");
    let bar = desk.of(shell).bar(40);
    desk.settle();
    let with = desk.place("one");
    for _ in 0..2 {
        desk.of(shell).hide(bar);
        desk.settle();
        assert_eq!(desk.place("one"), without);
        desk.of(shell).ask(bar);
        desk.settle();
        assert_eq!(desk.place("one"), with);
    }
}

#[test]
fn a_bar_that_you_click_has_the_keyboard_until_you_go_back_to_a_window() {
    let mut desk = Desk::new();
    let (app, shell) = (desk.app(), desk.shell());
    desk.open(app, "one");
    let bar = desk.of(shell).on_layer(Layer::Top, 40, KeyboardInteractivity::OnDemand);
    desk.settle();
    let has = |desk: &mut Desk| (desk.of(shell).has().0, desk.of(app).has().0.is_some());
    assert_eq!(has(&mut desk), (None, true));
    let place = desk.place("one");
    let ways_back: [&dyn Fn(&mut Desk); 3] = [
        &|desk| desk.click(place.x + place.width / 2, place.y + place.height / 2),
        &|desk| desk.keys(&[SUPER, ONE]),
        &|desk| _ = desk.open(app, "two"),
    ];
    for way_back in ways_back {
        desk.click(500, 20);
        assert_eq!(has(&mut desk), (Some(bar), false));
        way_back(&mut desk);
        assert_eq!(has(&mut desk), (None, true));
    }
}

#[test]
fn an_app_can_close_its_bar_and_make_a_new_one_on_the_same_surface() {
    let mut desk = Desk::new();
    let shell = desk.shell();
    let bar = desk.of(shell).on_layer(Layer::Top, 40, KeyboardInteractivity::OnDemand);
    desk.settle();
    desk.click(500, 20);
    assert_eq!(desk.of(shell).has().0, Some(bar));
    desk.of(shell).close(bar);
    desk.settle();
    assert!(!desk.of(shell).cut_off);
    desk.of(shell).use_for_layer(bar, Layer::Top, 30, KeyboardInteractivity::OnDemand);
    desk.settle();
    assert_eq!(desk.of(shell).asked(bar).size, (SCREEN.0, 30));
    // It's a new one, so it needs a click of its own.
    assert_eq!(desk.of(shell).has().0, None);
    desk.click(500, 20);
    assert_eq!(desk.of(shell).has().0, Some(bar));
}

/// An app could draw a false bar with them, or a password box over everything.
#[test]
fn only_the_shell_can_draw_bars() {
    const LAYERS: &str = "zwlr_layer_shell_v1";
    let mut desk = Desk::new();
    let (shell, app, sly) = (desk.shell(), desk.app(), desk.app());
    let number = desk.of(shell).offered(LAYERS).unwrap();
    assert_eq!((desk.of(app).offered(LAYERS), desk.of(app).offered("xdg_wm_base").is_some()), (None, true));
    // One that guesses the number is cut off, and everyone else goes on.
    desk.of(sly).guess_layers(number);
    desk.settle();
    assert!(desk.of(sly).cut_off);
    desk.of(shell).bar(40);
    desk.open(app, "one");
    assert!(!desk.of(shell).cut_off && !desk.of(app).cut_off);
    assert_eq!(desk.titles(), ["one"]);
}
