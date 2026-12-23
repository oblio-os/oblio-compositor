use crate::app::Oblio;

/// What you can do with Alt and a key.
#[derive(Clone, Copy)]
pub enum Shortcut {
    OpenApp,
    Previous,
    Close,
    Minimise,
    BringBackLast,
    Maximise,
    Fullscreen,
    /// This desktop: tiled or floating.
    Tiled,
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
            'c' => Some(Self::Minimise),
            'C' => Some(Self::BringBackLast),
            'd' => Some(Self::Maximise),
            'f' => Some(Self::Fullscreen),
            't' => Some(Self::Tiled),
            'b' => Some(Self::TitleBar),
            'B' => Some(Self::AllTitleBars),
            '1'..='9' => key.to_digit(10).map(|desktop| Self::GoTo(desktop.into())),
            _ => None,
        }
    }
}

impl Oblio {
    pub(super) fn shortcut(&mut self, shortcut: Shortcut) {
        let in_use = self.in_use();
        match shortcut {
            Shortcut::OpenApp => self.open_app(),
            Shortcut::Previous => self.world.use_previous(),
            Shortcut::Minimise => in_use.into_iter().for_each(|id| self.minimise(id)),
            Shortcut::Maximise => in_use.into_iter().for_each(|id| self.switch_maximised(id)),
            Shortcut::Fullscreen => in_use.into_iter().for_each(|id| self.switch_fullscreen(id)),
            Shortcut::Tiled => self.switch_tiled(),
            Shortcut::BringBackLast => self.world.bring_back_last(),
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
        self.leave_layers();
        self.world_changed();
    }
}
