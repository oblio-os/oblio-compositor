mod common;
use common::open_undrawn;
use oblio_world::World;

fn open(world: &mut World, app: &str, draws_its_own_bar: bool) -> u64 {
    let id = open_undrawn(world, (0.0, 0.0));
    world.set_app(id, app.into());
    world.draws_its_own_bar(id, draws_its_own_bar);
    id
}

#[test]
fn an_app_with_its_own_choice_ignores_what_you_set_for_all() {
    let mut world = World::new();
    let (changed, follows) = (open(&mut world, "terminal", false), open(&mut world, "editor", false));

    // On for one app, and then for all.
    assert_eq!(world.switch_title_bar(changed), Some(("terminal".into(), true)));
    assert_eq!((world.has_title_bar(changed), world.has_title_bar(follows)), (true, false));
    assert!(world.switch_all_title_bars());
    assert_eq!((world.has_title_bar(changed), world.has_title_bar(follows)), (true, true));

    // Off for that app, while it's on for all.
    assert_eq!(world.switch_title_bar(changed), Some(("terminal".into(), false)));
    assert_eq!((world.has_title_bar(changed), world.has_title_bar(follows)), (false, true));

    // Its next window remembers.
    let next = open(&mut world, "terminal", false);
    assert!(!world.has_title_bar(next));
}

#[test]
fn no_second_bar_on_an_app_that_draws_its_own_unless_you_ask() {
    let mut world = World::new();
    world.title_bars.all = true;
    let id = open(&mut world, "files", true);
    assert!(!world.has_title_bar(id));
    world.switch_title_bar(id);
    assert!(world.has_title_bar(id));
}

#[test]
fn an_app_without_a_name_cannot_have_a_choice() {
    let mut world = World::new();
    let id = open(&mut world, "", false);
    assert_eq!(world.switch_title_bar(id), None);
    assert!(world.title_bars.apps.is_empty());
}
