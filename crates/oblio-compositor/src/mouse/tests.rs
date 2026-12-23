use std::time::Duration;

use xcursor::parser::Image;

use super::{
    Cursors, Mouse,
    cursors::{nearest, turn},
};
use crate::settings::CursorSettings;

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
    let mut mouse = Mouse::new(Cursors::new(CursorSettings::default()));
    assert_eq!([1000, 1200, 1300].map(|time| mouse.is_double_click(time)), [false, true, false]);
    // Too late, and then too far away.
    assert!(!mouse.is_double_click(1800));
    mouse.at.x += 20.0;
    assert!(!mouse.is_double_click(1900));
    assert!(mouse.is_double_click(2000));
}
