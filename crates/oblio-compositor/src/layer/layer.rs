use std::mem;

use oblio_world::{Edges, Fit, Keeps, Margin, Panel, Place};
use smithay::{
    backend::renderer::utils::with_renderer_surface_state,
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::Serial,
    wayland::{
        compositor::with_states,
        shell::wlr_layer::{
            Anchor, ExclusiveZone, KeyboardInteractivity, Layer as Level, LayerSurface, LayerSurfaceCachedState,
        },
    },
};

/// One thing on a layer.
pub struct Layer {
    surface: LayerSurface,
    /// What its program said about it, with its last picture.
    about: About,
    pub place: Place,
    /// Has its program heard how big it is? It waits for that before it draws.
    told: bool,
    /// The last message about that, until its program has answered it.
    unanswered: Option<Serial>,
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
    pub fn new(surface: LayerSurface) -> Self {
        let about = About::of(&surface);
        Self { surface, about, place: Place { x: 0, y: 0, width: 1, height: 1 }, told: false, unanswered: None }
    }

    pub fn surface(&self) -> &WlSurface {
        self.surface.wl_surface()
    }

    pub fn level(&self) -> Level {
        self.about.level
    }

    pub fn is_drawn(&self) -> bool {
        self.about.panel.drawn
    }

    pub fn panel(&self) -> Panel {
        self.about.panel
    }

    /// It takes the keyboard by itself, like a launcher. Behind the windows, nothing may do that.
    pub fn takes_keyboard(&self) -> bool {
        let in_front = matches!(self.level(), Level::Top | Level::Overlay);
        self.is_drawn() && in_front && self.about.keyboard == KeyboardInteractivity::Exclusive
    }

    /// It gets the keyboard when you click it.
    pub fn wants_keyboard(&self) -> bool {
        self.is_drawn() && self.about.keyboard != KeyboardInteractivity::None
    }

    /// Its program drew something, or took it away. Returns whether anything about it is different now.
    pub fn learn(&mut self) -> bool {
        let before = mem::replace(&mut self.about, About::of(&self.surface));
        // Away is like new: it has to ask again.
        if before.panel.drawn && !self.is_drawn() {
            (self.told, self.unanswered) = (false, None);
        }
        self.about != before
    }

    pub fn is_told(&self) -> bool {
        self.told
    }

    /// Tell its program how big it should be. If it hasn't answered yet it hears the newest size later, not every one in between.
    pub fn tell_size(&mut self) {
        let size = |wants: i32, place: i32| if wants == 0 { place } else { wants };
        let (width, height) = (size(self.about.wants.0, self.place.width), size(self.about.wants.1, self.place.height));
        self.surface.with_pending_state(|state| state.size = Some((width, height).into()));
        if !self.told {
            self.told = true;
            self.surface.send_configure();
        } else if self.unanswered.is_none() {
            self.unanswered = self.surface.send_pending_configure();
        }
    }

    pub fn answered(&mut self, message: Serial) {
        self.unanswered = self.unanswered.filter(|asked| *asked != message);
    }

    /// Where its picture goes. Where we decide the size, the last picture is stretched along until it has drawn a new one.
    pub fn fit(&self) -> Fit {
        let Place { x, y, width, height } = self.place;
        let stretch =
            |ours: bool, now: i32, drawn: i32| if ours { f64::from(now) / f64::from(drawn.max(1)) } else { 1.0 };
        let size = drawn_size(self.surface()).unwrap_or((width, height));
        let (wide, tall) = (self.about.wants.0 == 0, self.about.wants.1 == 0);
        Fit { stretch: (stretch(wide, width, size.0), stretch(tall, height, size.1)), ..Fit::exact((x, y)) }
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
        let wants: (i32, i32) = said.size.into();
        let drawn = drawn_size(surface.wl_surface());
        let size = |wants: i32, drawn: Option<i32>| if wants == 0 { 0 } else { drawn.unwrap_or(wants) };
        let panel = Panel {
            edges,
            size: (size(wants.0, drawn.map(|drawn| drawn.0)), size(wants.1, drawn.map(|drawn| drawn.1))),
            margin: Margin {
                left: said.margin.left,
                right: said.margin.right,
                top: said.margin.top,
                bottom: said.margin.bottom,
            },
            keeps: match said.exclusive_zone {
                ExclusiveZone::Exclusive(pixels) => Keeps::Room(pixels.min(i32::from(i16::MAX) as u32) as i32),
                ExclusiveZone::Neutral => Keeps::Nothing,
                ExclusiveZone::DontCare => Keeps::NothingAndIgnoresOthers,
            },
            drawn: drawn.is_some(),
        };
        Self { level: said.layer, keyboard: said.keyboard_interactivity, wants, panel }
    }
}

fn drawn_size(surface: &WlSurface) -> Option<(i32, i32)> {
    with_renderer_surface_state(surface, |state| state.surface_size()).flatten().map(Into::into)
}
