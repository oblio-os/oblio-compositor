// ~/.config/oblio/desktop-settings.toml. People write in this file too, so we change as little as we can: only the value
// that's new, and never a file that we can't read.

use std::{env, error::Error, fs, io, path::PathBuf};

use oblio_world::TitleBars;
use toml_edit::{DocumentMut, Item, TableLike, Value};

use super::Settings;

/// What a new person gets.
pub const DEFAULT: &str = include_str!("default.toml");

/// When Oblio starts: a file from an older Oblio gets the settings it doesn't have yet, so you can see what there is.
pub fn bring_up_to_date() -> Result<(), Box<dyn Error>> {
    match fs::read_to_string(path()?) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => write(DEFAULT),
        text => match with_missing_settings(&text?)? {
            Some(new) => write(&new),
            None => Ok(()),
        },
    }
}

/// The same text with every setting it lacks, and the comment that explains it. Nothing if it lacks none. A setting that has
/// another name now keeps its value, and one that doesn't exist any more is taken out.
pub fn with_missing_settings(text: &str) -> Result<Option<String>, Box<dyn Error>> {
    let mut file: DocumentMut = text.parse()?;
    let all: DocumentMut = DEFAULT.parse()?;
    let mut changed = remove_title_size(&mut file);
    let accent = accent_with_an_old_name(&mut file);
    for (name, settings) in all.iter() {
        let Some(settings) = settings.as_table() else { continue };
        let table = file.entry(name).or_insert_with(toml_edit::table).as_table_mut();
        // Written in another way than ours, like on one line: then we leave it alone.
        let Some(table) = table else { continue };
        for (name, _) in settings.iter().filter(|(_, setting)| setting.is_value()) {
            if let (false, Some((name, setting))) = (table.contains_key(name), settings.get_key_value(name)) {
                table.insert_formatted(name, setting.clone());
                changed = true;
            }
        }
    }
    if let Some(accent) = accent {
        changed = true;
        *table(file.as_table_mut(), "theme")?.entry("accent").or_insert(Item::None) = Item::Value(accent);
    }
    Ok(changed.then(|| file.to_string()))
}

/// The accent colour was in [windows] first, and then in [colors]. It's taken out of there, unless [theme] has it already.
fn accent_with_an_old_name(file: &mut DocumentMut) -> Option<Value> {
    if file.get("theme").and_then(|theme| theme.get("accent")).is_some() {
        return None;
    }
    let mut take = |table: &str, name| file.get_mut(table)?.as_table_like_mut()?.remove(name)?.into_value().ok();
    let (newer, older) = (take("colors", "accent"), take("windows", "accent_color"));
    if file.get("colors").and_then(Item::as_table_like).is_some_and(TableLike::is_empty) {
        file.remove("colors");
    }
    newer.or(older)
}

/// Titles had a size of their own once. Now all text has the one in [theme].
fn remove_title_size(file: &mut DocumentMut) -> bool {
    let Some(bars) = file.get_mut("title_bars").and_then(Item::as_table_mut) else { return false };
    if bars.remove("title_size").is_none() {
        return false;
    }
    // Our comment above the setting before it was about both.
    if let Some(mut title) = bars.key_mut("show_title") {
        let comment = title.leaf_decor().prefix().and_then(|text| text.as_str()).unwrap_or_default();
        let new = comment
            .replace(", and how big its letters are, in pixels: 6 to 40. It never gets bigger than what fits.", ".");
        title.leaf_decor_mut().set_prefix(new);
    }
    true
}

/// Read the settings. With a mistake in the file, everything stays as it is `now`.
pub fn read(now: &Settings) -> Result<Settings, Box<dyn Error>> {
    let path = path()?;
    let text = fs::read_to_string(&path)?;
    Settings::from_text(&text, now).map_err(|error| format!("{} has a mistake:\n{error}", path.display()).into())
}

pub fn save_title_bars(shown: bool) -> Result<(), Box<dyn Error>> {
    change(|text| with_title_bar(text, None, shown))
}

pub fn save_app_title_bar(app: &str, title_bars: &TitleBars) -> Result<(), Box<dyn Error>> {
    let Some(shown) = title_bars.apps.get(app) else { return Ok(()) };
    change(|text| with_title_bar(text, Some(app), *shown))
}

fn change(new: impl Fn(&str) -> Result<String, Box<dyn Error>>) -> Result<(), Box<dyn Error>> {
    let text = match fs::read_to_string(path()?) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => DEFAULT.to_owned(),
        text => text?,
    };
    write(&new(&text)?)
}

/// The same text, with the title bar on or off for one app or for all.
pub fn with_title_bar(text: &str, app: Option<&str>, shown: bool) -> Result<String, Box<dyn Error>> {
    let mut file: DocumentMut = text.parse()?;
    let bars = table(file.as_table_mut(), "title_bars")?;
    match app {
        Some(app) => set(table(bars, "apps")?, app, shown),
        None => set(bars, "show", shown),
    }
    Ok(file.to_string())
}

fn table<'a>(parent: &'a mut dyn TableLike, name: &str) -> Result<&'a mut dyn TableLike, Box<dyn Error>> {
    let table = parent.entry(name).or_insert_with(toml_edit::table).as_table_like_mut();
    table.ok_or_else(|| format!("{name} in the settings file should be a table").into())
}

/// Keeps the comment behind the old value.
fn set(table: &mut dyn TableLike, name: &str, shown: bool) {
    match table.get_mut(name).and_then(Item::as_value_mut) {
        Some(old) => {
            let around = old.decor().clone();
            *old = Value::from(shown);
            *old.decor_mut() = around;
        }
        None => drop(table.insert(name, toml_edit::value(shown))),
    }
}

/// Written next to the file first, so that nobody ever reads half of it.
fn write(text: &str) -> Result<(), Box<dyn Error>> {
    let path = path()?;
    // Some people keep the real file somewhere else, with a link to it here. The link stays.
    let path = fs::canonicalize(&path).unwrap_or(path);
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let new = path.with_extension("toml.new");
    fs::write(&new, text)?;
    fs::rename(new, path)?;
    Ok(())
}

pub fn path() -> Result<PathBuf, Box<dyn Error>> {
    let set = |name| env::var_os(name).filter(|value| !value.is_empty()).map(PathBuf::from);
    let settings = set("XDG_CONFIG_HOME").or_else(|| Some(set("HOME")?.join(".config")));
    Ok(settings.ok_or("there's no home folder")?.join("oblio/desktop-settings.toml"))
}
