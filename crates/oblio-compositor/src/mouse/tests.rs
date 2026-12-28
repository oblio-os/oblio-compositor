use std::time::Duration;

use oblio_world::{Action, Edges};
use smithay::backend::input::{Axis, AxisSource};
use xcursor::parser::Image;

use super::{
    Click, Mouse, Over,
    cursors::{nearest, turn},
    motion::scroll,
};
use crate::title_bar::Button;

fn image((size, delay): (u32, u32)) -> Image {
    let (width, height) = (size, size);
    Image { size, width, height, xhot: 0, yhot: 0, delay, pixels_rgba: Vec::new(), pixels_argb: Vec::new() }
}

#[test]
fn you_get_the_nearest_size_with_all_its_pictures() {
    let sizes = [(24, 1), (24, 2), (48, 1), (48, 2), (96, 1)];
    for (wanted, got) in [(1, vec![(24, 1), (24, 2)]), (30, vec![(24, 1), (24, 2)]), (500, vec![(96, 1)])] {
        let found = nearest(sizes.map(image).to_vec(), wanted);
        assert_eq!(found.iter().map(|image| (image.size, image.delay)).collect::<Vec<_>>(), got, "for {wanted}");
    }
    assert_eq!(nearest(Vec::new(), 24), []);
}

#[test]
fn a_moving_cursor_goes_round_and_a_still_one_never_wakes_us() {
    let ms = Duration::from_millis;
    let three = [ms(50), ms(100), ms(50)];
    for (time, picture, left) in [(0, 0, 50), (49, 0, 1), (50, 1, 100), (199, 2, 1), (200, 0, 50), (2060, 1, 90)] {
        assert_eq!(turn(&three, ms(time)), Some((picture, Some(ms(left)))), "after {time} ms");
    }
    assert_eq!(turn(&[ms(50)], ms(500)), Some((0, None)));
    assert_eq!(turn(&[], ms(500)), None);
}

#[test]
fn a_double_click_is_quick_and_in_one_spot() {
    let mut mouse = Mouse::new();
    assert_eq!([1000, 1200, 1300].map(|time| mouse.is_double_click(time)), [false, true, false]);
    // Too late, and then too far away.
    assert!(!mouse.is_double_click(1800));
    mouse.at.x += 20.0;
    assert!(!mouse.is_double_click(1900));
    assert!(mouse.is_double_click(2000));
}

#[test]
fn an_app_hears_when_your_fingers_leave_the_touchpad() {
    let finger = |x, y| scroll(0, AxisSource::Finger, false, [(Axis::Horizontal, x, None), (Axis::Vertical, y, None)]);
    let moving = finger(None, Some(-4.0));
    assert_eq!((moving.axis, moving.stop), ((0.0, -4.0), (false, false)));
    // 0 is the end of it, and only for the way you were going.
    assert_eq!(finger(None, Some(0.0)).stop, (false, true));
    assert_eq!(finger(Some(0.0), None).stop, (true, false));
    assert_eq!(finger(Some(0.0), Some(0.0)).stop, (true, true));
}

#[test]
fn a_wheel_counts_its_steps_and_never_stops() {
    let wheel =
        |y, steps| scroll(0, AxisSource::Wheel, true, [(Axis::Horizontal, None, None), (Axis::Vertical, y, steps)]);
    let turned = wheel(Some(15.0), Some(120.0));
    assert_eq!((turned.axis, turned.v120, turned.stop), ((0.0, 15.0), Some((0, 120)), (false, false)));
    // In a window on another desktop there are only the steps.
    assert_eq!(wheel(None, Some(-120.0)).axis, (0.0, -15.0));
    assert_eq!(wheel(Some(0.0), Some(0.0)).stop, (false, false));
}

#[test]
fn natural_scrolling_turns_both_ways_around_for_fingers_only() {
    let going = |source, natural| {
        scroll(0, source, natural, [(Axis::Horizontal, Some(3.0), None), (Axis::Vertical, Some(-4.0), None)]).axis
    };
    assert_eq!(going(AxisSource::Finger, true), (-3.0, 4.0));
    assert_eq!(going(AxisSource::Finger, false), (3.0, -4.0));
    assert_eq!(going(AxisSource::Continuous, true), (3.0, -4.0));
    // The end is still the end.
    let end = scroll(0, AxisSource::Finger, true, [(Axis::Horizontal, None, None), (Axis::Vertical, Some(0.0), None)]);
    assert_eq!((end.axis, end.stop), ((0.0, 0.0), (false, true)));
}

#[test]
fn a_click_is_ours_on_what_we_draw_and_with_our_key() {
    const LEFT: u32 = 0x110;
    const RIGHT: u32 = 0x111;
    const MIDDLE: u32 = 0x112;
    let (edge, at) = (Edges { left: true, ..Edges::default() }, (0.0, 0.0));
    let (grab, by_edge) = (Click::Ours(Some(Action::Grab(3, at))), Click::Ours(Some(Action::GrabEdges(3, edge, at))));
    let nearest = Click::Ours(Some(Action::GrabEdgesFrom(3, at)));
    for (over, button, our_key, whose) in [
        (Over::Else, LEFT, false, Click::Theirs),
        (Over::Else, MIDDLE, true, Click::Theirs),
        (Over::Else, LEFT, true, grab),
        (Over::Else, RIGHT, true, nearest),
        (Over::Edge(3, edge), RIGHT, false, by_edge),
        (Over::Edge(3, edge), MIDDLE, false, Click::Ours(None)),
        (Over::Bar(3, None), RIGHT, false, Click::Ours(None)),
    ] {
        assert_eq!(Mouse::new().click(3, over, button, our_key, 0), whose, "{over:?} with {button}");
    }
}

#[test]
fn a_button_on_a_title_bar_does_its_thing_when_you_let_go_on_it() {
    let bar = |button| Over::Bar(3, button);
    for (slides_to, asks) in [(bar(Some(Button::Minimise)), Some(Action::Minimise(3).into())), (bar(None), None)] {
        let mut mouse = Mouse::new();
        assert!(mouse.press(0x110));
        assert_eq!(mouse.click(3, bar(Some(Button::Minimise)), 0x110, false, 0), Click::Ours(None));
        // Another button in between is the same click.
        assert!(!mouse.press(0x111));
        mouse.is_on(slides_to);
        assert_eq!([0x110, 0x111].map(|button| mouse.let_go_of(button)), [None, asks]);
    }
}

#[test]
fn only_what_you_can_use_now_is_lit() {
    let close = Over::Bar(3, Some(Button::Close));
    let mut mouse = Mouse::new();
    mouse.is_on(close);
    assert_eq!(
        [(3, false), (4, false), (3, true)].map(|(id, holding)| mouse.lit(id, holding)),
        [Some((Button::Close, false)), None, None]
    );
    // Something else that you do with a button down, like selecting text, passes over it.
    mouse.is_on(Over::Else);
    mouse.press(0x110);
    assert_eq!(mouse.click(5, Over::Else, 0x110, false, 0), Click::Theirs);
    mouse.is_on(close);
    assert_eq!(mouse.lit(3, false), None);
}
