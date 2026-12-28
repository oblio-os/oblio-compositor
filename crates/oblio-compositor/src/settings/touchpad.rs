/// How the touchpad behaves. A mouse has nothing to do with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TouchpadSettings {
    /// Tapping is clicking: one finger, two for the right button, three for the middle one.
    pub tap_to_click: bool,
    /// What you see goes along with your fingers, like on a phone.
    pub natural_scrolling: bool,
}

impl Default for TouchpadSettings {
    fn default() -> Self {
        Self { tap_to_click: true, natural_scrolling: true }
    }
}
