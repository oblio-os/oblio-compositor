use std::collections::BTreeMap;

use toml_edit::{Item, TableLike};

use crate::{Settings, table::Tables};

/// What decides where windows go. It's apart from the other `Settings`, because in the compositor something else owns this: the world, that
/// decides with it. So nobody there keeps a second copy.
#[derive(Clone, Debug, PartialEq)]
pub struct Arrangement {
    pub border_width: i32,
    pub title_bar_height: i32,
    pub inner_gap: i32,
    pub outer_gap: i32,
    /// How many desktops there are.
    pub desktops: i32,
    /// Whether apps have a title bar.
    pub title_bars: bool,
    /// Apps with their own choice, by their id.
    pub title_bars_of_apps: BTreeMap<String, bool>,
}

impl Arrangement {
    pub(crate) fn read(file: &Tables, now: Option<&Self>) -> Self {
        let (windows, bars) = (file.table("windows", now), file.table("title_bars", now));
        let (tiling, desktops) = (file.table("tiling", now), file.table("desktops", now));
        Self {
            border_width: windows.number("border_width", 0..=6, |now| now.border_width),
            title_bar_height: bars.number("height", 24..=48, |now| now.title_bar_height),
            inner_gap: tiling.number("inner_gap", 0..=60, |now| now.inner_gap),
            outer_gap: tiling.number("outer_gap", 0..=60, |now| now.outer_gap),
            desktops: desktops.number("count", 1..=10, |now| now.desktops),
            title_bars: bars.yes_or_no("show", |now| now.title_bars),
            title_bars_of_apps: bars.value(
                "apps",
                |apps| Some(read_apps(apps.as_table_like()?, now, file)),
                |now| now.title_bars_of_apps.clone(),
            ),
        }
    }
}

/// Any app can be in here, so none of these names is a mistake.
fn read_apps(apps: &dyn TableLike, now: Option<&Arrangement>, file: &Tables) -> BTreeMap<String, bool> {
    let shown = |(app, item): (&str, &Item)| {
        let stays = || {
            file.reading.mistake(item.span(), format!("the title bar of {app} has to be true or false"));
            now?.title_bars_of_apps.get(app).copied()
        };
        Some((app.to_owned(), item.as_bool().or_else(stays)?))
    };
    apps.iter().filter_map(shown).collect()
}

impl Default for Arrangement {
    fn default() -> Self {
        Settings::defaults().1
    }
}
