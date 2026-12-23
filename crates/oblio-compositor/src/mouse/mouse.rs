use std::time::Instant;

use oblio_world::Edges;
use smithay::{
    input::pointer::CursorImageStatus,
    utils::{Logical, Point},
};

use super::{Cursors, Held};
use crate::title_bar::Button;

/// The mouse: where it is, what it's on, what you hold with it, and how it looks.
pub struct Mouse {
    pub at: Point<f64, Logical>,
    pub over: Over,
    pub held: Option<Held>,
    /// The buttons that are down.
    pub down: Vec<u32>,
    /// The cursor that the app under it asked for.
    pub app_cursor: CursorImageStatus,
    /// The cursors from the theme you chose.
    pub cursors: Cursors,
    /// When a cursor that moves, like the one for waiting, looks different.
    pub next_look: Option<Instant>,
    /// When and where you last pressed an empty part of a title bar.
    last_press: Option<(u32, Point<f64, Logical>)>,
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
    pub fn new(cursors: Cursors) -> Self {
        Self {
            at: Point::default(),
            over: Over::Else,
            held: None,
            down: Vec::new(),
            app_cursor: CursorImageStatus::default_named(),
            cursors,
            next_look: None,
            last_press: None,
        }
    }

    /// Two presses within 0.4 seconds, in nearly the same spot. A third one starts over.
    pub fn is_double_click(&mut self, time: u32) -> bool {
        let double = self.last_press.take().is_some_and(|(then, there)| {
            let away = self.at - there;
            time.wrapping_sub(then) <= 400 && away.x.hypot(away.y) <= 6.0
        });
        if !double {
            self.last_press = Some((time, self.at));
        }
        double
    }
}
