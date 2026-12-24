use std::{fs, path::Path};

/// What each of these folders may know of the others. The world needs no check: it's a crate that depends on nothing.
const MAY_KNOW: [(&str, &[&str]); 5] = [
    ("theme", &[]),
    ("settings", &["theme"]),
    ("title_bar", &["theme", "settings"]),
    ("host", &[]),
    ("screen", &["theme", "settings", "title_bar", "host"]),
];

/// The other folders that this code uses: `crate::theme::Theme`, or a few together in `crate::{...}`.
fn known(code: &str) -> Vec<&str> {
    let uses = code.split("crate::").skip(1).flat_map(|rest| match rest.strip_prefix('{') {
        Some(list) => list.split("};").next().unwrap_or_default().split([' ', '\n', '{']).collect(),
        None => vec![rest],
    });
    uses.filter_map(|path| path.split_once("::")).map(|(folder, _)| folder).collect()
}

#[test]
fn how_things_look_knows_nothing_of_what_happens() {
    let code = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for (folder, may_know) in MAY_KNOW {
        for file in fs::read_dir(code.join(folder)).unwrap() {
            let path = file.unwrap().path();
            for other in known(&fs::read_to_string(&path).unwrap()) {
                let fine = other == folder || may_know.contains(&other);
                // Inside a list there can be paths of the folder itself, like `gles::GlesFrame`.
                assert!(fine || !code.join(other).is_dir(), "{} may not know {other}", path.display());
            }
        }
    }
}

#[test]
fn the_check_sees_every_way_to_use_another_folder() {
    let code = "use crate::app::Oblio;\nuse crate::{\n    mouse::{Held, Over},\n    theme::hex,\n};\nlet x = crate::layer::Layer::new();";
    assert_eq!(known(code), ["app", "mouse", "theme", "layer"]);
}
