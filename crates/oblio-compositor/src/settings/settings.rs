use std::collections::BTreeMap;

use oblio_world::{Choices, Sizes, TitleBars};
use smithay::backend::renderer::Color32F;
use toml_edit::{Document, Item};

use super::{
    ButtonSide, CursorSettings, DefaultApps, GeneralSettings, ShortcutSettings, TitleBarSettings, TouchpadSettings,
    file::mention_unknown_settings,
    mistakes::{Mistake, Reading},
    table::Table,
};
use crate::theme::{Theme, hex};

/// Everything in the settings file that's for the compositor itself. [menu], [bar] and [dock] are only for the shell. What you choose
/// about windows isn't here: that's `Choices`, and only the world has it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    pub general: GeneralSettings,
    pub theme: Theme,
    pub windows: WindowSettings,
    pub title_bar_look: TitleBarSettings,
    pub cursor: CursorSettings,
    pub touchpad: TouchpadSettings,
    pub default_apps: DefaultApps,
    pub shortcuts: ShortcutSettings,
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
    /// as it is `now`. The mistakes come with it. With one that makes it unreadable, that's all there is.
    pub fn from_text(text: &str, now: &Self, chosen: &Choices) -> (Option<(Self, Choices)>, Vec<Mistake>) {
        let reading = Reading::new(text);
        let new = match Document::parse(text) {
            Ok(file) => {
                mention_unknown_settings(&file, &reading);
                Some(Self::from_file(&file, now, chosen, &reading))
            }
            Err(error) => {
                let what = format!("{}, so nothing in this file counts until that's right", error.message());
                reading.mistake(error.span(), what);
                None
            }
        };
        (new, reading.mistakes())
    }

    fn from_file(file: &Document<&str>, now: &Self, chosen: &Choices, reading: &Reading) -> (Self, Choices) {
        let table = |name| Table::new(name, file.get(name), reading);
        let (theme, windows, tiling) = (table("theme"), table("windows"), table("tiling"));
        let (bars, cursor, defaults) = (table("title_bars"), table("cursor"), table("defaults"));
        let touchpad = table("touchpad");
        let default = Self::default();

        let (new, old) = (default.general, now.general);
        let general = GeneralSettings {
            animations: table("general").value("animations", Item::as_bool, new.animations, old.animations),
        };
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
        let (new, old) = (Sizes::default(), chosen.sizes);
        let sizes = Sizes {
            border: windows.number("border_width", 0..=6, new.border, old.border),
            title_bar: bars.number("height", 24..=48, new.title_bar, old.title_bar),
            inner_gap: tiling.number("inner_gap", 0..=60, new.inner_gap, old.inner_gap),
            outer_gap: tiling.number("outer_gap", 0..=60, new.outer_gap, old.outer_gap),
            smallest: new.smallest,
        };
        let desktops = table("desktops").number("count", 1..=10, 5, chosen.desktops);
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
        let (new, old) = (default.touchpad, now.touchpad);
        let touchpad = TouchpadSettings {
            tap_to_click: touchpad.value("tap_to_click", Item::as_bool, new.tap_to_click, old.tap_to_click),
            natural_scrolling: touchpad.value(
                "natural_scrolling",
                Item::as_bool,
                new.natural_scrolling,
                old.natural_scrolling,
            ),
        };
        let (new, old) = (default.default_apps, &now.default_apps);
        let default_apps = DefaultApps {
            terminal: defaults.text("terminal", new.terminal, &old.terminal),
            files: defaults.text("files", new.files, &old.files),
            browser: defaults.text("browser", new.browser, &old.browser),
        };
        let shortcuts = ShortcutSettings::read(file.get("shortcuts").and_then(Item::as_table_like), reading);
        let choices = Choices { sizes, title_bars: title_bars(&bars, &chosen.title_bars, reading), desktops };
        (Self { general, theme, windows, title_bar_look, cursor, touchpad, default_apps, shortcuts }, choices)
    }
}

fn title_bars(bars: &Table, now: &TitleBars, reading: &Reading) -> TitleBars {
    let all = bars.value("show", Item::as_bool, false, now.all);
    let mut apps = BTreeMap::new();
    for (app, shown) in bars.table("apps") {
        match shown.as_bool().or_else(|| now.apps.get(app).copied()) {
            Some(shown) => drop(apps.insert(app.to_owned(), shown)),
            None => reading.mistake(shown.span(), format!("the title bar of {app} has to be true or false")),
        }
    }
    TitleBars { all, apps }
}
