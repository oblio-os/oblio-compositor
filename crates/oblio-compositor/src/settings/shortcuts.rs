use toml_edit::{Document, Item, TableLike};

use super::{file::DEFAULT, mistakes::Reading};

/// What [shortcuts] says, as it's written. Which ones there are and what the keys mean, `input` knows.
#[derive(Clone, Debug, PartialEq)]
pub struct ShortcutSettings(pub Vec<Written>);

/// One line of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Written {
    pub name: String,
    /// Any of these does it. Without one, no key does.
    pub keys: Vec<String>,
    /// Nothing when it's not in the file, and it has its default.
    pub line: Option<usize>,
}

impl Default for ShortcutSettings {
    fn default() -> Self {
        let file = Document::parse(DEFAULT).ok();
        let table = file.as_ref().and_then(|file| file.get("shortcuts")).and_then(Item::as_table_like);
        let default = table
            .into_iter()
            .flat_map(TableLike::iter)
            .filter_map(|(name, keys)| Some(Written { name: name.to_owned(), keys: texts(keys)?, line: None }));
        Self(default.collect())
    }
}

impl ShortcutSettings {
    /// What isn't in it gets its default. What can't be keys at all does nothing.
    pub fn read(table: Option<&dyn TableLike>, reading: &Reading) -> Self {
        let Self(mut all) = Self::default();
        for written in &mut all {
            let Some(item) = table.and_then(|table| table.get(&written.name)) else { continue };
            let keys = texts(item).unwrap_or_else(|| {
                let example = written.keys.first().map_or("Super+A", |keys| keys);
                let (name, value) = (&written.name, item.to_string());
                let what = format!("{name} in [shortcuts] can't be {}. Write it like \"{example}\"", value.trim());
                reading.mistake(item.span(), what);
                Vec::new()
            });
            (written.keys, written.line) = (keys, reading.line(item.span()));
        }
        Self(all)
    }
}

/// One text, or a few in a list. An empty one is no key at all.
fn texts(item: &Item) -> Option<Vec<String>> {
    let texts: Vec<String> = match (item.as_str(), item.as_array()) {
        (Some(text), _) => vec![text.to_owned()],
        (_, Some(list)) => list.iter().map(|text| Some(text.as_str()?.to_owned())).collect::<Option<_>>()?,
        _ => return None,
    };
    Some(texts.into_iter().filter(|text| !text.trim().is_empty()).collect())
}
