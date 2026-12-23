use oblio_world::Side;
use smithay::input::keyboard::Keysym;

use crate::{app::Oblio, settings::DefaultApp};

/// What you can do with Alt and a key.
#[derive(Clone, Copy)]
pub enum Shortcut {
    Open(DefaultApp),
    Previous,
    Close,
    Minimise,
    BringBackLast,
    Maximise,
    Fullscreen,
    /// The window you're using: tiled or floating.
    Tiled,
    /// Turn the split between this tile and the one next to it.
    TurnSplit,
    /// Move this tile to that side.
    Move(Side),
    /// Tiled or floating, for new windows on this desktop.
    Mode,
    /// For the app you're using, and for all of them.
    TitleBar,
    AllTitleBars,
    GoTo(u64),
}

impl Shortcut {
    pub fn from_key(key: Keysym, shift: bool) -> Option<Self> {
        match key {
            Keysym::Left if shift => return Some(Self::Move(Side::Left)),
            Keysym::Right if shift => return Some(Self::Move(Side::Right)),
            Keysym::Up if shift => return Some(Self::Move(Side::Top)),
            Keysym::Down if shift => return Some(Self::Move(Side::Bottom)),
            _ => {}
        }
        let key = key.key_char()?;
        match (key, shift) {
            ('\r', _) => Some(Self::Open(DefaultApp::Terminal)),
            ('e', _) => Some(Self::Open(DefaultApp::Files)),
            ('w', _) => Some(Self::Open(DefaultApp::Browser)),
            ('p', _) => Some(Self::Previous),
            ('q', _) => Some(Self::Close),
            ('c', false) => Some(Self::Minimise),
            ('c', true) => Some(Self::BringBackLast),
            ('d', _) => Some(Self::Maximise),
            ('f', _) => Some(Self::Fullscreen),
            ('v', _) => Some(Self::Tiled),
            ('x', _) => Some(Self::TurnSplit),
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
            (Shortcut::Open(which), _) => self.open_default(which),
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
            (Shortcut::TurnSplit, Some(id)) => self.world.turn_split(id),
            (Shortcut::Move(side), Some(id)) => self.world.move_tile(id, side),
            // These are about the window in use, and there is none.
            (
                Shortcut::Close
                | Shortcut::Minimise
                | Shortcut::Maximise
                | Shortcut::Fullscreen
                | Shortcut::Tiled
                | Shortcut::TurnSplit
                | Shortcut::Move(_),
                None,
            ) => {}
        }
        self.leave_layers();
        self.world_changed();
    }
}
