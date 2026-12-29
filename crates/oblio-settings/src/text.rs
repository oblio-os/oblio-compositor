// Changing the text of the settings file. People write in it too, so we change as little as we can: only the value that's new, and never a
// file that we can't read.

use std::error::Error;

use toml_edit::{DocumentMut, Item, TableLike, Value};

/// What a new person gets, and the only place that has the defaults.
pub const DEFAULT: &str = include_str!("default.toml");

/// The same text with every setting it lacks, and the comment that explains it. Nothing if it lacks none.
pub fn with_missing_settings(text: &str) -> Result<Option<String>, Box<dyn Error>> {
    let mut file: DocumentMut = text.parse()?;
    let all: DocumentMut = DEFAULT.parse()?;
    let mut changed = false;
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
    Ok(changed.then(|| file.to_string()))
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
