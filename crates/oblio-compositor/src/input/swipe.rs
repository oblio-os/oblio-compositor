use oblio_world::Side;

use super::shortcut::Shortcut;

/// How far your fingers go before it counts, about as many pixels as the mouse would have gone. A small slip does nothing.
const FAR_ENOUGH: f64 = 80.0;

/// Three fingers over the touchpad. One swipe does one thing, as soon as it went far enough: you don't have to lift your fingers.
#[derive(Default)]
pub struct Swipe {
    /// How far they went, to the right and down. Nothing when there's no swipe, or when it did its thing already.
    gone: Option<(f64, f64)>,
}

impl Swipe {
    pub fn begins(&mut self, fingers: u32) {
        self.gone = (fingers == 3).then_some((0.0, 0.0));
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
        let gone = self.gone.as_mut()?;
        *gone = (gone.0 + right, gone.1 + down);
        let (right, down) = *gone;
        if right.hypot(down) < FAR_ENOUGH {
            return None;
        }
        self.gone = None;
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
    fn a_small_slip_or_another_number_of_fingers_does_nothing() {
        assert_eq!([swipe(3, (4.0, 4.0)), swipe(4, (-30.0, 0.0))], [vec![], vec![]]);
        // Without a beginning, like after a restart in the middle of it.
        assert_eq!(Swipe::default().side((500.0, 0.0)), None);
    }
}
