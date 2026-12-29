use crate::table::Tables;

/// [general]: for all of the desktop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeneralSettings {
    /// Whether things move on the screen. Whatever moves has to ask for this first.
    pub animations: bool,
}

impl GeneralSettings {
    pub(crate) fn read(file: &Tables, now: Option<&Self>) -> Self {
        let general = file.table("general", now);
        Self { animations: general.yes_or_no("animations", |now| now.animations) }
    }
}
