use crate::{Color, Settings, table::Tables};

/// [theme]: how everything looks that Oblio draws itself.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    /// Everything that stands out.
    pub accent: Color,
    /// Behind everything.
    pub background: Color,
    /// What menus and title bars are made of, and the text on them.
    pub surface: Color,
    pub text: Color,
    /// Less important than text.
    pub text_dim: Color,
    pub font: String,
    pub text_size: i32,
}

impl Theme {
    pub(crate) fn read(file: &Tables, now: Option<&Self>) -> Self {
        let theme = file.table("theme", now);
        Self {
            accent: theme.color("accent", |now| now.accent),
            background: theme.color("background", |now| now.background),
            surface: theme.color("surface", |now| now.surface),
            text: theme.color("text", |now| now.text),
            text_dim: theme.color("text_dim", |now| now.text_dim),
            font: theme.text("font", |now| &now.font),
            text_size: theme.number("text_size", 8..=20, |now| now.text_size),
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Settings::default().theme
    }
}
