use serde::{Deserialize, Serialize};

use crate::{Action, Choices, Deal, Drawn, Place, state::State};

/// Everything that can happen to the world. There is no other way to change it.
///
/// It's a plain value, so it can be written down, and happen again later: from the same start, the same events always end the same.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Event {
    /// Someone wants something.
    Wanted(Action),

    // What apps do. The first number is their window.
    /// It gets the next number.
    Created {
        process: i32,
    },
    Opened {
        window: u64,
        mouse: (f64, f64),
        fixed_size: bool,
    },
    Closed(u64),
    HasOwner(u64, Option<u64>),
    HasApp(u64, String),
    HasTitle(u64, String),
    DrawsItsOwnBar(u64, bool),
    /// Its smallest size, and what you see now.
    Drew(u64, (i32, i32), Option<Drawn>),
    /// It has a picture for this.
    IsReady(u64, Deal),
    /// This app won't bring back the rest of its windows.
    StaysAway {
        process: i32,
    },

    // The tiles start to change into something else, and you see the new ones.
    ChangeStarts,
    ChangeShows,

    /// The size of the screen, and what panels leave for windows.
    Screen {
        size: (i32, i32),
        space: Place,
    },
    /// What the settings say.
    Chose(Choices),
}

impl State {
    pub(crate) fn hear(&mut self, event: Event) {
        match event {
            Event::Wanted(action) => self.act(action),
            Event::Created { process } => self.create(process),
            Event::Opened { window, mouse, fixed_size } => self.open(window, mouse, fixed_size),
            Event::Closed(id) => self.close(id),
            Event::HasOwner(id, owner) => self.set_owner(id, owner),
            Event::HasApp(id, app) => self.set_app(id, app),
            Event::HasTitle(id, title) => self.set_title(id, title),
            Event::DrawsItsOwnBar(id, its_own) => self.draws_its_own_bar(id, its_own),
            Event::Drew(id, needs, drawn) => self.learn(id, needs, drawn),
            Event::IsReady(id, deal) => self.is_ready(id, deal),
            Event::StaysAway { process } => self.stop_waiting_for(process),
            Event::ChangeStarts => self.start_change(),
            Event::ChangeShows => self.show_change(),
            Event::Screen { size, space } => (self.screen, self.window_space) = (size, space),
            Event::Chose(choices) => self.choices = choices,
        }
    }
}

// For writing it down: the names of apps and windows are yours, and nobody else's business. Something else can stand for them. When the
// same name always gets the same one, everything still happens in the same way.

impl Event {
    pub fn with_names(self, other: &dyn Fn(&str) -> String) -> Self {
        match self {
            Self::HasApp(id, app) => Self::HasApp(id, other(&app)),
            Self::HasTitle(id, title) => Self::HasTitle(id, other(&title)),
            Self::Chose(choices) => Self::Chose(choices.with_names(other)),
            // Written out, so that a new one with a name in it can't slip through.
            Self::Wanted(_)
            | Self::Created { .. }
            | Self::Opened { .. }
            | Self::Closed(_)
            | Self::HasOwner(..)
            | Self::DrawsItsOwnBar(..)
            | Self::Drew(..)
            | Self::IsReady(..)
            | Self::StaysAway { .. }
            | Self::ChangeStarts
            | Self::ChangeShows
            | Self::Screen { .. } => self,
        }
    }
}

impl State {
    pub fn with_names(mut self, other: &dyn Fn(&str) -> String) -> Self {
        for window in self.windows.iter_mut() {
            (window.app, window.title) = (other(&window.app), other(&window.title));
        }
        self.choices = self.choices.with_names(other);
        self
    }
}

impl Choices {
    fn with_names(mut self, other: &dyn Fn(&str) -> String) -> Self {
        self.title_bars.apps = self.title_bars.apps.into_iter().map(|(app, shown)| (other(&app), shown)).collect();
        self
    }
}
