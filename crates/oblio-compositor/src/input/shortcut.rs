use oblio_world::{Action, DesktopNumber, Side};

use crate::{
    request::{Folder, Request},
    settings::DefaultApp,
};

/// What you can do with a few keys, or with three fingers on the touchpad. Which keys, `Shortcuts` knows.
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
    /// The tiles grow into everything that's empty.
    FillUp,
    /// Use the window on that side.
    Use(Side),
    /// Move this tile to that side.
    Move(Side),
    /// Move an edge of this window to that side. You can hold the key for that.
    Resize {
        side: Side,
        held: bool,
    },
    /// Tiled or floating, for new windows on this desktop.
    Mode,
    /// For the app you're using, and for all of them.
    TitleBar,
    AllTitleBars,
    GoTo(DesktopNumber),
    NextDesktop,
    PreviousDesktop,
    /// The first one without windows.
    EmptyDesktop,
    /// Put everything away to see the desktop, or bring it back.
    ShowDesktop,
    /// The window you're using goes to that desktop.
    SendTo(DesktopNumber),
    /// One of the computer's text terminals.
    Terminal(i32),
}

impl Shortcut {
    /// What it does again and again while you hold the key, if it does.
    pub fn while_held(self) -> Option<Self> {
        if let Self::Resize { side, .. } = self { Some(Self::Resize { side, held: true }) } else { None }
    }

    /// What you ask for with it, when this is the window in use. Nothing if it's about that one, and there is none.
    pub fn asks_for(self, window: Option<u64>) -> Option<Request> {
        let action = match self {
            Self::Open(which) => return Some(Request::Open(which, Folder::default())),
            Self::Terminal(number) => return Some(Request::GoToTerminal(number)),
            Self::Close => return Some(Request::AskToClose(window?)),
            Self::Previous => Action::UsePrevious,
            Self::Use(side) => Action::UseNeighbour(side),
            Self::BringBackLast => Action::BringBackLast,
            Self::FillUp => Action::FillUp,
            Self::Mode => Action::SwitchMode,
            Self::AllTitleBars => Action::SwitchAllTitleBars,
            Self::GoTo(desktop) => Action::GoTo(desktop),
            Self::NextDesktop => Action::GoToNext,
            Self::PreviousDesktop => Action::GoToPrevious,
            Self::EmptyDesktop => Action::GoToEmpty,
            Self::ShowDesktop => Action::ShowDesktop,
            Self::TitleBar => Action::SwitchTitleBar(window?),
            Self::Minimise => Action::Minimise(window?),
            Self::Maximise => Action::SwitchMaximised(window?),
            Self::Fullscreen => Action::SwitchFullscreen(window?),
            Self::Tiled => Action::SwitchTiled(window?),
            Self::TurnSplit => Action::TurnSplit(window?),
            Self::Move(side) => Action::MoveTile(window?, side),
            Self::Resize { side, held } => Action::Resize { window: window?, side, held },
            Self::SendTo(desktop) => Action::SendTo(window?, desktop),
        };
        Some(action.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn about_the_window_in_use_you_ask_nothing_when_there_is_none() {
        let about_it = [Shortcut::Close, Shortcut::Minimise, Shortcut::Tiled, Shortcut::Move(Side::Left)];
        assert!(about_it.iter().all(|shortcut| shortcut.asks_for(None).is_none()));
        assert_eq!(Shortcut::Minimise.asks_for(Some(3)), Some(Action::Minimise(3).into()));
        assert_eq!(Shortcut::Previous.asks_for(None), Some(Action::UsePrevious.into()));
    }
}
