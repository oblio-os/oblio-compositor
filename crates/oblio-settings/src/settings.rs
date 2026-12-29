use toml_edit::{Document, Item};

use crate::{
    Arrangement, CursorSettings, DefaultApps, GeneralSettings, MenuSettings, Mistake, PanelSettings, ShortcutSettings,
    Theme, TitleBarSettings, TouchpadSettings, WindowSettings, mistakes::Reading, table::Tables, text::DEFAULT,
};

/// What the settings file says, besides the `Arrangement` of windows. Each program takes what it needs.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub general: GeneralSettings,
    pub theme: Theme,
    pub default_apps: DefaultApps,
    pub windows: WindowSettings,
    pub menu: MenuSettings,
    pub bar: PanelSettings,
    pub dock: PanelSettings,
    pub title_bar_look: TitleBarSettings,
    pub cursor: CursorSettings,
    pub touchpad: TouchpadSettings,
    pub shortcuts: ShortcutSettings,
}

impl Settings {
    /// What this text says. Something that isn't in it gets its default. A value that makes no sense changes nothing: it stays as it is
    /// `now`. The mistakes come with it. With one that makes it unreadable, that's all there is.
    pub fn from_text(text: &str, now: &Self, arranged: &Arrangement) -> (Option<(Self, Arrangement)>, Vec<Mistake>) {
        let reading = Reading::new(text);
        let new = match Document::parse(text) {
            Ok(file) => {
                let default = default_file();
                mention_unknown_settings(&file, &default, &reading);
                Some(Self::read(&Tables { yours: &file, default: &default, reading: &reading }, Some((now, arranged))))
            }
            Err(error) => {
                let what = format!("{}, so nothing in this file counts until that's right", error.message());
                reading.mistake(error.span(), what);
                None
            }
        };
        (new, reading.mistakes())
    }

    /// What a new person has.
    pub(crate) fn defaults() -> (Self, Arrangement) {
        let default = default_file();
        Self::read(&Tables { yours: &default, default: &default, reading: &Reading::new(DEFAULT) }, None)
    }

    fn read(file: &Tables, now: Option<(&Self, &Arrangement)>) -> (Self, Arrangement) {
        let (now, arranged) = now.unzip();
        let settings = Self {
            general: GeneralSettings::read(file, now.map(|now| &now.general)),
            theme: Theme::read(file, now.map(|now| &now.theme)),
            default_apps: DefaultApps::read(file, now.map(|now| &now.default_apps)),
            windows: WindowSettings::read(file, now.map(|now| &now.windows)),
            menu: MenuSettings::read(file, now.map(|now| &now.menu)),
            bar: PanelSettings::bar(file, now.map(|now| &now.bar)),
            dock: PanelSettings::dock(file, now.map(|now| &now.dock)),
            title_bar_look: TitleBarSettings::read(file, now.map(|now| &now.title_bar_look)),
            cursor: CursorSettings::read(file, now.map(|now| &now.cursor)),
            touchpad: TouchpadSettings::read(file, now.map(|now| &now.touchpad)),
            shortcuts: ShortcutSettings::read(file, now.map(|now| &now.shortcuts)),
        };
        (settings, Arrangement::read(file, arranged))
    }
}

impl Default for Settings {
    fn default() -> Self {
        let (mut settings, _) = Self::defaults();
        // Those are lines in our file, not in yours.
        settings.shortcuts.0.iter_mut().for_each(|written| written.line = None);
        settings
    }
}

fn default_file() -> Document<&'static str> {
    Document::parse(DEFAULT).unwrap_or_else(|error| panic!("default.toml can't be read: {error}"))
}

/// The settings that don't exist, like after a typing mistake. The default file has every setting there is.
fn mention_unknown_settings(yours: &Document<&str>, all: &Document<&str>, reading: &Reading) {
    let unknown = |item: &Item, what: String| {
        reading.mistake(item.span(), format!("there's no {what}, so it does nothing"));
    };
    for (name, item) in yours.iter() {
        let Some(known) = all.get(name).and_then(Item::as_table_like) else {
            unknown(item, format!("[{name}]"));
            continue;
        };
        let Some(settings) = item.as_table_like() else {
            reading.mistake(item.span(), format!("{name} has to be a table, like [{name}], so nothing in it changes"));
            continue;
        };
        for (setting, value) in settings.iter().filter(|(setting, _)| !known.contains_key(setting)) {
            unknown(value, format!("{setting} in [{name}]"));
        }
    }
}
