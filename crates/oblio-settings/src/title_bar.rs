use crate::{Settings, table::Tables};

/// [title_bars]: how they look, for windows that have one. Which ones do and how tall it is, is in `Arrangement`.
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

impl TitleBarSettings {
    pub(crate) fn read(file: &Tables, now: Option<&Self>) -> Self {
        let bars = file.table("title_bars", now);
        Self {
            show_title: bars.yes_or_no("show_title", |now| now.show_title),
            icon_size: bars.number("icon_size", 6..=28, |now| now.icon_size),
            buttons: bars.word("buttons", ButtonSide::from_text, |now| now.buttons),
        }
    }
}

impl Default for TitleBarSettings {
    fn default() -> Self {
        Settings::default().title_bar_look
    }
}

impl ButtonSide {
    fn from_text(text: &str) -> Option<Self> {
        match text {
            "left" => Some(Self::Left),
            "right" => Some(Self::Right),
            "hidden" => Some(Self::Hidden),
            _ => None,
        }
    }
}
