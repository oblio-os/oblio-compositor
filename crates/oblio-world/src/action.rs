use serde::{Deserialize, Serialize};

use crate::{DesktopNumber, Edges, Side, state::State};

/// What someone wants: you, with a key or the mouse, or an app for its own window. Each one says only that. It gives no answer, knows no
/// rules, and tells nobody. What it does exactly is at the function it calls.
///
/// A window number that isn't there does nothing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Action {
    // Going to a window or a desktop.
    Use(u64),
    UsePrevious,
    UseNeighbour(Side),
    /// You let go of our key, so the way you went with the arrows is over.
    EndPath,
    Minimise(u64),
    BringBackLast,
    GoTo(DesktopNumber),
    GoToNext,
    GoToPrevious,
    GoToEmpty,
    ShowDesktop,
    SendTo(u64, DesktopNumber),

    // Where a window is, and how big.
    Maximise(u64, bool),
    Fullscreen(u64, bool),
    SwitchMaximised(u64),
    SwitchFullscreen(u64),
    SwitchTiled(u64),
    SwitchMode,
    FillUp,
    TurnSplit(u64),
    MoveTile(u64, Side),
    Resize {
        window: u64,
        side: Side,
        held: bool,
    },

    // The mouse, and where it is. What you hold after it, the world knows.
    Grab(u64, (f64, f64)),
    GrabEdges(u64, Edges, (f64, f64)),
    /// The ones that belong to where the mouse is on it.
    GrabEdgesFrom(u64, (f64, f64)),
    DragTo((f64, f64)),
    LetGo,

    // Title bars, for the app of this window or for all.
    SwitchTitleBar(u64),
    SwitchAllTitleBars,
}

impl State {
    pub(crate) fn act(&mut self, action: Action) {
        match action {
            Action::Use(id) => self.use_window(id),
            Action::UsePrevious => self.use_previous(),
            Action::UseNeighbour(side) => self.use_neighbour(side),
            Action::EndPath => self.end_path(),
            Action::Minimise(id) => self.minimise(id),
            Action::BringBackLast => self.bring_back_last(),
            Action::GoTo(desktop) => self.go_to(desktop),
            Action::GoToNext => self.go_to_next(),
            Action::GoToPrevious => self.go_to_previous(),
            Action::GoToEmpty => self.go_to_empty(),
            Action::ShowDesktop => self.show_desktop(),
            Action::SendTo(id, desktop) => self.send_to(id, desktop),
            Action::Maximise(id, on) => self.maximise(id, on),
            Action::Fullscreen(id, on) => self.fullscreen(id, on),
            Action::SwitchMaximised(id) => self.switch_maximised(id),
            Action::SwitchFullscreen(id) => self.switch_fullscreen(id),
            Action::SwitchTiled(id) => self.switch_tiled(id),
            Action::SwitchMode => self.switch_mode(),
            Action::FillUp => self.fill_up(),
            Action::TurnSplit(id) => self.turn_split(id),
            Action::MoveTile(id, side) => self.move_tile(id, side),
            Action::Resize { window, side, held } => self.resize(window, side, held),
            Action::Grab(id, mouse) => self.grab(id, mouse),
            Action::GrabEdges(id, edges, mouse) => self.grab_edges(id, edges, mouse),
            Action::GrabEdgesFrom(id, mouse) => self.grab_edges_from(id, mouse),
            Action::DragTo(mouse) => self.drag_to(mouse),
            Action::LetGo => self.let_go(),
            Action::SwitchTitleBar(id) => self.switch_title_bar(id),
            Action::SwitchAllTitleBars => self.switch_all_title_bars(),
        }
    }

    /// Some come again and again while nothing changed, like where the mouse is. Those don't have to happen.
    pub(crate) fn is_done_already(&self, action: &Action) -> bool {
        match action {
            Action::EndPath => self.path.is_none() && self.arrow_edges.is_none(),
            Action::DragTo(mouse) => self.held.as_ref().is_none_or(|held| held.is_at(*mouse)),
            Action::LetGo => self.held.is_none(),
            _ => false,
        }
    }
}
