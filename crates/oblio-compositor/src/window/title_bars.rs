use std::error::Error;

use oblio_world::{Place, Shape};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;

use super::AppWindow;
use crate::{
    app::Oblio,
    mouse::{Held, Over},
    settings,
    title_bar::{Layout, TitleBar},
};

impl Oblio {
    /// The window's title bar, if it has one.
    pub fn title_bar(&self, window: &AppWindow) -> Option<TitleBar> {
        let id = window.id;
        let lit = match (&self.mouse.held, self.mouse.over) {
            (Some(Held::Button(on, button)), _) if *on == id => Some((*button, true)),
            (None, Over::Bar(on, Some(button))) if on == id => Some((button, false)),
            _ => None,
        };
        Some(TitleBar {
            window: id,
            place: self.bar_place(id)?,
            title: window.title(),
            in_use: self.in_use() == Some(id),
            maximised: self.world.frame_shown(id)?.shape == Shape::Maximised,
            look: self.settings.title_bar_look,
            lit,
        })
    }

    /// The title bar of this window, if this point is on it, and the button there.
    pub fn title_bar_at(&self, id: u64, x: i32, y: i32) -> Option<Over> {
        let bar = self.bar_place(id).filter(|bar| bar.contains(x, y))?;
        Some(Over::Bar(id, Layout::new(bar.width, bar.height, &self.settings.title_bar_look).button_at(x - bar.x)))
    }

    fn bar_place(&self, id: u64) -> Option<Place> {
        self.world.frame_shown(id)?.title_bar(self.world.shown(id)?)
    }

    /// The app told us its name or a new title.
    pub fn learn_about(&mut self, surface: &WlSurface) {
        if let Some(window) = self.windows.of(surface) {
            let (id, app, title) = (window.id, window.app(), window.title());
            self.world.set_app(id, app);
            self.world.set_title(id, title);
            self.changed = true;
        }
    }

    /// The title bar on or off for the app you're using. From now on it keeps its own choice.
    pub fn switch_title_bar(&mut self) {
        if let Some((app, shown)) = self.in_use().and_then(|id| self.world.switch_title_bar(id)) {
            report(settings::save_app_title_bar(&app, shown));
        }
    }

    /// Title bars on or off for every app that has no choice of its own.
    pub fn switch_all_title_bars(&mut self) {
        report(settings::save_title_bars(self.world.switch_all_title_bars()));
    }
}

fn report(saved: Result<(), Box<dyn Error>>) {
    if let Err(error) = saved {
        eprintln!("settings: not saved, because of a mistake in the file or its folder:\n{error}");
    }
}
