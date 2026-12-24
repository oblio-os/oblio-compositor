use oblio_world::{DesktopNumber, Side};
use smithay::input::keyboard::Keysym;

use crate::{app::Oblio, settings::DefaultApp};

/// What you can do with our key and another one.
#[derive(Clone, Copy, Debug, PartialEq)]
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
    /// Use the window on that side.
    Use(Side),
    /// Move this tile to that side.
    Move(Side),
    /// Tiled or floating, for new windows on this desktop.
    Mode,
    /// For the app you're using, and for all of them.
    TitleBar,
    AllTitleBars,
    GoTo(DesktopNumber),
}

impl Shortcut {
    pub fn from_key(key: Keysym, shift: bool) -> Option<Self> {
        let side = match key {
            Keysym::Left => Some(Side::Left),
            Keysym::Right => Some(Side::Right),
            Keysym::Up => Some(Side::Top),
            Keysym::Down => Some(Side::Bottom),
            _ => None,
        };
        if let Some(side) = side {
            return Some(if shift { Self::Move(side) } else { Self::Use(side) });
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
            ('1'..='9', _) => key.to_digit(10).map(|desktop| Self::GoTo(DesktopNumber(desktop.into()))),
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
            (Shortcut::Use(side), _) => self.world.use_neighbour(side),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shift_makes_it_another_shortcut_or_changes_nothing() {
        let both = |key| [false, true].map(|shift| Shortcut::from_key(key, shift));
        assert_eq!(both(Keysym::Left), [Some(Shortcut::Use(Side::Left)), Some(Shortcut::Move(Side::Left))]);
        assert_eq!(both(Keysym::c), [Some(Shortcut::Minimise), Some(Shortcut::BringBackLast)]);
        assert_eq!(both(Keysym::b), [Some(Shortcut::TitleBar), Some(Shortcut::AllTitleBars)]);
        assert_eq!(both(Keysym::_9), [Some(Shortcut::GoTo(DesktopNumber(9))); 2]);
        assert_eq!(both(Keysym::Return), [Some(Shortcut::Open(DefaultApp::Terminal)); 2]);
    }

    #[test]
    fn other_keys_are_for_the_app() {
        for key in [Keysym::_0, Keysym::z, Keysym::F4, Keysym::Tab, Keysym::Shift_L] {
            assert_eq!(Shortcut::from_key(key, false), None, "{key:?}");
        }
    }
}
