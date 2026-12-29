// Title bars that you switch on or off with a key.

use oblio_settings::{Arrangement, Settings};

use super::desk::{B, Desk, SHIFT, SUPER};

#[test]
fn what_you_choose_is_in_the_settings_file_for_the_next_time() {
    let mut desk = Desk::new();
    let app = desk.app();
    desk.open(app, "one");
    let file = desk.oblio.settings_file.clone();
    let written = || file.read(&Settings::default(), &Arrangement::default()).0.unwrap().1;
    // Every app here has the id "test". For this one app, and then for all.
    desk.keys(&[SUPER, B]);
    assert_eq!(written().title_bars_of_apps.get("test"), Some(&false));
    let all = desk.oblio.world.choices().title_bars.all;
    desk.keys(&[SUPER, SHIFT, B]);
    assert_eq!((written().title_bars, desk.oblio.world.choices().title_bars.all), (!all, !all));
    assert_eq!(written().title_bars_of_apps.get("test"), Some(&false));
}
