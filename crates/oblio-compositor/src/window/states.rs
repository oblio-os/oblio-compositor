use std::mem;

use oblio_world::{Deal, Frame, Shape};
use smithay::reexports::{
    wayland_protocols::xdg::shell::server::xdg_toplevel::State, wayland_server::protocol::wl_surface::WlSurface,
};

use super::AppWindow;
use crate::app::Oblio;

/// Apps draw no shadow, round corners or edges of their own when all four sides are taken.
const TAKEN: [State; 4] = [State::TiledLeft, State::TiledRight, State::TiledTop, State::TiledBottom];

/// All that an app hears about its window.
struct Now {
    deal: Deal,
    in_use: bool,
    resizing: bool,
    awake: bool,
}

impl Oblio {
    /// Tell the apps what changed. An app that hasn't answered yet gets the newest state later, instead of a pile of old ones.
    pub fn tell_apps_their_state(&mut self) {
        let (awake, in_use, resizing) = (self.world.awake(), self.in_use(), self.resizing());
        let mut news = false;
        for window in &mut self.windows {
            let id = window.id;
            if !window.toplevel.is_initial_configure_sent() || window.agreement.is_waiting() {
                continue;
            }
            let Some(deal) = self.world.deal(id) else { continue };
            let (in_use, resizing) = (in_use == Some(id), resizing == Some(id));
            let nothing_to_draw = window.tell(Now { deal, in_use, resizing, awake: awake.contains(&id) });
            if nothing_to_draw && self.world.has_ready(id, deal) {
                self.changed |= self.together.wait_without_picture(id, deal);
            } else if nothing_to_draw {
                window.agreement.keep_picture_for(deal);
            }
            news |= self.world.learn(id, window.needs(), window.drawn());
        }
        if news {
            self.look_again();
        }
    }

    /// A new window waits for its first state before it draws anything.
    pub(super) fn tell_app_its_first_state(&mut self, surface: &WlSurface) {
        let (in_use, new) = (self.in_use(), |window: &&mut AppWindow| window.surface() == surface);
        if let Some(window) = self.windows.iter_mut().find(new)
            && !window.toplevel.is_initial_configure_sent()
            && let Some(deal) = self.world.deal(window.id)
        {
            window.wants_answer = true;
            window.tell(Now { deal, in_use: in_use == Some(window.id), resizing: false, awake: true });
        }
    }
}

impl AppWindow {
    /// Returns whether the app has nothing to draw for it.
    fn tell(&mut self, now: Now) -> bool {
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
