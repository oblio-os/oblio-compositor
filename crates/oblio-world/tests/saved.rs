// What's written down for after a restart. The compositor that reads it can be another version: you update, or you go back. So
// `saved.json` is what an older one wrote, and it never changes.

mod common;
use common::*;
use oblio_world::{DesktopNumber, Shape, World};
use serde_json::{Value, json};

const FROM_AN_OLDER_ONE: &str = include_str!("saved.json");

#[test]
fn a_file_from_an_older_compositor_brings_everything_back() {
    let mut world: World = serde_json::from_str(FROM_AN_OLDER_ONE).unwrap();
    arrange(&mut world, (1000, 600), &[]);
    let shapes = [Shape::Tiled, Shape::Tiled, Shape::Tiled, Shape::Normal, Shape::Maximised, Shape::Normal];
    assert_eq!((1..=6).map(|id| world.shape(id)).collect::<Vec<_>>(), shapes);
    let desktops = [1, 1, 1, 1, 2, 2].map(|desktop| Some(DesktopNumber(desktop)));
    assert_eq!([1, 2, 3, 4, 5, 6].map(|id| world.desktop_of(id)), desktops);
    assert_eq!((world.place(1), world.place(3)), (place(20, 20, 475, 560), place(505, 305, 475, 275)));
    assert_eq!((world.desktop(), world.awaited()), (DesktopNumber(1), vec![100; 6]));
}

#[test]
fn an_older_compositor_finds_everything_in_ours() {
    let world: World = serde_json::from_str(FROM_AN_OLDER_ONE).unwrap();
    let mut ours = serde_json::to_value(world).unwrap();
    // It doesn't know this one, and skips it.
    assert_eq!(ours.as_object_mut().unwrap().remove("away_together"), Some(json!([])));
    assert_eq!(ours, serde_json::from_str::<Value>(FROM_AN_OLDER_ONE).unwrap());
}

#[test]
fn whatever_is_in_the_file_no_two_windows_belong_to_each_other() {
    let mut file: Value = serde_json::from_str(FROM_AN_OLDER_ONE).unwrap();
    for (window, owner) in [(0, 2), (1, 3), (2, 1), (3, 99), (4, 5)] {
        file["windows"][window]["owner"] = owner.into();
    }
    let mut world: World = serde_json::from_value(file).unwrap();
    world.act(Minimise(1));
    let owners: Vec<Value> = serde_json::to_value(&world).unwrap()["windows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|window| window["owner"].clone())
        .collect();
    // The last one that would close the circle is left out, like one that isn't there.
    assert_eq!(owners, [json!(2), json!(3), json!(null), json!(null), json!(null), json!(null)]);
}
