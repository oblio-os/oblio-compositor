use smithay::{
    backend::renderer::{Color32F, damage::OutputDamageTracker, element::Element},
    utils::{Physical, Size, Transform},
};

/// What's on the screen now. An app can wake us without anything new, and then there's nothing to draw. The graphics card has a few pictures
/// that it uses in turn, and it would bring the next one up to date and show it, though it looks the same.
#[derive(Default)]
pub struct LastPicture(Option<Known>);

struct Known {
    size: Size<i32, Physical>,
    background: Color32F,
    things: OutputDamageTracker,
}

impl LastPicture {
    /// This comes on the screen. Returns whether that's any different.
    pub fn becomes<T: Element>(&mut self, things: &[T], background: Color32F, size: Size<i32, Physical>) -> bool {
        let last = self.0.take().filter(|last| (last.size, last.background) == (size, background));
        let is_new = last.is_none();
        let new = || Known { size, background, things: OutputDamageTracker::new(size, 1.0, Transform::Normal) };
        let last = self.0.insert(last.unwrap_or_else(new));
        // 1 is since the last time. It only fails for a screen that doesn't have a size.
        let different = last.things.damage_output(1, things).map_or(true, |(places, _)| places.is_some());
        is_new || different
    }

    /// Nobody knows what's on it. So whatever comes is different.
    pub fn is_unknown(&mut self) {
        self.0 = None;
    }
}

#[cfg(test)]
mod tests {
    use smithay::backend::renderer::{
        element::Kind,
        element::solid::{SolidColorBuffer, SolidColorRenderElement},
    };

    use super::*;

    #[test]
    fn only_what_looks_different_is_new() {
        const RED: Color32F = Color32F::new(1.0, 0.0, 0.0, 1.0);
        const BLUE: Color32F = Color32F::new(0.0, 0.0, 1.0, 1.0);
        let thing = SolidColorBuffer::new((10, 10), RED);
        let at = |x: i32| [SolidColorRenderElement::from_buffer(&thing, (x, 5), 1.0, 1.0, Kind::Unspecified)];
        let mut last = LastPicture::default();
        let mut is_new = |x, background, size: (i32, i32)| {
            [last.becomes(&at(x), background, size.into()), last.becomes(&at(x), background, size.into())]
        };
        assert_eq!(is_new(5, RED, (100, 100)), [true, false]);
        assert_eq!(is_new(6, RED, (100, 100)), [true, false]);
        assert_eq!(is_new(6, BLUE, (100, 100)), [true, false]);
        assert_eq!(is_new(6, BLUE, (200, 100)), [true, false]);
        // Somewhere that isn't on the screen.
        assert_eq!(is_new(900, BLUE, (200, 100)), [true, false]);
        assert_eq!(is_new(950, BLUE, (200, 100)), [false, false]);
        last.is_unknown();
        assert!(last.becomes(&at(950), BLUE, (200, 100).into()));
    }
}
