use std::time::{Duration, Instant};

use crate::app::Oblio;

/// Hold our key for a moment, and you see where each arrow would take you. Someone who's quick never sees it.
#[derive(Default)]
pub enum DirectionGuide {
    #[default]
    Off,
    /// You're holding the key, and it shows at this time.
    ComesAt(Instant),
    Shown,
}

impl DirectionGuide {
    /// When there will be something new to draw.
    pub fn comes_at(&self) -> Option<Instant> {
        if let Self::ComesAt(at) = self { Some(*at) } else { None }
    }
}

impl Oblio {
    /// You pressed a key or let go of one.
    pub(super) fn start_or_stop_guide(&mut self) {
        let (wanted, delay) = (self.settings.windows.direction_guide, self.settings.windows.direction_guide_delay);
        match (&self.direction_guide, wanted && self.holds_our_key()) {
            (DirectionGuide::Off, true) => {
                self.direction_guide = DirectionGuide::ComesAt(Instant::now() + Duration::from_millis(delay as u64));
            }
            (DirectionGuide::ComesAt(_) | DirectionGuide::Shown, false) => {
                self.direction_guide = DirectionGuide::Off;
                self.changed = true;
            }
            _ => {}
        }
    }

    /// Is it time yet?
    pub fn show_guide_in_time(&mut self) {
        if self.direction_guide.comes_at().is_some_and(|at| at <= Instant::now()) {
            self.direction_guide = DirectionGuide::Shown;
        }
    }

    /// The windows to mark. None while you drag something: then you hold the key for that.
    pub fn guided_to(&self) -> Vec<u64> {
        let shown = matches!(self.direction_guide, DirectionGuide::Shown) && self.mouse.held.is_none();
        if shown { self.world.within_reach() } else { Vec::new() }
    }
}
