use std::collections::BTreeMap;

/// Which apps get a title bar.
#[derive(Clone, Debug, Default, PartialEq)]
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
