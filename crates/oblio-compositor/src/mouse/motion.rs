use oblio_world::Place;
use smithay::{
    backend::input::{Axis, AxisRelativeDirection, AxisSource},
    input::pointer::AxisFrame,
    utils::{Logical, Point},
};

use super::{Mouse, Over, mouse::Part};

impl Mouse {
    /// It stops at the edge of the screen.
    pub fn move_by(&mut self, by: Point<f64, Logical>, screen: Place) {
        let to = self.at + by;
        let within = |at: f64, length: i32| at.clamp(0.0, f64::from((length - 1).max(0)));
        self.at = (within(to.x, screen.width), within(to.y, screen.height)).into();
    }

    pub fn move_to(&mut self, at: Point<f64, Logical>) {
        self.at = at;
    }

    /// It's on this now. During a click, only what you clicked can be lit.
    pub fn is_on(&mut self, over: Over) {
        self.over = if self.is_free() || self.pressed.is_some() { over } else { Over::Else };
    }

    /// Does the app under it have to hear where it is? From now on it knows. This is the part of it that's there, and whether that's
    /// what has the mouse already.
    pub fn is_news(&mut self, part: &Part, knows: bool) -> bool {
        let now = Some((self.at, part.clone()));
        let news = !knows || self.told != now;
        self.told = now;
        news
    }
}

/// What the app hears. For each way there's how far it went, and a wheel's steps. A way that has nothing to do with it has neither.
pub fn scroll(time: u32, source: AxisSource, natural: bool, ways: [(Axis, Option<f64>, Option<f64>); 2]) -> AxisFrame {
    // Natural scrolling is only for fingers on a touchpad.
    let turned = natural && source == AxisSource::Finger;
    // Fingers on a touchpad stop at some point, and then the distance is 0. Without hearing that, an app like Firefox thinks they're
    // still there. A wheel has no end.
    let ends = matches!(source, AxisSource::Finger | AxisSource::Continuous);
    let mut scroll = AxisFrame::new(time).source(source);
    for (axis, distance, steps) in ways {
        let distance_is_known = distance.is_some();
        // A wheel counts in steps of 120; a touchpad gives the distance itself.
        let distance = distance.or(steps.map(|steps| steps / 8.0)).unwrap_or(0.0);
        if distance != 0.0 {
            scroll = scroll.value(axis, if turned { -distance } else { distance });
            if turned {
                // For something that should follow your fingers whatever you chose, like a volume slider.
                scroll = scroll.relative_direction(axis, AxisRelativeDirection::Inverted);
            }
            if let Some(steps) = steps {
                scroll = scroll.v120(axis, steps as i32);
            }
        } else if ends && distance_is_known {
            scroll = scroll.stop(axis);
        }
    }
    scroll
}
