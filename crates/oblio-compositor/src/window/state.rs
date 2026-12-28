use std::mem;

use oblio_world::{Deal, Frame, Shape};
use smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::State;

use super::AppWindow;

/// Apps draw no shadow, round corners or edges of their own when all four sides are taken.
const TAKEN: [State; 4] = [State::TiledLeft, State::TiledRight, State::TiledTop, State::TiledBottom];

/// All that an app hears about its window.
#[derive(Clone, Copy)]
pub struct Now {
    pub deal: Deal,
    pub in_use: bool,
    pub resizing: bool,
    pub awake: bool,
}

impl AppWindow {
    /// Returns whether the app has nothing to draw for it.
    pub(super) fn tell(&mut self, now: Now) -> bool {
        let Deal { frame: Frame { shape, .. }, room } = now.deal;
        // A dialog chooses its own size. We only say one when it should be something else than what the app drew, and then that stays.
        let fits = self.drawn().is_none_or(|drawn| [drawn.deal.room, drawn.size].contains(&room));
        let chooses = shape == Shape::Normal && self.knows_its_size() && fits;
        self.toplevel.with_pending_state(|state| {
            if !chooses {
                state.size = Some(room.into());
            }
            let about = [
                (State::Activated, now.in_use),
                (State::Resizing, now.resizing),
                (State::Maximized, shape == Shape::Maximised),
                (State::Fullscreen, shape == Shape::Fullscreen),
                // Nobody sees it and it's up to date, so the app needn't draw.
                (State::Suspended, !now.awake),
            ];
            for (what, is) in about.into_iter().chain(TAKEN.map(|side| (side, true))) {
                if is {
                    state.states.set(what);
                } else {
                    state.states.unset(what);
                }
            }
        });
        let message = if mem::take(&mut self.wants_answer) {
            Some(self.toplevel.send_configure())
        } else {
            self.toplevel.send_pending_configure()
        };
        self.agreement.ask(message, now.deal)
    }
}
