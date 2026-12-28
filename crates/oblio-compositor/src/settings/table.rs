use std::ops::RangeInclusive;

use smithay::backend::renderer::Color32F;
use toml_edit::{Item, TableLike};

use super::{color, mistakes::Reading};

/// One table of the settings file, like [theme]. A setting that isn't in it gets its default. A value that makes no sense changes
/// nothing: it stays as it is now.
pub struct Table<'a> {
    name: &'a str,
    reading: &'a Reading<'a>,
    settings: Option<&'a dyn TableLike>,
}

impl<'a> Table<'a> {
    pub fn new(name: &'a str, item: Option<&'a Item>, reading: &'a Reading<'a>) -> Self {
        Self { name, reading, settings: item.and_then(Item::as_table_like) }
    }

    pub fn value<T>(&self, name: &str, read: impl Fn(&Item) -> Option<T>, default: T, now: T) -> T {
        let Some(item) = self.settings.and_then(|settings| settings.get(name)) else { return default };
        read(item).unwrap_or_else(|| {
            let (table, value) = (self.name, item.to_string());
            let what = format!("{name} in [{table}] can't be {}, so it stays as it was", value.trim());
            self.reading.mistake(item.span(), what);
            now
        })
    }

    /// A number outside this range becomes the nearest one in it.
    pub fn number(&self, name: &str, range: RangeInclusive<i32>, default: i32, now: i32) -> i32 {
        let (least, most) = range.into_inner();
        self.value(name, |item| Some(item.as_integer()?.clamp(least.into(), most.into()) as i32), default, now)
    }

    pub fn color(&self, name: &str, default: Color32F, now: Color32F) -> Color32F {
        self.value(name, |item| color::from_text(item.as_str()?), default, now)
    }

    pub fn text(&self, name: &str, default: String, now: &str) -> String {
        self.value(name, |item| Some(item.as_str()?.to_owned()), default, now.to_owned())
    }

    /// Everything in a table inside this one.
    pub fn table(&self, name: &str) -> impl Iterator<Item = (&'a str, &'a Item)> {
        let table = self.settings.and_then(|settings| settings.get(name)).and_then(Item::as_table_like);
        table.into_iter().flat_map(TableLike::iter)
    }
}
