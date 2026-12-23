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
    /// The window you're using: tiled or floating.
    Tiled,
    /// The same for new windows on this desktop.
    Mode,
    /// For the app you're using, and for all of them.
    TitleBar,
    AllTitleBars,
    GoTo(u64),
}

impl Shortcut {
    pub fn from_key(key: char, shift: bool) -> Option<Self> {
        match (key, shift) {
            ('\r', _) => Some(Self::OpenApp),
            ('p', _) => Some(Self::Previous),
            ('q', _) => Some(Self::Close),
            ('c', false) => Some(Self::Minimise),
            ('c', true) => Some(Self::BringBackLast),
            ('d', _) => Some(Self::Maximise),
            ('f', _) => Some(Self::Fullscreen),
            ('v', _) => Some(Self::Tiled),
            ('t', _) => Some(Self::Mode),
            ('b', false) => Some(Self::TitleBar),
            ('b', true) => Some(Self::AllTitleBars),
            ('1'..='9', _) => key.to_digit(10).map(|desktop| Self::GoTo(desktop.into())),
            _ => None,
        }
    }
}

impl Oblio {
    pub(super) fn shortcut(&mut self, shortcut: Shortcut) {
        let window = self.in_use();
        match (shortcut, window) {
            (Shortcut::OpenApp, _) => self.open_app(),
            (Shortcut::Previous, _) => self.world.use_previous(),
            (Shortcut::BringBackLast, _) => self.world.bring_back_last(),
            (Shortcut::Mode, _) => self.world.switch_mode(),
            (Shortcut::AllTitleBars, _) => self.switch_all_title_bars(),
            (Shortcut::GoTo(desktop), _) => self.world.go_to(desktop),
            (Shortcut::TitleBar, _) => self.switch_title_bar(),
            (Shortcut::Close, Some(id)) => self.ask_to_close(id),
            (Shortcut::Minimise, Some(id)) => self.world.minimise(id),
            (Shortcut::Maximise, Some(id)) => self.world.switch_maximised(id),
            (Shortcut::Fullscreen, Some(id)) => self.world.switch_fullscreen(id),
            (Shortcut::Tiled, Some(id)) => self.world.switch_tiled(id),
            // These are about the window in use, and there is none.
            (
                Shortcut::Close | Shortcut::Minimise | Shortcut::Maximise | Shortcut::Fullscreen | Shortcut::Tiled,
                None,
            ) => {}
        }
        self.leave_layers();
        self.world_changed();
    }
}
