use crate::table::Tables;

/// What you can choose an app for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DefaultApp {
    Terminal,
    Files,
    Browser,
}

/// [defaults]: the id of the app that you chose for each.
#[derive(Clone, Debug, PartialEq)]
pub struct DefaultApps {
    pub terminal: String,
    pub files: String,
    pub browser: String,
}

impl DefaultApps {
    pub(crate) fn read(file: &Tables, now: Option<&Self>) -> Self {
        let defaults = file.table("defaults", now);
        Self {
            terminal: defaults.text("terminal", |now| &now.terminal),
            files: defaults.text("files", |now| &now.files),
            browser: defaults.text("browser", |now| &now.browser),
        }
    }

    pub fn id(&self, which: DefaultApp) -> &str {
        match which {
            DefaultApp::Terminal => &self.terminal,
            DefaultApp::Files => &self.files,
            DefaultApp::Browser => &self.browser,
        }
    }
}
