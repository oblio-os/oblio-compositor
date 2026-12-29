use std::ops::RangeInclusive;

use toml_edit::{Document, Item, TableLike};

use crate::{Color, mistakes::Reading};

/// Your file, and the one that has every setting there is.
pub struct Tables<'a> {
    pub yours: &'a Document<&'a str>,
    pub default: &'a Document<&'static str>,
    pub reading: &'a Reading<'a>,
}

impl<'a> Tables<'a> {
    /// `now` is what these settings are at this moment. For the defaults themselves there's nothing yet.
    pub fn table<T>(&self, name: &'static str, now: Option<&'a T>) -> Table<'a, T> {
        let yours = self.yours.get(name).map(|item| item.as_table_like().ok_or(NotATable));
        let default = self.default.get(name).and_then(Item::as_table_like);
        Table { name, yours, default, now, reading: self.reading }
    }
}

/// Like `windows = 3`. You heard of it already, when we looked for names that don't exist.
#[derive(Clone, Copy)]
struct NotATable;

/// One table of the settings file, like [theme]. A setting that isn't in yours gets its default. A value that makes no sense changes
/// nothing: it stays as it is now.
pub struct Table<'a, T> {
    name: &'static str,
    yours: Option<Result<&'a dyn TableLike, NotATable>>,
    default: Option<&'a dyn TableLike>,
    now: Option<&'a T>,
    reading: &'a Reading<'a>,
}

impl<'a, T> Table<'a, T> {
    /// `read` says what it is, or nothing when it makes no sense. `now` finds it in what the settings are at this moment.
    pub fn value<V>(&self, name: &str, read: impl Fn(&Item) -> Option<V>, now: impl Fn(&T) -> V) -> V {
        let default = || match self.default.and_then(|table| table.get(name)).and_then(&read) {
            Some(value) => value,
            // Never in a program that passed its tests: this is the same every time, and already when it starts.
            None => panic!("{name} in [{}] has no good default in default.toml", self.name),
        };
        let stays = || self.now.map_or_else(default, now);
        let item = match self.yours {
            Some(Ok(yours)) => yours.get(name),
            Some(Err(NotATable)) => return stays(),
            None => None,
        };
        let Some(item) = item else { return default() };
        read(item).unwrap_or_else(|| {
            let what = format!("{name} in [{}] can't be {}, so it stays as it was", self.name, item.to_string().trim());
            self.reading.mistake(item.span(), what);
            stays()
        })
    }

    pub fn yes_or_no(&self, name: &str, now: impl Fn(&T) -> bool) -> bool {
        self.value(name, Item::as_bool, now)
    }

    /// A number outside this range becomes the nearest one in it.
    pub fn number(&self, name: &str, range: RangeInclusive<i32>, now: impl Fn(&T) -> i32) -> i32 {
        let (least, most) = range.into_inner();
        self.value(name, |item| Some(item.as_integer()?.clamp(least.into(), most.into()) as i32), now)
    }

    pub fn color(&self, name: &str, now: impl Fn(&T) -> Color) -> Color {
        self.value(name, |item| Color::from_text(item.as_str()?), now)
    }

    pub fn text(&self, name: &str, now: impl Fn(&T) -> &String) -> String {
        self.value(name, |item| Some(item.as_str()?.to_owned()), |settings| now(settings).clone())
    }

    /// One of a few words.
    pub fn word<V>(&self, name: &str, read: impl Fn(&str) -> Option<V>, now: impl Fn(&T) -> V) -> V {
        self.value(name, |item| read(item.as_str()?), now)
    }
}
