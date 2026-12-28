use oblio_world::Place;
use smithay::{
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::Serial,
    wayland::{
        compositor::{get_role, with_states},
        shell::wlr_layer::{Anchor, LAYER_SURFACE_ROLE, Layer as Level, LayerSurface, LayerSurfaceCachedState},
    },
};

use super::Layer;

/// Everything on a layer, in the order it opened.
#[derive(Default)]
pub struct Layers {
    all: Vec<Layer>,
    /// The one you clicked last, while it has the keyboard.
    used: Option<WlSurface>,
}

// What their programs do.
impl Layers {
    pub fn open(&mut self, surface: LayerSurface) {
        self.all.push(Layer::new(surface));
    }

    pub fn close(&mut self, surface: &WlSurface) {
        self.all.retain(|layer| layer.surface() != surface);
        self.used = self.used.take().filter(|used| used != surface);
    }

    /// Something new on this surface: a picture, or a question.
    pub fn learn(&mut self, surface: &WlSurface) {
        self.find_mut(surface).into_iter().for_each(Layer::learn);
    }

    /// Before every new picture. When a program closes its bar and goes on with the surface, Smithay still checks it as a bar, one without a
    /// size, and ends the program for that. So it gets edges to hold on to, which nobody sees.
    pub fn look_after(&self, surface: &WlSurface) {
        if get_role(surface) == Some(LAYER_SURFACE_ROLE) && self.find(surface).is_none() {
            with_states(surface, |states| {
                states.cached_state.get::<LayerSurfaceCachedState>().pending().anchor = Anchor::all();
            });
        }
    }

    pub fn answered(&mut self, surface: &WlSurface, message: Serial) {
        self.find_mut(surface).into_iter().for_each(|layer| layer.answered(message));
    }
}

// Where they are.
impl Layers {
    /// Everything gets its place on a screen of this size. Returns the room that's left for windows.
    pub fn arrange(&mut self, screen: (i32, i32)) -> Place {
        let panels: Vec<_> = self.all.iter().map(Layer::panel).collect();
        let (places, room) = oblio_world::arrange(screen, &panels);
        self.all.iter_mut().zip(places).for_each(|(layer, place)| layer.place = place);
        room
    }

    /// Their programs hear what's new about their size.
    pub fn tell(&mut self) {
        self.all.iter_mut().for_each(Layer::tell);
    }

    pub fn find(&self, surface: &WlSurface) -> Option<&Layer> {
        self.all.iter().find(|layer| layer.surface() == surface)
    }

    fn find_mut(&mut self, surface: &WlSurface) -> Option<&mut Layer> {
        self.all.iter_mut().find(|layer| layer.surface() == surface)
    }

    /// The ones in front of the windows, and the ones behind them. A window can cover the whole screen, and then it covers them all,
    /// except what's meant to be over everything, and what you're typing in.
    pub fn visible(&self, covered: bool) -> (Vec<&Layer>, Vec<&Layer>) {
        let (over, top) = (self.on(Level::Overlay), self.on(Level::Top));
        if covered {
            let typing = self.in_use().map(Layer::surface);
            return (over.chain(top.filter(|layer| Some(layer.surface()) == typing)).collect(), Vec::new());
        }
        (over.chain(top).collect(), self.on(Level::Bottom).chain(self.on(Level::Background)).collect())
    }

    /// The ones you can see on this level, the one in front first.
    fn on(&self, level: Level) -> impl Iterator<Item = &Layer> {
        self.all.iter().rev().filter(move |layer| layer.level() == level && layer.is_drawn())
    }
}

// Which one has the keyboard. Then no window is in use.
impl Layers {
    /// It takes the keyboard, or you clicked it.
    pub fn in_use(&self) -> Option<&Layer> {
        let mut in_front = self.on(Level::Overlay).chain(self.on(Level::Top));
        let used = || self.find(self.used.as_ref()?).filter(|layer| layer.wants_keyboard());
        in_front.find(|layer| layer.takes_keyboard()).or_else(used)
    }

    /// You clicked it.
    pub fn click(&mut self, surface: &WlSurface) {
        if self.find(surface).is_some_and(Layer::wants_keyboard) {
            self.used = Some(surface.clone());
        }
    }

    /// Back to the windows.
    pub fn leave(&mut self) {
        self.used = None;
    }
}
