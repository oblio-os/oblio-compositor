use std::time::{Duration, Instant};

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
    /// You pressed a key or let go of one. While you hold ours, it comes after this long. Nothing is never.
    pub fn update(&mut self, after: Option<Duration>, now: Instant) {
        match (&self, after) {
            (Self::Off, Some(after)) => *self = Self::ComesAt(now + after),
            (_, None) => *self = Self::Off,
            _ => {}
        }
    }

    /// Is it time yet?
    pub fn show_in_time(&mut self, now: Instant) {
        if self.comes_at().is_some_and(|at| at <= now) {
            *self = Self::Shown;
        }
    }

    /// When there will be something new to draw.
    pub fn comes_at(&self) -> Option<Instant> {
        if let Self::ComesAt(at) = self { Some(*at) } else { None }
    }

    pub fn is_shown(&self) -> bool {
        matches!(self, Self::Shown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_comes_when_you_hold_the_key_and_goes_when_you_let_go() {
        let (now, wait) = (Instant::now(), Duration::from_millis(300));
        let mut guide = DirectionGuide::default();
        guide.update(Some(wait), now);
        // Another key in the meantime changes nothing.
        guide.update(Some(wait), now + wait / 2);
        guide.show_in_time(now + wait / 2);
        assert_eq!((guide.is_shown(), guide.comes_at()), (false, Some(now + wait)));
        guide.show_in_time(now + wait);
        assert!(guide.is_shown());
        guide.update(None, now + wait);
        guide.show_in_time(now + wait * 9);
        assert!(!guide.is_shown());
    }
}
