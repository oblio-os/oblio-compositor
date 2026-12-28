// Whatever a person and the apps do, when it's quiet again everyone knows what's true. That's what this checks, after each of a lot of
// random things: nobody was forgotten.

use std::{thread, time::Duration};

use wayland_protocols::xdg::shell::client::xdg_toplevel::State;

use super::desk::{ARROWS, C, CTRL, D, Desk, F, G, LEFT, ONE, P, RIGHT, SCREEN, SHIFT, SUPER, T, TWO, V, X};
use super::log::happens_again;

/// The same numbers every time, that look random.
struct Random(u64);

impl Random {
    fn below(&mut self, below: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) as usize % below
    }

    fn one_of<T: Copy>(&mut self, all: &[T]) -> T {
        all[self.below(all.len())]
    }
}

/// A window of an app, by its title. An app knows it by its own number.
#[derive(Clone)]
struct Open {
    app: usize,
    window: usize,
    title: String,
}

/// What someone doesn't know, or thinks wrongly.
fn wrong(desk: &mut Desk, shell: usize, open: &[Open], button_is_down: bool) -> Vec<String> {
    let mut wrong = Vec::new();
    let (knows, is) = (desk.of(shell).knows(), super::shell::what_is(desk));
    if knows != is {
        wrong.push(format!("the shell thinks it's {knows:?}, but it's {is:?}"));
    }
    let title = |desk: &Desk, id: u64| desk.oblio.windows.get(id).map(|window| window.title());
    let in_use = desk.oblio.in_use().and_then(|id| title(desk, id));
    let on = desk.oblio.under_mouse(!button_is_down);
    let under = match (on.owner, on.over, on.part) {
        (Some(crate::popup::Owner::Window(id)), crate::mouse::Over::Else, Some(_)) => title(desk, id),
        _ => None,
    };
    for one in open {
        let (keyboard, mouse) = desk.of(one.app).has();
        if (keyboard == Some(one.window)) != (in_use.as_ref() == Some(&one.title)) {
            wrong.push(format!("{} thinks it has the keyboard: {keyboard:?}, but {in_use:?} is in use", one.title));
        }
        // While a button is down the mouse belongs to what you pressed.
        if !button_is_down && (mouse == Some(one.window)) != (under.as_ref() == Some(&one.title)) {
            wrong.push(format!("{} thinks the mouse is on {mouse:?}, but it's on {under:?}", one.title));
        }
        let Some((_, place)) = desk.seen().into_iter().find(|(title, _)| *title == one.title) else { continue };
        let asked = desk.of(one.app).asked(one.window).clone();
        if asked.states.contains(&State::Activated) != (in_use.as_ref() == Some(&one.title)) {
            wrong.push(format!("{} doesn't know whether it's in use", one.title));
        }
        let window = desk.id(&one.title);
        let deal = desk.oblio.world.deal(window).unwrap();
        if asked.size != deal.room && asked.size != (0, 0) {
            wrong.push(format!("{} thinks it's {:?}, but it's {:?}", one.title, asked.size, deal.room));
        }
        if desk.oblio.windows.get(window).unwrap().on_their_way() > 0 {
            wrong.push(format!("we think that {} still has a picture on its way", one.title));
        }
        if place.width <= 0 || place.height <= 0 {
            wrong.push(format!("{} is {place:?}", one.title));
        }
    }
    if !button_is_down && desk.oblio.holds_something() {
        wrong.push("you hold something without a button down".into());
    }
    let last = desk.oblio.world.last_used().and_then(|id| title(desk, id));
    if let Some(last) = last
        && !desk.titles().contains(&last)
    {
        wrong.push(format!("you use {last}, and you can't see it"));
    }
    wrong
}

fn go(mut desk: Desk, seed: u64, steps: usize) {
    let mut random = Random(seed);
    let apps = [desk.app(), desk.app(), desk.app()];
    desk.of(apps[2]).see_through = true;
    let shell = desk.shell();
    // Every desktop had a tile once.
    for number in [TWO, ONE] {
        desk.keys(&[SUPER, number]);
        desk.keys(&[SUPER, T]);
        let window = desk.open(apps[0], "first");
        desk.of(apps[0]).close(window);
        desk.settle();
        desk.keys(&[SUPER, T]);
    }
    let (mut open, mut down, mut titles): (Vec<Open>, Option<u32>, usize) = (Vec::new(), None, 0);
    let mut did = Vec::new();
    for _ in 0..steps {
        let what = random.below(20);
        match what {
            0..=2 if open.len() < 6 => {
                let app = random.one_of(&apps);
                titles += 1;
                let title = format!("window {titles}");
                did.push(format!("open {title}"));
                let window = desk.open(app, &title);
                open.push(Open { app, window, title });
            }
            3 if !open.is_empty() => {
                let one = open.remove(random.below(open.len()));
                did.push(format!("close {}", one.title));
                desk.of(one.app).close(one.window);
                desk.settle();
            }
            4..=9 => {
                let key = random.one_of(&[V, X, G, D, F, C, P, T, ONE, TWO]);
                did.push(format!("Super+{key}"));
                desk.keys(&[SUPER, key]);
            }
            10 | 11 => {
                let keys: &[&[u32]] = &[&[SUPER], &[SUPER, SHIFT], &[SUPER, CTRL, SHIFT]];
                let keys = [random.one_of(keys), &[random.one_of(&ARROWS)]].concat();
                did.push(format!("{keys:?}"));
                desk.keys(&keys);
            }
            12 => {
                did.push("bring back".into());
                desk.keys(&[SUPER, SHIFT, C]);
            }
            13 | 14 => match down.take() {
                Some(button) => {
                    did.push("let go".into());
                    desk.let_go(button);
                }
                None => {
                    let button = random.one_of(&[LEFT, LEFT, RIGHT]);
                    did.push(format!("press {button}"));
                    desk.press(button);
                    down = Some(button);
                }
            },
            // Only a real card can say no to a picture of a pretend one, so with a screen an app is late in another way.
            15 if !open.is_empty() && desk.screen.is_some() => {
                let app = open[random.below(open.len())].app;
                let key = random.one_of(&[V, X, G, F, T, TWO]);
                did.push(format!("app {app} answers late, and Super+{key}"));
                desk.of(app).answers = false;
                desk.keys(&[SUPER, key]);
                // Nobody waits for it longer than this. Then its last picture is stretched, and it can still have something new in it.
                thread::sleep(Duration::from_millis(160));
                desk.settle();
                let its = open.iter().find(|one| one.app == app).unwrap();
                desk.of(app).draw_some(its.window, (5, 5), (20, 20));
                desk.settle();
                desk.of(app).answers = true;
                desk.settle();
            }
            15 if !open.is_empty() => {
                // The graphics card is still busy with its picture while you do something else.
                let one = open[random.below(open.len())].clone();
                let key = random.one_of(&[V, X, G, F, T, TWO]);
                did.push(format!("{} draws slowly, and Super+{key}", one.title));
                let size = desk.of(one.app).asked(one.window).size;
                let size = if size == (0, 0) { (300, 200) } else { size };
                let card = desk.of(one.app).draw_on_card(one.window, size);
                desk.settle();
                desk.keys(&[SUPER, key]);
                rustix::io::write(&card, b"!").unwrap();
                desk.settle();
            }
            16 if !open.is_empty() => {
                let one = &open[random.below(open.len())];
                let (width, height) = desk.of(one.app).drawn(one.window);
                let at = (random.below(width as usize) as i32, random.below(height as usize) as i32);
                let size = (1 + random.below(90) as i32, 1 + random.below(30) as i32);
                let size = (size.0.min(width - at.0), size.1.min(height - at.1));
                did.push(format!("{} draws {size:?} at {at:?}", one.title));
                desk.of(one.app).draw_some(one.window, at, size);
                desk.settle();
            }
            17 => {
                // Another look, also while everything stays in its place.
                let mut settings = desk.oblio.settings.clone();
                let mut choices = desk.oblio.world.choices().clone();
                match random.below(3) {
                    0 => settings.windows.corner_radius = random.one_of(&[0, 10, 24]),
                    1 => std::mem::swap(&mut settings.theme.accent, &mut settings.theme.text),
                    _ => choices.sizes.border = random.one_of(&[0, 2, 5]),
                }
                did.push(format!("corners {}, border {}", settings.windows.corner_radius, choices.sizes.border));
                desk.oblio.use_settings(settings, choices);
                desk.settle();
            }
            _ => {
                let to = (random.below(SCREEN.0 as usize) as i32, random.below(SCREEN.1 as usize) as i32);
                did.push(format!("move to {to:?}"));
                desk.move_to(to.0, to.1);
            }
        }
        let wrong = wrong(&mut desk, shell, &open, down.is_some());
        assert_eq!(wrong, [""; 0], "seed {seed}, after {:#?}", &did[did.len().saturating_sub(12)..]);
    }
    happens_again(&desk);
}

/// Other ones: `SEEDS=100-500 cargo test ...`.
fn seeds(most: u64) -> impl Iterator<Item = u64> {
    std::env::var("SEEDS").map_or(1..=most, |seeds| {
        seeds.split_once('-').map(|(from, to)| from.parse().unwrap()..=to.parse().unwrap()).unwrap()
    })
}

#[test]
fn whatever_happens_everyone_knows_whats_true() {
    seeds(30).for_each(|seed| go(Desk::new(), seed, 150));
}

/// The screen checks every pixel.
#[test]
fn whatever_happens_nothing_old_stays_on_the_screen() {
    // Drawing is slow without a graphics card, so they go at the same time.
    thread::scope(|all| {
        for seed in seeds(4) {
            all.spawn(move || {
                let Some(mut desk) = Desk::with_screen() else { return };
                if seed % 2 == 0 {
                    desk.draws_the_cursor();
                }
                go(desk, seed, 120);
            });
        }
    });
}
