/// How title bars look, for windows that have one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TitleBarSettings {
    pub height: i32,
    pub show_title: bool,
    pub title_size: i32,
    pub icon_size: i32,
    pub buttons: ButtonSide,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ButtonSide {
    Left,
    Right,
    Hidden,
}

impl Default for TitleBarSettings {
    fn default() -> Self {
        Self { height: 32, show_title: true, title_size: 15, icon_size: 11, buttons: ButtonSide::Right }
    }
}

impl TitleBarSettings {
    /// The title, but never bigger than what fits in the bar. Letters like "g" need room below the line too.
    pub fn fitting_title(&self, bar_height: i32) -> i32 {
        self.title_size.min(bar_height * 5 / 6)
    }

    /// An icon, but never so big that it leaves its circle.
    pub fn fitting_icon(&self, bar_height: i32) -> i32 {
        self.icon_size.min(bar_height * 6 / 10)
    }
}

impl ButtonSide {
    pub fn from_text(text: &str) -> Option<Self> {
        match text {
            "left" => Some(Self::Left),
            "right" => Some(Self::Right),
            "hidden" => Some(Self::Hidden),
            _ => None,
        }
    }
}
