use crate::app::Oblio;

/// What you can do with Alt and a key.
#[derive(Clone, Copy)]
pub enum Shortcut {
    OpenApp,
    Previous,
    Close,
    /// For the app you're using, and for all of them.
    TitleBar,
    AllTitleBars,
    GoTo(u64),
}

impl Shortcut {
    pub fn from_key(key: char) -> Option<Self> {
        match key {
            '\r' => Some(Self::OpenApp),
            'p' => Some(Self::Previous),
            'q' => Some(Self::Close),
            't' => Some(Self::TitleBar),
            'T' => Some(Self::AllTitleBars),
            '1'..='9' => key.to_digit(10).map(|desktop| Self::GoTo(desktop.into())),
            _ => None,
        }
    }
}

impl Oblio {
    pub(super) fn shortcut(&mut self, shortcut: Shortcut) {
        match shortcut {
            Shortcut::OpenApp => self.open_app(),
            Shortcut::Previous => self.world.use_previous(),
            Shortcut::TitleBar => self.switch_title_bar(),
            Shortcut::AllTitleBars => self.switch_all_title_bars(),
            Shortcut::GoTo(desktop) => self.world.go_to(desktop),
            Shortcut::Close => {
                // Only a question: the app closes the window itself.
                if let Some(window) = self.front() {
                    window.surface.send_close();
                }
            }
        }
        self.world_changed();
    }
}
