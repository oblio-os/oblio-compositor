use oblio_world::{Place, World};

/// The screen is 1000 x 600 in these.
fn a_window_on_a_screen() -> (World, u64) {
    let mut world = World::new();
    world.screen = (1000, 600);
    let id = world.open(String::from("files"));
    (world, id)
}

#[test]
fn a_new_window_is_centred_and_the_next_one_is_lower_and_to_the_right() {
    let (mut world, first) = a_window_on_a_screen();
    let second = world.open(String::from("browser"));
    assert_eq!(world.place(first), Some(Place { x: 200, y: 105, width: 600, height: 390 }));
    assert_eq!(world.place(second), Some(Place { x: 230, y: 135, width: 600, height: 390 }));
}

#[test]
fn a_window_cant_be_dragged_out_of_reach() {
    let (mut world, id) = a_window_on_a_screen();
    for (to, shown) in [((-9000, -9000), (-500, 0)), ((9000, 9000), (900, 560))] {
        world.move_window(id, to.0, to.1);
        let place = world.place(id).unwrap();
        assert_eq!((place.x, place.y), shown);
    }
}

#[test]
fn a_smaller_screen_doesnt_lose_a_windows_real_place() {
    let (mut world, id) = a_window_on_a_screen();
    world.move_window(id, 800, 500);
    let before = world.place(id);
    world.screen = (500, 300);
    assert_eq!(world.place(id).map(|place| (place.x, place.y)), Some((400, 260)));
    world.screen = (1000, 600);
    assert_eq!(world.place(id), before);
}
