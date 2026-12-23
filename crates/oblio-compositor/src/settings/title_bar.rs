/// How title bars look, for windows that have one. How tall they are is one of the world's `Sizes`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TitleBarSettings {
    pub show_title: bool,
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
        Self { show_title: true, icon_size: 11, buttons: ButtonSide::Right }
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
