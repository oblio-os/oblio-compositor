use std::time::Instant;

use oblio_world::{Edges, Grip};
use smithay::{
    input::pointer::{CursorIcon, CursorImageStatus, CursorImageSurfaceData},
    utils::{IsAlive, Logical, Point},
    wayland::compositor::with_states,
};

use super::{Held, Over};
use crate::{app::Oblio, screen::Cursor};

impl Oblio {
    /// Which cursor it should be now. What you're doing with a window comes first, then what the app under it asks for.
    pub fn cursor_status(&self) -> CursorImageStatus {
        match (&self.mouse.held, &self.mouse.over, &self.mouse.app_cursor) {
            (Some(Held::Window(Grip::Window { .. })), ..) => CursorImageStatus::Named(CursorIcon::Grabbing),
            (Some(Held::Window(Grip::Edges { edges, .. })), ..) | (None, Over::Edge(_, edges), _) => {
                CursorImageStatus::Named(arrow(*edges))
            }
            (.., CursorImageStatus::Surface(surface)) if !surface.alive() => CursorImageStatus::default_named(),
            (.., asked) => asked.clone(),
        }
    }

    /// The cursor as we draw it, with its tip exactly where the mouse is.
    pub fn cursor(&mut self) -> Cursor {
        let mouse = self.mouse.at.to_i32_round();
        self.mouse.next_look = None;
        match self.cursor_status() {
            CursorImageStatus::Hidden => Cursor::Hidden,
            CursorImageStatus::Named(icon) => match self.mouse.cursors.image(icon) {
                Some((image, lasts)) => {
                    self.mouse.next_look = lasts.map(|lasts| Instant::now() + lasts);
                    Cursor::Theme { picture: image.picture, corner: mouse - image.tip }
                }
                None => Cursor::NoTheme(icon),
            },
            CursorImageStatus::Surface(surface) => {
                let tip: Point<i32, Logical> = with_states(&surface, |states| {
                    let about = states.data_map.get::<CursorImageSurfaceData>();
                    about.and_then(|about| about.lock().ok()).map(|about| about.hotspot).unwrap_or_default()
                });
                Cursor::App { surface, corner: mouse - tip }
            }
        }
    }
}

/// The arrow with two heads, in the direction you can pull.
fn arrow(edges: Edges) -> CursorIcon {
    match edges {
        Edges { left: true, top: true, .. } | Edges { right: true, bottom: true, .. } => CursorIcon::NwseResize,
        Edges { right: true, top: true, .. } | Edges { left: true, bottom: true, .. } => CursorIcon::NeswResize,
        Edges { left: true, .. } | Edges { right: true, .. } => CursorIcon::EwResize,
        _ => CursorIcon::NsResize,
    }
}
