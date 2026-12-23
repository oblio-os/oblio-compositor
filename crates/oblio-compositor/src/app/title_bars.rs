use std::error::Error;

use oblio_world::Place;
use smithay::wayland::{
    compositor::with_states,
    shell::xdg::{ToplevelSurface, XdgToplevelSurfaceData},
};

use super::{AppWindow, Frame, Oblio};
use crate::{
    settings,
    title_bar::{Button, Layout, TitleBar},
};

impl Oblio {
    /// The window's title bar, if it has one.
    pub fn title_bar(&self, window: &AppWindow) -> Option<TitleBar> {
        let id = window.id;
        let pressed = self.pressed.filter(|(on, _)| *on == id).map(|(_, button)| (button, true));
        let under = self.bar.filter(|(on, _)| *on == id && self.pressed.is_none());
        let hovered = under.and_then(|(_, button)| Some((button?, false)));
        Some(TitleBar {
            window: id,
            place: self.bar_place(id)?,
            title: about(&window.surface).0,
            in_use: self.world.keyboard() == Some(id),
            lit: pressed.or(hovered),
        })
    }

    /// The window whose title bar is under the pointer, and the button there.
    pub fn title_bar_under_mouse(&self) -> Option<(u64, Option<Button>)> {
        let mouse = self.mouse.to_i32_floor::<i32>();
        let on_it = |id: &u64| self.shown(*id).is_some_and(|place| place.contains(mouse.x, mouse.y));
        let id = self.world.on_screen().into_iter().find(on_it)?;
        let bar = self.bar_place(id).filter(|bar| bar.contains(mouse.x, mouse.y))?;
        Some((id, Layout { width: bar.width, height: bar.height }.button_at(mouse.x - bar.x)))
    }

    /// Inside the border, above the app.
    fn bar_place(&self, id: u64) -> Option<Place> {
        let Frame { border, bar: height } = self.window(id)?.frame;
        let inside = self.shown(id)?.inside(border, 0);
        (height > 0 && inside.width > 0).then_some(Place { height, ..inside })
    }

    /// The app told us its name or a new title.
    pub fn learn_about(&mut self, surface: &ToplevelSurface) {
        if let Some(window) = self.windows.iter().find(|window| window.surface == *surface) {
            self.world.set_app(window.id, about(surface).1);
            self.changed = true;
        }
    }

    /// Title bars on or off for every app that has no choice of its own.
    pub fn switch_all_title_bars(&mut self) {
        self.world.title_bars.all = !self.world.title_bars.all;
        report(settings::save_title_bars(self.world.title_bars.all));
    }

    /// The title bar on or off for the app you're using. From now on it keeps its own choice.
    pub fn switch_title_bar(&mut self) {
        if let Some(window) = self.front() {
            let (id, app) = (window.id, about(&window.surface).1);
            self.world.switch_title_bar(id);
            report(settings::save_app_title_bar(&app, &self.world.title_bars));
        }
    }
}

fn report(saved: Result<(), Box<dyn Error>>) {
    if let Err(error) = saved {
        eprintln!("settings: not saved, because of a mistake in the file or its folder:\n{error}");
    }
}

/// A window's title, and the name of its app.
fn about(window: &ToplevelSurface) -> (String, String) {
    with_states(window.wl_surface(), |states| {
        let about = states.data_map.get::<XdgToplevelSurfaceData>().and_then(|about| about.lock().ok());
        let about = about.map(|about| (about.title.clone(), about.app_id.clone())).unwrap_or_default();
        (about.0.unwrap_or_default(), about.1.unwrap_or_default())
    })
}
