// What the shell hears about the desktop, and what it can ask.

use oblio_settings::{DefaultApps, Mistake, Settings};
use oblio_world::{Choices, DesktopNumber};

use super::{
    app::{Knows, oblio_shell_v1::Kind},
    desk::{Desk, ONE, SUPER, T, TWO, V},
};

/// How it really is.
pub fn what_is(desk: &Desk) -> Knows {
    let (world, desktop) = (&desk.oblio.world, desk.oblio.world.desktop());
    Knows {
        desktops: Some(world.choices().desktops as u32),
        on_screen: Some(desktop.0 as u32),
        tiles_new_windows: Some(world.tiles_new_windows(desktop)),
    }
}

fn desktops(desk: &mut Desk, shell: usize) -> (Option<u32>, Option<u32>) {
    let knows = desk.of(shell).knows();
    (knows.desktops, knows.on_screen)
}

/// So many desktops, like from the settings file.
fn choose(desk: &mut Desk, desktops: i32) {
    let choices = Choices { desktops, ..desk.oblio.world.choices().clone() };
    desk.oblio.use_settings(desk.oblio.settings.clone(), choices);
    desk.settle();
}

fn ask_for(desk: &mut Desk, shell: usize, desktop: u32) {
    desk.of(shell).line().unwrap().go_to(desktop);
    desk.settle();
}

#[test]
fn it_hears_everything_at_first_and_then_only_whats_different() {
    let mut desk = Desk::new();
    let shell = desk.shell();
    assert_eq!(desk.of(shell).news(), ["desktops 5", "on_screen 1", "mistakes ", "tiles_new_windows 0", "done"]);
    desk.keys(&[SUPER, TWO]);
    assert_eq!(desk.of(shell).news(), ["on_screen 2", "done"]);
    // You're there already, and a window is none of this.
    desk.keys(&[SUPER, TWO]);
    let app = desk.app();
    desk.open(app, "window");
    desk.move_to(300, 300);
    assert_eq!(desk.of(shell).news(), [""; 0]);
    choose(&mut desk, 7);
    assert_eq!(desk.of(shell).news(), ["desktops 7", "done"]);
}

#[test]
fn what_belongs_together_comes_together() {
    let mut desk = Desk::new();
    let shell = desk.shell();
    ask_for(&mut desk, shell, 5);
    desk.of(shell).news();
    // You're on a desktop that goes away.
    choose(&mut desk, 3);
    assert_eq!(desk.of(shell).news(), ["desktops 3", "on_screen 3", "done"]);
}

#[test]
fn it_hears_whats_wrong_in_the_settings_until_thats_right() {
    let mut desk = Desk::new();
    let shell = desk.shell();
    desk.of(shell).news();
    let mistake = Mistake { line: Some(3), what: "no".into() };
    desk.oblio.mistakes.are(vec![mistake]);
    desk.settle();
    assert_eq!(desk.of(shell).news(), ["mistakes line 3: no", "done"]);
    desk.oblio.mistakes.are(Vec::new());
    desk.settle();
    assert_eq!(desk.of(shell).news(), ["mistakes ", "done"]);
}

#[test]
fn it_hears_the_mode_of_the_desktop_that_you_see() {
    let mut desk = Desk::new();
    let shell = desk.shell();
    desk.of(shell).news();
    desk.keys(&[SUPER, T]);
    assert_eq!(desk.of(shell).news(), ["tiles_new_windows 1", "done"]);
    // The next one has its own, and that comes together with where you are.
    desk.keys(&[SUPER, TWO]);
    assert_eq!(desk.of(shell).news(), ["on_screen 2", "tiles_new_windows 0", "done"]);
    desk.keys(&[SUPER, T]);
    assert_eq!(desk.of(shell).news(), ["tiles_new_windows 1", "done"]);
    desk.keys(&[SUPER, ONE]);
    assert_eq!(desk.of(shell).news(), ["on_screen 1", "done"]);
    // One window that floats or not is something else.
    let app = desk.app();
    desk.open(app, "window");
    desk.keys(&[SUPER, V]);
    assert_eq!(desk.of(shell).news(), [""; 0]);
}

#[test]
fn it_can_ask_for_a_desktop_and_nonsense_does_nothing() {
    let mut desk = Desk::new();
    let shell = desk.shell();
    ask_for(&mut desk, shell, 4);
    assert_eq!((desk.oblio.world.desktop(), desktops(&mut desk, shell)), (DesktopNumber(4), (Some(5), Some(4))));
    desk.of(shell).news();
    for nonsense in [0, 6, u32::MAX] {
        ask_for(&mut desk, shell, nonsense);
    }
    assert_eq!((desk.oblio.world.desktop(), desk.of(shell).news()), (DesktopNumber(4), Vec::new()));
}

/// The apps that it opens in this test don't exist, so nothing really starts.
#[test]
fn it_can_ask_for_an_app_and_we_open_the_one_that_you_chose() {
    let mut desk = Desk::new();
    let shell = desk.shell();
    let [terminal, files, browser] = ["terminal", "files", "browser"].map(|which| format!("no-such-{which}"));
    let default_apps = DefaultApps { terminal, files, browser };
    desk.oblio.use_settings(Settings { default_apps, ..Settings::default() }, desk.oblio.world.choices().clone());
    for (kind, folder) in [(Kind::Terminal, "/tmp/secret"), (Kind::Files, ""), (Kind::Browser, "no path")] {
        desk.of(shell).line().unwrap().open_default(kind, folder.into());
        desk.settle();
    }
    let log = std::fs::read_to_string(desk.log()).unwrap();
    let opened: Vec<&str> = log.lines().filter(|line| line.contains("Open(")).collect();
    assert_eq!(opened, ["# Open(Terminal, in a folder)", "# Open(Files, at home)", "# Open(Browser, at home)"]);
    assert!(!log.contains("secret"));
    // It didn't work, and everything goes on.
    ask_for(&mut desk, shell, 2);
    assert_eq!(desktops(&mut desk, shell), (Some(5), Some(2)));
}

#[test]
fn an_app_doesnt_even_see_the_line() {
    let mut desk = Desk::new();
    let (app, shell) = (desk.app(), desk.shell());
    assert!(desk.of(app).line().is_none() && desk.of(shell).line().is_some());
}

#[test]
fn a_new_shell_knows_everything_and_the_old_one_isnt_missed() {
    let mut desk = Desk::new();
    let shell = desk.shell();
    desk.keys(&[SUPER, TWO]);
    // The new one can be there before the old one is gone.
    let new = desk.shell();
    assert_eq!(desktops(&mut desk, new), (Some(5), Some(2)));
    desk.crash(shell);
    desk.keys(&[SUPER, ONE]);
    assert_eq!((desktops(&mut desk, new - 1), desk.oblio.shells.count()), ((Some(5), Some(1)), 1));
}
