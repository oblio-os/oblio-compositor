use std::time::Instant;

use oblio_settings::CursorSettings;
use oblio_world::{Edges, Grip};
use smithay::{
    input::pointer::{CursorIcon, CursorImageStatus, CursorImageSurfaceData},
    utils::{IsAlive, Logical, Point},
    wayland::compositor::with_states,
};

use super::{Mouse, Over, cursors::Cursors};
use crate::screen::Cursor;

impl Mouse {
    pub fn use_theme(&mut self, theme: CursorSettings) {
        self.cursors = Cursors::new(theme);
    }

    /// Some apps draw the cursor themselves. This is how they know which one, when they start.
    pub fn theme_for_apps(&self) -> [(&'static str, String); 2] {
        self.cursors.for_apps()
    }

    /// The app under it asked for this one.
    pub fn app_wants(&mut self, cursor: CursorImageStatus) {
        self.app_cursor = cursor;
    }

    /// Which cursor it should be now. What you're doing with a window comes first, then what the app under it asks for.
    pub fn status(&self, holding: Option<&Grip>) -> CursorImageStatus {
        match (holding, &self.over, &self.app_cursor) {
            (Some(Grip::Window { .. }), ..) => CursorImageStatus::Named(CursorIcon::Grabbing),
            (Some(Grip::Edges { edges, .. }), ..) | (None, Over::Edge(_, edges), _) => {
                CursorImageStatus::Named(arrow(*edges))
            }
            (.., CursorImageStatus::Surface(surface)) if !surface.alive() => CursorImageStatus::default_named(),
            (.., asked) => asked.clone(),
        }
    }

    /// The cursor as we draw it, with its tip exactly where the mouse is.
    pub fn cursor(&mut self, holding: Option<&Grip>) -> Cursor {
        let at = self.at.to_i32_round();
        self.next_look = None;
        match self.status(holding) {
            CursorImageStatus::Hidden => Cursor::Hidden,
            CursorImageStatus::Named(icon) => match self.cursors.image(icon) {
                Some((image, lasts)) => {
                    self.next_look = lasts.map(|lasts| Instant::now() + lasts);
                    Cursor::Theme { picture: image.picture, corner: at - image.tip }
                }
                None => Cursor::NoTheme(icon),
            },
            CursorImageStatus::Surface(surface) => {
                let tip: Point<i32, Logical> = with_states(&surface, |states| {
                    let about = states.data_map.get::<CursorImageSurfaceData>();
                    about.and_then(|about| about.lock().ok()).map(|about| about.hotspot).unwrap_or_default()
                });
                Cursor::App { surface, corner: at - tip }
            }
        }
    }

    /// When a cursor that moves looks different.
    pub fn next_look(&self) -> Option<Instant> {
        self.next_look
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
