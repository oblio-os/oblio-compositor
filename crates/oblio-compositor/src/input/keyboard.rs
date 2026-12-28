use smithay::input::keyboard::Keycode;

/// The keys that are down and that no app may hear of. When one of them did something of ours, letting go of it is ours too.
#[derive(Default)]
pub struct OurKeys(Vec<Keycode>);

impl OurKeys {
    /// A key went down or up, and going down does something of ours or not. Returns whether it's ours.
    pub fn is_ours(&mut self, key: Keycode, pressed: bool, does_something: bool) -> bool {
        let was = self.0.contains(&key);
        self.0.retain(|ours| *ours != key);
        if pressed && does_something {
            self.0.push(key);
        }
        if pressed { does_something } else { was }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letting_go_of_a_key_belongs_to_whoever_heard_it_go_down() {
        let (mut ours, key, other) = (OurKeys::default(), Keycode::new(55), Keycode::new(56));
        assert!(ours.is_ours(key, true, true));
        assert!(!ours.is_ours(other, true, false));
        assert_eq!([other, key, key].map(|key| ours.is_ours(key, false, false)), [false, true, false]);
    }
}
