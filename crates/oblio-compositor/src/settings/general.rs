/// For all of the desktop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeneralSettings {
    /// Whether things move on the screen. Nothing of the compositor does yet, so for now only the shell uses it. Whatever moves here later has
    /// to ask for it too.
    pub animations: bool,
}

impl Default for GeneralSettings {
    fn default() -> Self {
        Self { animations: true }
    }
}
