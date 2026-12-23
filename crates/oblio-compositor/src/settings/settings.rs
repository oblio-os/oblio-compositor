use std::ops::RangeInclusive;

use oblio_world::TitleBars;
use smithay::backend::renderer::Color32F;
use toml_edit::{DocumentMut, Item, TomlError};

use super::{ButtonSide, CursorSettings, TitleBarSettings, color};
use crate::theme::hex;

/// Everything in the settings file.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    pub windows: WindowSettings,
    /// Which apps have a title bar, and how it looks.
    pub title_bars: TitleBars,
    pub title_bar: TitleBarSettings,
    pub cursor: CursorSettings,
}

/// How every window looks.
#[derive(Clone, Debug, PartialEq)]
pub struct WindowSettings {
    pub border_width: i32,
    pub corner_radius: i32,
    pub accent_color: Color32F,
    pub inactive_color: Color32F,
    pub resize_area: i32,
}

impl Default for WindowSettings {
    fn default() -> Self {
        let (accent_color, inactive_color) = (hex(0xE6C784), hex(0x444548));
        Self { border_width: 2, corner_radius: 10, accent_color, inactive_color, resize_area: 10 }
    }
}

impl Settings {
    /// What the file says. Something that isn't in it gets its default. A value that makes no sense changes nothing: it stays
    /// as it is `now`.
    pub fn from_text(text: &str, now: &Self) -> Result<Self, TomlError> {
        let file: DocumentMut = text.parse()?;
        let default = WindowSettings::default();
        let windows = |name: &str| file.get("windows")?.get(name);
        let bars = |name: &str| file.get("title_bars")?.get(name);
        let cursor = |name: &str| file.get("cursor")?.get(name);

        let mut title_bars = TitleBars {
            all: value("show", bars("show"), Item::as_bool, false, now.title_bars.all),
            ..TitleBars::default()
        };
        for (app, shown) in bars("apps").and_then(Item::as_table_like).into_iter().flat_map(|apps| apps.iter()) {
            match shown.as_bool().or_else(|| now.title_bars.apps.get(app).copied()) {
                Some(shown) => drop(title_bars.apps.insert(app.to_owned(), shown)),
                None => eprintln!("settings: the title bar of {app} has to be true or false"),
            }
        }

        let number = |item, name, range: RangeInclusive<i32>, default, now| {
            let read =
                |item: &Item| Some(item.as_integer()?.clamp((*range.start()).into(), (*range.end()).into()) as i32);
            value(name, item, read, default, now)
        };
        let color = |name, default, now| {
            value(name, windows(name), |item: &Item| color::from_text(item.as_str()?), default, now)
        };
        let windows = WindowSettings {
            border_width: number(
                windows("border_width"),
                "border_width",
                0..=6,
                default.border_width,
                now.windows.border_width,
            ),
            corner_radius: number(
                windows("corner_radius"),
                "corner_radius",
                0..=24,
                default.corner_radius,
                now.windows.corner_radius,
            ),
            accent_color: color("accent_color", default.accent_color, now.windows.accent_color),
            inactive_color: color("inactive_color", default.inactive_color, now.windows.inactive_color),
            resize_area: number(
                windows("resize_area"),
                "resize_area",
                2..=30,
                default.resize_area,
                now.windows.resize_area,
            ),
        };
        let default = CursorSettings::default();
        let name = |item: &Item| Some(item.as_str()?.to_owned());
        let cursor = CursorSettings {
            theme: value("theme", cursor("theme"), name, default.theme, now.cursor.theme.clone()),
            size: number(cursor("size"), "size", 12..=144, default.size, now.cursor.size),
        };
        let (default, now) = (TitleBarSettings::default(), now.title_bar);
        let side = |item: &Item| ButtonSide::from_text(item.as_str()?);
        let title_bar = TitleBarSettings {
            height: number(bars("height"), "height", 24..=48, default.height, now.height),
            show_title: value("show_title", bars("show_title"), Item::as_bool, default.show_title, now.show_title),
            title_size: number(bars("title_size"), "title_size", 6..=40, default.title_size, now.title_size),
            icon_size: number(bars("icon_size"), "icon_size", 6..=28, default.icon_size, now.icon_size),
            buttons: value("buttons", bars("buttons"), side, default.buttons, now.buttons),
        };
        Ok(Self { windows, title_bars, title_bar, cursor })
    }
}

fn value<T>(name: &str, item: Option<&Item>, read: impl Fn(&Item) -> Option<T>, default: T, now: T) -> T {
    let Some(item) = item else { return default };
    read(item).unwrap_or_else(|| {
        eprintln!("settings: {name} can't be {}, so it stays as it was", item.to_string().trim());
        now
    })
}
