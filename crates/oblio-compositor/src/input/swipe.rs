use oblio_world::Side;

use super::shortcut::Shortcut;

/// How far your fingers go before it counts, about as many pixels as the mouse would have gone. A small slip does nothing.
const FAR_ENOUGH: f64 = 80.0;

/// Three fingers over the touchpad. One swipe does one thing, as soon as it went far enough: you don't have to lift your fingers.
#[derive(Default)]
pub enum Swipe {
    /// There's none, or not with three fingers.
    #[default]
    NotOurs,
    /// They went this far, to the right and down.
    Going(f64, f64),
    /// It did its thing already.
    Done,
}

impl Swipe {
    /// Returns whether it's ours, until it ends.
    pub fn begins(&mut self, fingers: u32) -> bool {
        *self = if fingers == 3 { Self::Going(0.0, 0.0) } else { Self::NotOurs };
        self.is_ours()
    }

    pub fn is_ours(&self) -> bool {
        !matches!(self, Self::NotOurs)
    }

    /// Returns whether it was ours.
    pub fn ends(&mut self) -> bool {
        let was = self.is_ours();
        *self = Self::NotOurs;
        was
    }

    /// What it's for, once. Desktops go along with your fingers, like pages: to the left, and the next one comes in from the right.
    pub fn goes(&mut self, by: (f64, f64)) -> Option<Shortcut> {
        match self.side(by)? {
            Side::Left => Some(Shortcut::NextDesktop),
            Side::Right => Some(Shortcut::PreviousDesktop),
            Side::Top => Some(Shortcut::Fullscreen),
            Side::Bottom => None,
        }
    }

    /// The side they went to, once.
    fn side(&mut self, (right, down): (f64, f64)) -> Option<Side> {
        let Self::Going(so_far, so_far_down) = *self else { return None };
        let (right, down) = (so_far + right, so_far_down + down);
        if right.hypot(down) < FAR_ENOUGH {
            *self = Self::Going(right, down);
            return None;
        }
        *self = Self::Done;
        Some(match right.abs() > down.abs() {
            true if right < 0.0 => Side::Left,
            true => Side::Right,
            false if down < 0.0 => Side::Top,
            false => Side::Bottom,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a swipe does that goes this far ten times.
    fn swipe(fingers: u32, step: (f64, f64)) -> Vec<Side> {
        let mut swipe = Swipe::default();
        swipe.begins(fingers);
        (0..10).filter_map(|_| swipe.side(step)).collect()
    }

    #[test]
    fn three_fingers_do_one_thing_per_swipe() {
        let ways = [(-30.0, 9.0), (30.0, -9.0), (9.0, -30.0), (-9.0, 30.0)];
        let sides = [Side::Left, Side::Right, Side::Top, Side::Bottom];
        assert_eq!(ways.map(|step| swipe(3, step)), sides.map(|side| vec![side]));
    }

    #[test]
    fn it_stays_ours_until_you_lift_your_fingers() {
        let mut swipe = Swipe::default();
        assert!(!swipe.is_ours() && !swipe.begins(4) && !swipe.ends());
        assert!(swipe.begins(3));
        assert_eq!(swipe.side((-900.0, 0.0)), Some(Side::Left));
        assert!(swipe.is_ours() && swipe.ends() && !swipe.is_ours());
    }

    #[test]
    fn a_small_slip_or_another_number_of_fingers_does_nothing() {
        assert_eq!([swipe(3, (4.0, 4.0)), swipe(4, (-30.0, 0.0))], [vec![], vec![]]);
        // Without a beginning, like after a restart in the middle of it.
        assert_eq!(Swipe::default().side((500.0, 0.0)), None);
    }
}
