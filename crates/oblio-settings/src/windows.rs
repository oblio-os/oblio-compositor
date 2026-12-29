use crate::{Color, table::Tables};

/// [windows]: what's the same for every window. How thick the border is, is in `Arrangement`.
#[derive(Clone, Debug, PartialEq)]
pub struct WindowSettings {
    pub corner_radius: i32,
    pub inactive_color: Color,
    pub resize_area: i32,
    /// Hold our key, and you see where each arrow would take you.
    pub direction_guide: bool,
    /// How long you hold it before you see that, in milliseconds.
    pub direction_guide_delay: i32,
}

impl WindowSettings {
    pub(crate) fn read(file: &Tables, now: Option<&Self>) -> Self {
        let windows = file.table("windows", now);
        Self {
            corner_radius: windows.number("corner_radius", 0..=24, |now| now.corner_radius),
            inactive_color: windows.color("inactive_color", |now| now.inactive_color),
            resize_area: windows.number("resize_area", 2..=30, |now| now.resize_area),
            direction_guide: windows.yes_or_no("direction_guide", |now| now.direction_guide),
            direction_guide_delay: windows.number("direction_guide_delay", 0..=2000, |now| now.direction_guide_delay),
        }
    }
}
