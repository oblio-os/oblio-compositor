use std::time::Instant;

use oblio_world::Edges;
use smithay::{
    input::pointer::CursorImageStatus,
    reexports::wayland_server::{Resource, protocol::wl_surface::WlSurface},
    utils::{Logical, Point},
    wayland::seat::WaylandFocus,
};

use super::cursors::Cursors;
use crate::settings::CursorSettings;
use crate::title_bar::Button;

/// Which part of an app is somewhere (a surface), and where that starts.
pub type Part = Option<(WlSurface, Point<f64, Logical>)>;

/// The mouse: where it is, what it's on, and how it looks. What you hold with it, the world knows.
pub struct Mouse {
    pub(super) at: Point<f64, Logical>,
    pub(super) over: Over,
    /// What we said last about where it is, and what's there.
    pub(super) told: Option<(Point<f64, Logical>, Part)>,
    /// The button on a title bar that you pressed. It does its thing when you let go.
    pub(super) pressed: Option<(u64, Button)>,
    /// The part of an app that you pressed, until you let go.
    pub(super) pressed_in: Part,
    /// The buttons that are down.
    pub(super) down: Vec<u32>,
    /// The cursor that the app under it asked for.
    pub(super) app_cursor: CursorImageStatus,
    /// The cursors from the theme you chose.
    pub(super) cursors: Cursors,
    /// When a cursor that moves, like the one for waiting, looks different.
    pub(super) next_look: Option<Instant>,
    /// When and where you last pressed an empty part of a title bar.
    pub(super) last_press: Option<(u32, Point<f64, Logical>)>,
}

/// What a click would be for: a part of a window that's ours, or something else, like an app.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Over {
    Edge(u64, Edges),
    /// A title bar, and the button there.
    Bar(u64, Option<Button>),
    #[default]
    Else,
}

impl Mouse {
    pub fn new() -> Self {
        Self {
            at: Point::default(),
            over: Over::Else,
            told: None,
            pressed: None,
            pressed_in: None,
            down: Vec::new(),
            app_cursor: CursorImageStatus::default_named(),
            cursors: Cursors::new(CursorSettings::default()),
            next_look: None,
            last_press: None,
        }
    }

    pub fn at(&self) -> Point<f64, Logical> {
        self.at
    }

    /// No button is down.
    pub fn is_free(&self) -> bool {
        self.down.is_empty()
    }

    /// Who hears of the mouse while a menu is open: what's under it. When that's another app, or nothing, it's still what you pressed, until
    /// you let go. Without a menu, Smithay takes care of that itself.
    pub fn heard_by(&self, under: Part) -> Part {
        let Some((pressed, _)) = self.pressed_in.as_ref().filter(|_| !self.is_free()) else { return under };
        under.filter(|(part, _)| part.same_client_as(&pressed.id())).or_else(|| self.pressed_in.clone())
    }

    /// The button on a title bar that you pressed, and its window.
    pub fn pressed(&self) -> Option<(u64, Button)> {
        self.pressed
    }
}
