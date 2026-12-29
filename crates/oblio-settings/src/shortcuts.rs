use toml_edit::{Item, TableLike};

use crate::table::Tables;

/// [shortcuts], as it's written. What the names do and what the keys mean, only the compositor knows.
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

impl ShortcutSettings {
    /// What isn't in it gets its default. What can't be keys at all does nothing.
    pub(crate) fn read(file: &Tables, now: Option<&Self>) -> Self {
        let table = match file.yours.get("shortcuts") {
            // Something else than a table. Nothing changes.
            Some(item) if !item.is_table_like() => return now.cloned().unwrap_or_else(|| Self::defaults(file)),
            item => item.and_then(Item::as_table_like),
        };
        let Self(mut all) = Self::defaults(file);
        for written in &mut all {
            let Some(item) = table.and_then(|table| table.get(&written.name)) else { continue };
            let keys = texts(item).unwrap_or_else(|| {
                let example = written.keys.first().map_or("Super+A", |keys| keys);
                let (name, value) = (&written.name, item.to_string());
                let what = format!("{name} in [shortcuts] can't be {}. Write it like \"{example}\"", value.trim());
                file.reading.mistake(item.span(), what);
                Vec::new()
            });
            (written.keys, written.line) = (keys, file.reading.line(item.span()));
        }
        Self(all)
    }

    fn defaults(file: &Tables) -> Self {
        let table = file.default.get("shortcuts").and_then(Item::as_table_like);
        let default = table
            .into_iter()
            .flat_map(TableLike::iter)
            .filter_map(|(name, keys)| Some(Written { name: name.to_owned(), keys: texts(keys)?, line: None }));
        Self(default.collect())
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
