use oblio_world::World;

#[test]
fn an_app_with_its_own_choice_ignores_what_you_set_for_all() {
    let mut world = World::new();
    let changed = world.open("terminal".into());
    let follows = world.open("editor".into());
    for id in [changed, follows] {
        world.draws_its_own_bar(id, false);
    }

    // On for one app, then the setting for all goes on and off again.
    world.switch_title_bar(changed);
    assert_eq!((world.has_title_bar(changed), world.has_title_bar(follows)), (true, false));
    world.title_bars.all = true;
    assert_eq!((world.has_title_bar(changed), world.has_title_bar(follows)), (true, true));

    // Off for that app, while it's on for all.
    world.switch_title_bar(changed);
    assert_eq!((world.has_title_bar(changed), world.has_title_bar(follows)), (false, true));

    // Its next window remembers.
    let next = world.open("terminal".into());
    world.draws_its_own_bar(next, false);
    assert!(!world.has_title_bar(next));
}

#[test]
fn no_second_bar_on_an_app_that_draws_its_own_unless_you_ask() {
    let mut world = World::new();
    world.title_bars.all = true;
    let id = world.open("files".into());
    world.draws_its_own_bar(id, true);
    assert!(!world.has_title_bar(id));
    world.switch_title_bar(id);
    assert!(world.has_title_bar(id));
}

#[test]
fn an_app_without_a_name_cannot_have_a_choice() {
    let mut world = World::new();
    let id = world.open(String::new());
    world.switch_title_bar(id);
    assert!(world.title_bars.apps.is_empty());
}
