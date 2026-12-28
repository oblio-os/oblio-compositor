use std::{ops::Deref, rc::Rc};

use serde::{Deserialize, Serialize};

use crate::{Action, Choices, Deal, Drawn, Event, Place, saved::Saved, state::State};

/// Everything the desktop is made of. You ask it something, or tell it what happened.
///
/// There's one door, `happens`: every change goes through it as an `Event`, someone hears of it first, and the rules run after it. So
/// nothing has to remember any of that, and nobody else can change anything.
///
/// It can be written down and read again, for after a restart.
#[derive(Clone, Serialize, Deserialize)]
#[serde(from = "Saved", into = "Saved")]
pub struct World {
    state: State,
    listener: Option<Listener>,
}

/// Hears what's going to happen, and how everything is until then.
pub type Listener = Rc<dyn Fn(&Event, &State)>;

/// Looking is free: every question is one to the state.
impl Deref for World {
    type Target = State;

    fn deref(&self) -> &State {
        &self.state
    }
}

impl World {
    pub fn new() -> Self {
        Self::of(State::new())
    }

    /// This is how to go on from a state that was written down.
    pub fn of(mut state: State) -> Self {
        state.settle();
        Self { state, listener: None }
    }

    pub(crate) fn into_state(self) -> State {
        self.state
    }

    /// It hears everything from now on. Before it happens: if that's what ends us, it's still the last thing you heard.
    pub fn listen(&mut self, listener: Listener) {
        self.listener = Some(listener);
    }

    pub fn happens(&mut self, event: Event) {
        if let Some(listener) = &self.listener {
            listener(&event, &self.state);
        }
        self.state.hear(event);
        self.state.settle();
    }

    /// Someone wants this.
    pub fn act(&mut self, action: Action) {
        if !self.is_done_already(&action) {
            self.happens(Event::Wanted(action));
        }
    }
}

// The events that go with a question, or that come again and again without anything new in them. Those don't have to happen: apps draw 60
// times a second, and mostly in the same size.
impl World {
    /// An app is making a window. You get its number, but it isn't anywhere yet: first the app says what kind of window it is.
    pub fn create(&mut self, process: i32) -> u64 {
        let id = self.windows.next_id();
        self.happens(Event::Created { process });
        id
    }

    /// Now the window opens, where the mouse is. Returns its number from now on. After a restart, a window that was there before gets
    /// its old number back, and its place.
    pub fn open(&mut self, window: u64, mouse: (f64, f64), fixed_size: bool) -> u64 {
        let number = self.was_here_as(window).unwrap_or(window);
        self.happens(Event::Opened { window, mouse, fixed_size });
        number
    }

    pub fn set_app(&mut self, id: u64, app: String) {
        if self.window(id).is_some_and(|window| window.app != app) {
            self.happens(Event::HasApp(id, app));
        }
    }

    pub fn set_title(&mut self, id: u64, title: String) {
        if self.window(id).is_some_and(|window| window.title != title) {
            self.happens(Event::HasTitle(id, title));
        }
    }

    pub fn draws_its_own_bar(&mut self, id: u64, its_own: bool) {
        if self.window(id).is_some_and(|window| window.draws_its_own_bar != its_own) {
            self.happens(Event::DrawsItsOwnBar(id, its_own));
        }
    }

    /// What an app said with its last picture: the smallest size it can still use, and what you see now, if it drew anything.
    /// Returns whether that's news.
    pub fn learn(&mut self, id: u64, needs: (i32, i32), drawn: Option<Drawn>) -> bool {
        let news = self.window(id).is_some_and(|window| (window.needs, window.drawn) != (needs, drawn));
        if news {
            self.happens(Event::Drew(id, needs, drawn));
        }
        news
    }

    /// An app has a picture for this deal. Returns whether it has to wait for others before you may see it.
    pub fn has_ready(&mut self, id: u64, deal: Deal) -> bool {
        let waits = self.has_to_wait(id, deal);
        if self.window(id).is_some_and(|window| window.late || window.ready != Some(deal)) {
            self.happens(Event::IsReady(id, deal));
        }
        waits
    }

    /// Should the tiles be something else than what you see? Then a change starts, unless one is still going on.
    pub fn start_change(&mut self) -> bool {
        let starts = self.wants_change();
        if starts {
            self.happens(Event::ChangeStarts);
        }
        starts
    }

    /// From now on you see the new tiles, also when some app isn't ready. Returns the windows that changed.
    pub fn show_change(&mut self) -> Vec<u64> {
        let changing = self.changing();
        if self.change.is_some() {
            self.happens(Event::ChangeShows);
        }
        changing
    }

    /// The screen has this size, and this part of it is for windows.
    pub fn resize_screen(&mut self, size: (i32, i32), space: Place) {
        if (self.screen, self.window_space) != (size, space) {
            self.happens(Event::Screen { size, space });
        }
    }

    pub fn choose(&mut self, choices: Choices) {
        if self.choices != choices {
            self.happens(Event::Chose(choices));
        }
    }
}
