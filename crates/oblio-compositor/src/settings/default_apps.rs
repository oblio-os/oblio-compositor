/// What you can choose an app for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DefaultApp {
    Terminal,
    Files,
    Browser,
}

/// The id of the app that you chose for each.
#[derive(Clone, Debug, PartialEq)]
pub struct DefaultApps {
    pub terminal: String,
    pub files: String,
    pub browser: String,
}

impl DefaultApps {
    pub fn id(&self, which: DefaultApp) -> &str {
        match which {
            DefaultApp::Terminal => &self.terminal,
            DefaultApp::Files => &self.files,
            DefaultApp::Browser => &self.browser,
        }
    }
}

impl Default for DefaultApps {
    fn default() -> Self {
        Self { terminal: "org.kde.konsole".into(), files: "org.kde.dolphin".into(), browser: "firefox-esr".into() }
    }
}
