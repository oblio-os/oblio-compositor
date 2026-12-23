mod common;
use common::{draw_in, open};
use oblio_world::{Fit, Frame, Place, Shape, World};

const FRAME: Frame = Frame { shape: Shape::Maximised, border: 2, bar: 32 };

#[test]
fn a_window_around_an_app_leaves_exactly_that_room() {
    let (width, height) = FRAME.around((500, 300));
    let window = Place { x: 40, y: 50, width, height };
    assert_eq!(FRAME.title_bar(window), Some(Place { x: 42, y: 52, width: 500, height: 32 }));
    assert_eq!(FRAME.room(window, (0, 0)), Place { x: 42, y: 84, width: 500, height: 300 });
}

#[test]
fn a_maximised_or_fullscreen_window_fills_its_room_whatever_its_app_drew() {
    let mut world = World::new();
    let id = open(&mut world);
    // A maximised one stays as far from the edge as the tiles do.
    for (change, edge) in
        [(World::maximise as fn(&mut World, u64, bool), world.sizes.outer_gap), (World::fullscreen, 0)]
    {
        change(&mut world, id, true);
        for screen in [(1280, 800), (700, 450), (2560, 1440)] {
            world.arrange(screen, &[]);
            draw_in(&mut world, id, (1276, 764));
            assert_eq!(world.shown(id), Some(world.screen().inside(edge)));
        }
    }
}

#[test]
fn a_late_picture_is_stretched_over_the_whole_room() {
    for (width, height) in [(500, 900), (1999, 301), (1, 1)] {
        let room = Place { x: 2, y: 34, width, height };
        let fit = Fit::new(room, (1276, 764), (1276, 764));
        assert_eq!((fit.corner, fit.start), ((2, 34), (0, 0)));
        assert_eq!((fit.stretch.0 * 1276.0).round() as i32, width);
        assert_eq!((fit.stretch.1 * 764.0).round() as i32, height);
    }
}

#[test]
fn a_picture_in_time_isnt_stretched_and_a_small_one_is_in_the_middle() {
    let room = Place { x: 0, y: 0, width: 1280, height: 800 };
    let fit = Fit::new(room, (1280, 800), (640, 480));
    assert_eq!((fit.start, fit.stretch), ((320, 160), (1.0, 1.0)));
    // One that's too big shows its top left part, where its menus are.
    assert_eq!(Fit::new(room, (1280, 800), (1400, 900)).start, (0, 0));
}

#[test]
fn a_click_lands_on_what_you_see_also_while_stretched() {
    let room = Place { x: 10, y: 20, width: 2000, height: 400 };
    let fit = Fit::new(room, (1000, 800), (800, 800));
    // The picture's corner, and its middle.
    assert_eq!(fit.in_picture((210.0, 20.0)), (0.0, 0.0));
    assert_eq!(fit.in_picture((1010.0, 220.0)), (400.0, 400.0));
}

#[test]
fn a_window_too_small_for_its_title_bar_still_gives_the_app_what_it_needs() {
    for (width, height) in [(100, 34), (100, 1), (1, 1), (3, 600), (0, 0)] {
        let window = Place { x: 0, y: 0, width, height };
        let inside = FRAME.inside(window);
        assert!(inside.width >= 0 && inside.height >= 0, "{inside:?} in {width} x {height}");

        let room = FRAME.room(window, (0, 0));
        assert!(room.width >= 1 && room.height >= 1, "{room:?} in {width} x {height}");
        let room = FRAME.room(window, (200, 80));
        assert!(room.width >= 200 && room.height >= 80, "{room:?} in {width} x {height}");
    }
}

#[test]
fn growing_from_almost_nothing_doesnt_blow_up_the_picture() {
    // The app needs 200 x 80, so that's what it drew in a tiny window.
    let drawn = FRAME.room(Place { x: 0, y: 0, width: 5, height: 5 }, (200, 80));
    let now = FRAME.room(Place { x: 0, y: 0, width: 804, height: 356 }, (200, 80));
    let fit = Fit::new(now, (drawn.width, drawn.height), (200, 80));
    assert_eq!(fit.stretch, (4.0, 4.0));
}
