use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::state::State;

/// Which apps get a title bar.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TitleBars {
    /// For every app without a choice of its own.
    pub all: bool,
    /// Apps with their own choice, by name. What you set for all never changes these.
    pub apps: BTreeMap<String, bool>,
}

impl TitleBars {
    /// An app that draws a bar itself doesn't get a second one, unless you choose that for this app.
    pub fn shown(&self, app: &str, draws_its_own: bool) -> bool {
        self.apps.get(app).copied().unwrap_or(self.all && !draws_its_own)
    }
}

impl State {
    pub fn has_title_bar(&self, id: u64) -> bool {
        self.window(id).is_some_and(|window| self.choices.title_bars.shown(&window.app, window.draws_its_own_bar))
    }

    /// Title bar on or off for all windows of this one's app, now and later. An app without a name can't be remembered.
    pub(crate) fn switch_title_bar(&mut self, id: u64) {
        let shown = !self.has_title_bar(id);
        if let Some(app) = self.window(id).map(|window| window.app.clone()).filter(|app| !app.is_empty()) {
            self.choices.title_bars.apps.insert(app, shown);
        }
    }

    /// Title bars on or off for every app without a choice of its own.
    pub(crate) fn switch_all_title_bars(&mut self) {
        self.choices.title_bars.all = !self.choices.title_bars.all;
    }
}
