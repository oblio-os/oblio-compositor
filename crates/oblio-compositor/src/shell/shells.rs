use smithay::reexports::wayland_server::Resource;

use super::{
    OblioShellV1,
    protocol::oblio_shell_v1::{EVT_MISTAKES_SINCE, EVT_TILES_NEW_WINDOWS_SINCE},
};

/// What the shell hears about the desktop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct News {
    /// How many desktops there are.
    pub desktops: u32,
    /// The one that you see.
    pub on_screen: u32,
    /// Are new windows tiled there?
    pub tiles_new_windows: bool,
    /// What's wrong in the settings file, one on each line.
    pub mistakes: String,
}

/// The shell, and what it heard last. There can be two for a moment, when a new one takes over.
#[derive(Default)]
pub struct Shells(Vec<(OblioShellV1, Option<News>)>);

impl Shells {
    /// It wants to hear everything from now on.
    pub fn listens(&mut self, shell: OblioShellV1) {
        self.0.push((shell, None));
    }

    /// This is how it is now. Each hears only what's different from what it heard before.
    pub fn tell(&mut self, now: News) {
        self.0.retain(|(shell, _)| shell.is_alive());
        for (shell, before) in self.0.iter_mut().filter(|(_, before)| before.as_ref() != Some(&now)) {
            let before_that = before.as_ref();
            if before_that.map(|before| before.desktops) != Some(now.desktops) {
                shell.desktops(now.desktops);
            }
            if before_that.map(|before| before.on_screen) != Some(now.on_screen) {
                shell.on_screen(now.on_screen);
            }
            let is_new = before_that.map(|before| &before.mistakes) != Some(&now.mistakes);
            if is_new && shell.version() >= EVT_MISTAKES_SINCE {
                shell.mistakes(now.mistakes.clone());
            }
            let is_new = before_that.map(|before| before.tiles_new_windows) != Some(now.tiles_new_windows);
            if is_new && shell.version() >= EVT_TILES_NEW_WINDOWS_SINCE {
                shell.tiles_new_windows(now.tiles_new_windows.into());
            }
            shell.done();
            *before = Some(now.clone());
        }
    }

    #[cfg(test)]
    pub fn count(&self) -> usize {
        self.0.len()
    }
}
