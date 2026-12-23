use smithay::{
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::Serial,
    wayland::shell::wlr_layer::{Layer as Level, LayerSurface},
};

use super::Layer;
use crate::app::Oblio;

/// Everything on a layer, in the order it opened.
#[derive(Default)]
pub struct Layers {
    all: Vec<Layer>,
    /// The one you clicked last, while it has the keyboard.
    pub(super) used: Option<WlSurface>,
}

impl Layers {
    pub fn find(&self, surface: &WlSurface) -> Option<&Layer> {
        self.all.iter().find(|layer| layer.surface() == surface)
    }

    /// The ones you can see on this level, the one in front first.
    pub(super) fn on(&self, level: Level) -> impl Iterator<Item = &Layer> {
        self.all.iter().rev().filter(move |layer| layer.level() == level && layer.is_drawn())
    }
}

impl Oblio {
    pub fn new_layer(&mut self, surface: LayerSurface) {
        self.layers.all.push(Layer::new(surface));
    }

    pub fn layer_closed(&mut self, surface: &WlSurface) {
        self.layers.all.retain(|layer| layer.surface() != surface);
        self.layers.used = self.layers.used.take().filter(|used| used != surface);
        self.world_changed();
    }

    /// Its program drew something. Before that, a new one asks how big it may be.
    pub fn layer_has_news(&mut self, surface: &WlSurface) {
        let Some(at) = self.layers.all.iter().position(|layer| layer.surface() == surface) else { return };
        let was_drawn = self.layers.all[at].is_drawn();
        let news = self.layers.all[at].learn();
        let layer = &self.layers.all[at];
        if !layer.is_drawn() && !was_drawn && !layer.is_told() {
            let screen = self.world.screen();
            self.arrange((screen.width, screen.height));
            self.layers.all[at].tell_size();
        } else if news {
            // It may keep other room now, or want the keyboard.
            self.world_changed();
        }
    }

    pub fn layer_answered(&mut self, surface: &WlSurface, message: Serial) {
        if let Some(layer) = self.layers.all.iter_mut().find(|layer| layer.surface() == surface) {
            layer.answered(message);
            self.changed = true;
        }
    }

    /// Tell them when their size changed.
    pub fn tell_layers_their_size(&mut self) {
        self.layers.all.iter_mut().filter(|layer| layer.is_told()).for_each(Layer::tell_size);
    }

    /// Everything gets its place on a screen of this size, and windows the room that's left.
    pub fn arrange(&mut self, screen: (i32, i32)) {
        let panels: Vec<_> = self.layers.all.iter().map(Layer::panel).collect();
        let before = (self.world.screen(), self.world.window_space());
        let mut moved = false;
        for (layer, place) in self.layers.all.iter_mut().zip(self.world.arrange(screen, &panels)) {
            moved |= layer.place != place;
            layer.place = place;
        }
        if before.0 != self.world.screen() {
            // It was made to fit the old screen.
            self.close_menu();
        }
        if moved || before != (self.world.screen(), self.world.window_space()) {
            self.look_again();
        }
    }

    /// The ones in front of the windows, and the ones behind them. A fullscreen window covers them all, except what's meant to
    /// be over everything, and what you're typing in.
    pub fn visible_layers(&self) -> (Vec<&Layer>, Vec<&Layer>) {
        let (over, top) = (self.layers.on(Level::Overlay), self.layers.on(Level::Top));
        if self.world.shows_fullscreen() {
            let typing = self.keyboard_layer().map(Layer::surface);
            return (over.chain(top.filter(|layer| Some(layer.surface()) == typing)).collect(), Vec::new());
        }
        (over.chain(top).collect(), self.layers.on(Level::Bottom).chain(self.layers.on(Level::Background)).collect())
    }
}
