// Title bars that you switch on or off with a key.

use oblio_world::Choices;

use super::desk::{B, Desk, SHIFT, SUPER};
use crate::settings::{self, Settings};

/// A test has a settings file of its own, and only this one uses it.
#[test]
fn what_you_choose_is_in_the_settings_file_for_the_next_time() {
    let mut desk = Desk::new();
    let app = desk.app();
    desk.open(app, "one");
    let written = || settings::read(&Settings::default(), &Choices::default()).0.unwrap().1.title_bars;
    // Every app here has the id "test". For this one app, and then for all.
    desk.keys(&[SUPER, B]);
    assert_eq!(written().apps.get("test"), Some(&false));
    let all = desk.oblio.world.choices().title_bars.all;
    desk.keys(&[SUPER, SHIFT, B]);
    assert_eq!((written().all, desk.oblio.world.choices().title_bars.all), (!all, !all));
    assert_eq!(written().apps.get("test"), Some(&false));
}
