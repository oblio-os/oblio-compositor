use std::{env, error::Error, ffi::OsString, fs, io, path::PathBuf};

use crate::{
    Arrangement, Mistake, News, Settings,
    text::{DEFAULT, with_missing_settings, with_title_bar},
    watch::watch,
};

/// Where the settings file is. Nothing here finds it by itself: whoever wants to read or write one has to have this. So a test, with a file of
/// its own, can never end up in yours.
#[derive(Clone, Debug)]
pub struct SettingsFile(Option<PathBuf>);

impl SettingsFile {
    /// The one of the person who uses this computer.
    pub fn yours() -> Self {
        Self(place(env::var_os("XDG_CONFIG_HOME"), env::var_os("HOME")))
    }

    pub fn at(path: PathBuf) -> Self {
        Self(Some(path))
    }

    fn path(&self) -> Result<PathBuf, Box<dyn Error>> {
        self.0.clone().ok_or("there's no home folder, so there are no settings".into())
    }

    /// When Oblio starts: a file from an older Oblio gets the settings it doesn't have yet, so you can see what there is.
    pub fn bring_up_to_date(&self) -> Result<(), Box<dyn Error>> {
        match fs::read_to_string(self.path()?) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => self.write(DEFAULT),
            // One with a mistake stays as it is. You hear about it when we read it.
            text => match with_missing_settings(&text?) {
                Ok(Some(new)) => self.write(&new),
                Ok(None) | Err(_) => Ok(()),
            },
        }
    }

    /// With a mistake in a setting, that one stays as it is `now`, and you hear what's wrong with it. Nothing new when the file can't be read.
    pub fn read(&self, now: &Settings, arranged: &Arrangement) -> (Option<(Settings, Arrangement)>, Vec<Mistake>) {
        let text = self.path().and_then(|path| {
            fs::read_to_string(&path).map_err(|error| format!("{} can't be read: {error}", path.display()).into())
        });
        match text {
            Ok(text) => Settings::from_text(&text, now, arranged),
            Err(error) => (None, vec![Mistake { line: None, what: error.to_string() }]),
        }
    }

    /// Hear it when it changes.
    pub fn watch(&self) -> Result<News, Box<dyn Error>> {
        watch(self.path()?)
    }

    pub fn save_title_bars(&self, shown: bool) -> Result<(), Box<dyn Error>> {
        self.change(|text| with_title_bar(text, None, shown))
    }

    pub fn save_app_title_bar(&self, app: &str, shown: bool) -> Result<(), Box<dyn Error>> {
        self.change(|text| with_title_bar(text, Some(app), shown))
    }

    fn change(&self, new: impl Fn(&str) -> Result<String, Box<dyn Error>>) -> Result<(), Box<dyn Error>> {
        let text = match fs::read_to_string(self.path()?) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => DEFAULT.to_owned(),
            text => text?,
        };
        self.write(&new(&text)?)
    }

    /// Written next to the file first, so that nobody ever reads half of it.
    fn write(&self, text: &str) -> Result<(), Box<dyn Error>> {
        let path = real(self.path()?);
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let new = path.with_extension("toml.new");
        fs::write(&new, text)?;
        fs::rename(new, path)?;
        Ok(())
    }
}

/// Some people keep the real file somewhere else, with a link to it here. The link stays, also when the real file isn't there
/// (yet).
fn real(path: PathBuf) -> PathBuf {
    let link = || path.parent().zip(fs::read_link(&path).ok()).map(|(folder, to)| folder.join(to));
    fs::canonicalize(&path).ok().or_else(link).unwrap_or(path)
}

/// An empty variable is the same as none.
fn place(config: Option<OsString>, home: Option<OsString>) -> Option<PathBuf> {
    let folder = |value: Option<OsString>| value.filter(|value| !value.is_empty()).map(PathBuf::from);
    let config = folder(config).or_else(|| Some(folder(home)?.join(".config")))?;
    Some(config.join("oblio/desktop-settings.toml"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_in_your_config_folder_wherever_that_is() {
        let place = |config: Option<&str>, home: Option<&str>| {
            place(config.map(OsString::from), home.map(OsString::from)).map(|path| path.display().to_string())
        };
        let inside = |folder: &str| Some(format!("{folder}/oblio/desktop-settings.toml"));
        assert_eq!(place(Some("/config"), Some("/home/me")), inside("/config"));
        assert_eq!(place(None, Some("/home/me")), inside("/home/me/.config"));
        assert_eq!(place(Some(""), Some("/home/me")), inside("/home/me/.config"));
        assert_eq!([place(None, None), place(Some(""), Some(""))], [None, None]);
    }

    #[test]
    fn without_a_home_everything_says_so_and_nothing_stops() {
        let nowhere = SettingsFile(None);
        assert!(
            nowhere.bring_up_to_date().is_err() && nowhere.watch().is_err() && nowhere.save_title_bars(true).is_err()
        );
        let (new, mistakes) = nowhere.read(&Settings::default(), &Arrangement::default());
        assert_eq!((new, mistakes.len()), (None, 1));
    }
}
