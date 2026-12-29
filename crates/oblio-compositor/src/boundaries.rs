use std::{
    fs,
    path::{Path, PathBuf},
};

/// What each part may know of the others: every folder and file next to this one. The world and the settings need no check: they're
/// crates that can't see any of this.
///
/// Only `app` knows all of them, and none of them knows `app`. A new part that isn't here makes the test fail, so this is the place to
/// think about what it needs.
const MAY_KNOW: [(&str, &[&str]); 13] = [
    // Small things that others share.
    ("theme", &[]),
    ("surface", &[]),
    ("request", &[]),
    // How it looks, and on what.
    ("host", &[]),
    ("title_bar", &["theme"]),
    ("screen", &["theme", "title_bar", "host"]),
    // What happens on the desktop.
    ("apps", &[]),
    ("layer", &["surface"]),
    ("shell", &[]),
    ("popup", &["surface", "screen"]),
    ("window", &["surface"]),
    ("mouse", &["title_bar", "screen", "request"]),
    ("input", &["request"]),
];

/// These may know everything: the start, where it all meets, and the tests.
const KNOW_ALL: [&str; 4] = ["main", "app", "tests", "boundaries"];

fn code() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

/// Every file of code in this folder and the ones in it, with its name from there.
fn files(folder: &Path) -> Vec<(String, String)> {
    files_in(folder, &code())
}

fn files_in(folder: &Path, from: &Path) -> Vec<(String, String)> {
    let inside = fs::read_dir(folder).unwrap().map(|file| file.unwrap().path());
    let files = inside.flat_map(|path| match path.is_dir() {
        true => files_in(&path, from),
        false if path.extension().is_some_and(|kind| kind == "rs") => {
            let name = path.strip_prefix(from).unwrap().to_str().unwrap().to_owned();
            vec![(name, fs::read_to_string(&path).unwrap())]
        }
        false => Vec::new(),
    });
    files.collect()
}

/// The part that a file belongs to: the folder that it's in, or the file itself.
fn part(name: &str) -> &str {
    name.split(['/', '.']).next().unwrap()
}

/// The other parts that this code uses: `crate::theme::Theme`, `crate::theme`, or a few together in `crate::{...}`. There can be names
/// in it that aren't parts.
fn known(code: &str) -> Vec<&str> {
    let uses = code.split("crate::").skip(1).flat_map(|rest| match rest.strip_prefix('{') {
        Some(list) => list.split("};").next().unwrap_or_default().split([' ', '\n', '{']).collect(),
        None => vec![rest],
    });
    let is_name = |letter: char| letter.is_ascii_lowercase() || letter == '_';
    let names = uses.map(|path| path.split(|letter| !is_name(letter)).next().unwrap_or_default());
    names.filter(|name| !name.is_empty()).collect()
}

#[test]
fn every_part_only_knows_what_it_may() {
    let files = files(&code());
    let parts: Vec<&str> = files.iter().map(|(name, _)| part(name)).collect();
    for (name, text) in files.iter().filter(|(name, _)| !KNOW_ALL.contains(&part(name))) {
        let Some((_, may_know)) = MAY_KNOW.iter().find(|(of, _)| *of == part(name)) else {
            panic!("{name} is new: say in MAY_KNOW what it may know");
        };
        for other in known(text).into_iter().filter(|other| *other != part(name) && parts.contains(other)) {
            // Inside a list there can be paths of the part itself, like `gles::GlesFrame`. Those aren't parts.
            assert!(may_know.contains(&other), "{name} may not know {other}");
        }
    }
    // What isn't used any more goes away here too.
    for (of, may_know) in MAY_KNOW {
        for other in may_know {
            let uses = files.iter().any(|(name, text)| part(name) == of && known(text).contains(other));
            assert!(uses, "{of} doesn't use {other}, so it needn't be in MAY_KNOW");
        }
    }
}

#[test]
fn nothing_goes_round_in_a_circle() {
    // Take away what knows nothing of what's left, again and again. A circle is what stays.
    let mut left: Vec<_> = MAY_KNOW.iter().filter(|(_, may_know)| !may_know.contains(&"app")).collect();
    while !left.is_empty() {
        let names: Vec<&str> = left.iter().map(|(name, _)| *name).collect();
        let before = left.len();
        left.retain(|(_, may_know)| may_know.iter().any(|other| names.contains(other)));
        assert!(left.len() < before, "these know each other in a circle: {names:?}");
    }
}

#[test]
fn the_check_sees_every_way_to_use_another_part() {
    let code = "use crate::app::Oblio;\nuse crate::{\n    mouse::{Held, Over},\n    settings,\n    theme::hex,\n};\nlet x = crate::layer::Layer::new();";
    assert_eq!(known(code), ["app", "mouse", "settings", "theme", "layer"]);
    assert_eq!(["app/wayland/seat.rs", "request.rs"].map(part), ["app", "request"]);
}

/// What only one place may do, so that nobody else has to remember it.
const ONLY_IN: [(&str, &[&str]); 11] = [
    // What someone asks for. What apps do is something else: that goes to the world as an event.
    (".world.act(", &["app/act.rs"]),
    // Who has the keyboard and the mouse. The second one passes on what Smithay asks during a click.
    ("set_focus(", &["app/tell.rs"]),
    (".motion(", &["app/pointer.rs", "app/wayland/our_click.rs"]),
    (".gesture_", &["app/touchpad.rs", "app/wayland/our_click.rs"]),
    ("tell_pointer()", &["app/tell.rs", "app/pointer.rs"]),
    ("tell_apps_their_state()", &["app/tell.rs"]),
    ("shells.tell(", &["app/tell.rs"]),
    // Your settings file. No test may ever touch it, and the other parts get the values that they need.
    ("SettingsFile::yours", &["app/run.rs"]),
    ("settings_file.read(", &["app/app.rs"]),
    ("settings_file.save_", &["app/title_bars.rs"]),
    // Whether there's something new to see.
    ("new_pixels", &["app/app.rs", "app/tell.rs", "app/wake.rs"]),
];

/// Everywhere that an app's name is used, here and in the world, and what for.
const KNOW_THE_NAME_OF_AN_APP: [(&str, &str); 11] = [
    ("oblio-compositor/src/window/app_window.rs", "it's read here"),
    ("oblio-compositor/src/app/wayland/windows.rs", "the app says it"),
    ("oblio-compositor/src/app/windows.rs", "the world hears it"),
    ("oblio-compositor/src/app/title_bars.rs", "you switch the title bar of that app, and that's kept"),
    ("oblio-world/src/world.rs", "it hears it"),
    ("oblio-world/src/opening.rs", "it's written down"),
    ("oblio-world/src/windows.rs", "where it's kept"),
    ("oblio-world/src/title_bars.rs", "you chose a title bar for that app, or none"),
    ("oblio-world/src/returning.rs", "a window that comes back gets its new name"),
    ("oblio-world/src/saved.rs", "it's still there after a restart"),
    ("oblio-world/src/event.rs", "the log says something else instead"),
];

/// No app gets anything special from us, whoever made it. They all speak Wayland, and an app that doesn't exist yet has to work as well as
/// one that we know. When one goes wrong here, either we do something that Wayland doesn't say, or something's missing for all of them.
/// Only you can treat an app differently, in your settings.
#[test]
fn no_app_is_special() {
    let crates = code().join("../..").canonicalize().unwrap();
    let mut know = Vec::new();
    for name in ["oblio-compositor", "oblio-world"] {
        let src = crates.join(name).join("src");
        know.extend(files_in(&src, &src).into_iter().map(|(file, text)| (format!("{name}/src/{file}"), text)));
    }
    know.retain(|(file, text)| {
        let ours =
            ["tests/", "boundaries.rs"].iter().any(|part| file.starts_with(&format!("oblio-compositor/src/{part}")));
        !ours
            && [".app_id", "app_id_", ".app()", "::app)", "window.app", "set_app(", "pub app:"]
                .iter()
                .any(|use_| text.contains(use_))
    });
    let mut know: Vec<&str> = know.iter().map(|(file, _)| &**file).collect();
    let mut may: Vec<&str> = KNOW_THE_NAME_OF_AN_APP.iter().map(|(file, _)| *file).collect();
    know.sort_unstable();
    may.sort_unstable();
    assert_eq!(know, may, "what does it need the name of an app for?");
}

#[test]
fn everyone_gets_told_from_one_place() {
    for (name, text) in files(&code()).iter().filter(|(name, _)| part(name) != "boundaries") {
        for (what, places) in ONLY_IN.iter().filter(|(what, _)| text.contains(what)) {
            assert!(places.contains(&name.as_str()), "{name} may not use {what}: that's for {places:?}");
        }
    }
}
