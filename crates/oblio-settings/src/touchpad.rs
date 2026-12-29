use crate::table::Tables;

/// [touchpad]: how it behaves. A mouse has nothing to do with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TouchpadSettings {
    /// Tapping is clicking: one finger, two for the right button, three for the middle one.
    pub tap_to_click: bool,
    /// What you see goes along with your fingers, like on a phone.
    pub natural_scrolling: bool,
}

impl TouchpadSettings {
    pub(crate) fn read(file: &Tables, now: Option<&Self>) -> Self {
        let touchpad = file.table("touchpad", now);
        Self {
            tap_to_click: touchpad.yes_or_no("tap_to_click", |now| now.tap_to_click),
            natural_scrolling: touchpad.yes_or_no("natural_scrolling", |now| now.natural_scrolling),
        }
    }
}
