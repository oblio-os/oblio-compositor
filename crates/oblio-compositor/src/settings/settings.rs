use std::collections::BTreeMap;

use oblio_world::{Sizes, TitleBars};
use smithay::backend::renderer::Color32F;
use toml_edit::{DocumentMut, Item, TomlError};

use super::{ButtonSide, CursorSettings, DefaultApps, TitleBarSettings, table::Table};
use crate::theme::{Theme, hex};

/// Everything in the settings file that's for the compositor. [menu], [bar] and [dock] are only for the shell.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    pub theme: Theme,
    /// Borders, title bars and gaps.
    pub sizes: Sizes,
    pub windows: WindowSettings,
    /// Which apps have a title bar.
    pub title_bars: TitleBars,
    pub title_bar_look: TitleBarSettings,
    pub cursor: CursorSettings,
    pub default_apps: DefaultApps,
}

/// What's the same for every window, besides its sizes.
#[derive(Clone, Debug, PartialEq)]
pub struct WindowSettings {
    pub corner_radius: i32,
    pub inactive_color: Color32F,
    pub resize_area: i32,
    /// Hold our key, and you see where each arrow would take you.
    pub direction_guide: bool,
    /// How long you hold it before you see that, in milliseconds.
    pub direction_guide_delay: i32,
}

impl Default for WindowSettings {
    fn default() -> Self {
        Self {
            corner_radius: 10,
            inactive_color: hex(0x444548),
            resize_area: 10,
            direction_guide: true,
            direction_guide_delay: 300,
        }
    }
}

impl Settings {
    /// What the file says. Something that isn't in it gets its default. A value that makes no sense changes nothing: it stays
    /// as it is `now`.
    pub fn from_text(text: &str, now: &Self) -> Result<Self, TomlError> {
        let file: DocumentMut = text.parse()?;
        let table = |name| Table::new(name, file.get(name));
        let (theme, windows, tiling) = (table("theme"), table("windows"), table("tiling"));
        let (bars, cursor, defaults) = (table("title_bars"), table("cursor"), table("defaults"));
        let default = Self::default();

        let (new, old) = (default.theme, &now.theme);
        let theme = Theme {
            accent: theme.color("accent", new.accent, old.accent),
            background: theme.color("background", new.background, old.background),
            surface: theme.color("surface", new.surface, old.surface),
            text: theme.color("text", new.text, old.text),
            text_dim: theme.color("text_dim", new.text_dim, old.text_dim),
            font: theme.text("font", new.font, &old.font),
            text_size: theme.number("text_size", 8..=20, new.text_size, old.text_size),
        };
        let (new, old) = (default.sizes, now.sizes);
        let sizes = Sizes {
            border: windows.number("border_width", 0..=6, new.border, old.border),
            title_bar: bars.number("height", 24..=48, new.title_bar, old.title_bar),
            inner_gap: tiling.number("inner_gap", 0..=60, new.inner_gap, old.inner_gap),
            outer_gap: tiling.number("outer_gap", 0..=60, new.outer_gap, old.outer_gap),
        };
        let (new, old) = (default.windows, &now.windows);
        let windows = WindowSettings {
            corner_radius: windows.number("corner_radius", 0..=24, new.corner_radius, old.corner_radius),
            inactive_color: windows.color("inactive_color", new.inactive_color, old.inactive_color),
            resize_area: windows.number("resize_area", 2..=30, new.resize_area, old.resize_area),
            direction_guide: windows.value("direction_guide", Item::as_bool, new.direction_guide, old.direction_guide),
            direction_guide_delay: windows.number(
                "direction_guide_delay",
                0..=2000,
                new.direction_guide_delay,
                old.direction_guide_delay,
            ),
        };
        let (new, old) = (default.title_bar_look, now.title_bar_look);
        let side = |item: &Item| ButtonSide::from_text(item.as_str()?);
        let title_bar_look = TitleBarSettings {
            show_title: bars.value("show_title", Item::as_bool, new.show_title, old.show_title),
            icon_size: bars.number("icon_size", 6..=28, new.icon_size, old.icon_size),
            buttons: bars.value("buttons", side, new.buttons, old.buttons),
        };
        let (new, old) = (default.cursor, &now.cursor);
        let cursor = CursorSettings {
            theme: cursor.text("theme", new.theme, &old.theme),
            size: cursor.number("size", 12..=144, new.size, old.size),
        };
        let (new, old) = (default.default_apps, &now.default_apps);
        let default_apps = DefaultApps {
            terminal: defaults.text("terminal", new.terminal, &old.terminal),
            files: defaults.text("files", new.files, &old.files),
            browser: defaults.text("browser", new.browser, &old.browser),
        };
        Ok(Self {
            theme,
            sizes,
            windows,
            title_bars: title_bars(&bars, &now.title_bars),
            title_bar_look,
            cursor,
            default_apps,
        })
    }
}

fn title_bars(bars: &Table, now: &TitleBars) -> TitleBars {
    let all = bars.value("show", Item::as_bool, false, now.all);
    let mut apps = BTreeMap::new();
    for (app, shown) in bars.table("apps") {
        match shown.as_bool().or_else(|| now.apps.get(app).copied()) {
            Some(shown) => drop(apps.insert(app.to_owned(), shown)),
            None => eprintln!("settings: the title bar of {app} has to be true or false"),
        }
    }
    TitleBars { all, apps }
}
