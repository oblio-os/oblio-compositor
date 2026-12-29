use oblio_world::{Action, Place, Shape};

use super::Oblio;
use crate::{
    mouse::Over,
    title_bar::{Layout, TitleBar},
    window::AppWindow,
};

impl Oblio {
    /// The window's title bar, if it has one.
    pub(super) fn title_bar(&self, window: &AppWindow) -> Option<TitleBar> {
        let id = window.id();
        Some(TitleBar {
            window: id,
            place: self.bar_place(id)?,
            title: window.title(),
            in_use: self.in_use() == Some(id),
            maximised: self.world.frame_shown(id)?.shape == Shape::Maximised,
            look: self.settings.title_bar_look,
            lit: self.mouse.lit(id, self.world.holding().is_some()),
        })
    }

    /// The title bar of this window, if this point is on it, and the button there.
    pub(super) fn title_bar_at(&self, id: u64, x: i32, y: i32) -> Option<Over> {
        let bar = self.bar_place(id).filter(|bar| bar.contains(x, y))?;
        Some(Over::Bar(id, Layout::new(bar.width, bar.height, &self.settings.title_bar_look).button_at(x - bar.x)))
    }

    fn bar_place(&self, id: u64) -> Option<Place> {
        self.world.frame_shown(id)?.title_bar(self.world.shown(id)?)
    }

    /// What you choose with a shortcut goes in the settings file too, so it's there the next time.
    pub(super) fn save_title_bars(&self, action: &Action) {
        let bars = &self.world.choices().title_bars;
        let saved = match action {
            Action::SwitchAllTitleBars => self.settings_file.save_title_bars(bars.all),
            Action::SwitchTitleBar(id) => {
                let app = self.windows.get(*id).map(AppWindow::app).unwrap_or_default();
                let Some(shown) = bars.apps.get(&app) else { return };
                self.settings_file.save_app_title_bar(&app, *shown)
            }
            _ => return,
        };
        if let Err(error) = saved {
            oblio_say::say!("settings: not saved, because of a mistake in the file or its folder:\n{error}");
        }
    }
}
