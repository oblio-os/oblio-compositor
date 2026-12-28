use std::mem;

use oblio_world::{Edges, Fit, Keeps, Margin, Panel, Place};
use smithay::{
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::Serial,
    wayland::{
        compositor::with_states,
        shell::wlr_layer::{
            Anchor, ExclusiveZone, KeyboardInteractivity, Layer as Level, LayerSurface, LayerSurfaceCachedState,
        },
    },
};

use crate::surface::{drawn_size, limited};

/// One thing on a layer.
pub struct Layer {
    surface: LayerSurface,
    /// What its program said about it, with its last picture.
    about: About,
    pub(super) place: Place,
    size: Size,
}

/// How far we are with telling its program how big it is. It waits for that before it draws.
#[derive(Clone, Copy, PartialEq)]
enum Size {
    /// It has to ask first.
    New,
    Asked,
    /// With the last message that its program hasn't answered yet.
    Told(Option<Serial>),
}

#[derive(Clone, Copy, PartialEq)]
struct About {
    level: Level,
    keyboard: KeyboardInteractivity,
    /// The size it asked for. 0 is as wide or tall as fits.
    wants: (i32, i32),
    /// The same, with the size it really has now: a program can be late, or do something else.
    panel: Panel,
}

impl Layer {
    pub(super) fn new(surface: LayerSurface) -> Self {
        let about = About::of(&surface);
        Self { surface, about, place: Place { x: 0, y: 0, width: 1, height: 1 }, size: Size::New }
    }

    pub fn surface(&self) -> &WlSurface {
        self.surface.wl_surface()
    }

    pub(super) fn level(&self) -> Level {
        self.about.level
    }

    pub(super) fn is_drawn(&self) -> bool {
        self.about.panel.drawn
    }

    pub(super) fn panel(&self) -> Panel {
        self.about.panel
    }

    /// It takes the keyboard by itself, like a launcher. Behind the windows, nothing may do that.
    pub(super) fn takes_keyboard(&self) -> bool {
        let in_front = matches!(self.level(), Level::Top | Level::Overlay);
        self.is_drawn() && in_front && self.about.keyboard == KeyboardInteractivity::Exclusive
    }

    /// It gets the keyboard when you click it.
    pub(super) fn wants_keyboard(&self) -> bool {
        self.is_drawn() && self.about.keyboard != KeyboardInteractivity::None
    }

    /// Its program drew something, or took it away. Without a picture, a new one asks how big it may be.
    pub(super) fn learn(&mut self) {
        let before = mem::replace(&mut self.about, About::of(&self.surface));
        self.size = match (before.panel.drawn, self.is_drawn(), self.size) {
            // Away is like new: it has to ask again.
            (true, false, _) => Size::New,
            (false, false, Size::New) => Size::Asked,
            (.., size) => size,
        };
    }

    /// Tell its program how big it should be. If it hasn't answered yet it hears the newest size later, not every one in between.
    pub(super) fn tell(&mut self) {
        let size = |wants: i32, place: i32| if wants == 0 { place } else { wants };
        let (width, height) = (size(self.about.wants.0, self.place.width), size(self.about.wants.1, self.place.height));
        self.surface.with_pending_state(|state| state.size = Some((width, height).into()));
        match self.size {
            Size::New | Size::Told(Some(_)) => {}
            Size::Asked => {
                self.surface.send_configure();
                self.size = Size::Told(None);
            }
            Size::Told(None) => self.size = Size::Told(self.surface.send_pending_configure()),
        }
    }

    pub(super) fn answered(&mut self, message: Serial) {
        if self.size == Size::Told(Some(message)) {
            self.size = Size::Told(None);
        }
    }

    /// Where its picture goes. Where we decide the size, the last picture is stretched along until it has drawn a new one.
    pub fn fit(&self) -> Fit {
        let Place { width, height, .. } = self.place;
        let drawn = drawn_size(self.surface()).unwrap_or((width, height));
        let drawn_for = |wants: i32, place: i32, drawn: i32| if wants == 0 { drawn } else { place };
        let (wide, tall) = self.about.wants;
        Fit::new(self.place, (drawn_for(wide, width, drawn.0), drawn_for(tall, height, drawn.1)), drawn)
    }
}

impl About {
    fn of(surface: &LayerSurface) -> Self {
        let said =
            with_states(surface.wl_surface(), |states| *states.cached_state.get::<LayerSurfaceCachedState>().current());
        let on = |edge| said.anchor.contains(edge);
        let edges = Edges {
            left: on(Anchor::LEFT),
            right: on(Anchor::RIGHT),
            top: on(Anchor::TOP),
            bottom: on(Anchor::BOTTOM),
        };
        let wants = limited(said.size);
        let margin = |wants: i32| limited((wants, 0)).0;
        let drawn = drawn_size(surface.wl_surface());
        let size = |wants: i32, drawn: Option<i32>| if wants == 0 { 0 } else { drawn.unwrap_or(wants) };
        let panel = Panel {
            edges,
            size: (size(wants.0, drawn.map(|drawn| drawn.0)), size(wants.1, drawn.map(|drawn| drawn.1))),
            margin: Margin {
                left: margin(said.margin.left),
                right: margin(said.margin.right),
                top: margin(said.margin.top),
                bottom: margin(said.margin.bottom),
            },
            keeps: match said.exclusive_zone {
                ExclusiveZone::Exclusive(pixels) => Keeps::Room(margin(pixels.try_into().unwrap_or(i32::MAX))),
                ExclusiveZone::Neutral => Keeps::Nothing,
                ExclusiveZone::DontCare => Keeps::NothingAndIgnoresOthers,
            },
            drawn: drawn.is_some(),
        };
        Self { level: said.layer, keyboard: said.keyboard_interactivity, wants, panel }
    }
}
