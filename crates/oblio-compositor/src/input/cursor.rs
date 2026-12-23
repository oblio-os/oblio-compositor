use oblio_world::{Edges, Fit};
use smithay::{
    input::pointer::{CursorIcon, CursorImageStatus, CursorImageSurfaceData},
    utils::{IsAlive, Logical, Point},
    wayland::compositor::with_states,
};

use super::Drag;
use crate::{app::Oblio, screen::Picture};

impl Oblio {
    /// How the pointer looks now. What you're doing with a window comes first, then what the app under it asks for.
    pub fn cursor(&self) -> CursorImageStatus {
        match (&self.drag, &self.edge, &self.app_cursor) {
            (Some(Drag::Move { .. }), ..) => CursorImageStatus::Named(CursorIcon::Grabbing),
            (Some(Drag::Resize { edges, .. }), ..) | (None, Some((_, edges)), _) => {
                CursorImageStatus::Named(arrow(*edges))
            }
            (.., CursorImageStatus::Surface(surface)) if !surface.alive() => CursorImageStatus::default_named(),
            (.., asked) => asked.clone(),
        }
    }

    /// Some apps draw the pointer themselves. Then it's one more picture, on top of everything.
    pub fn cursor_picture(&self) -> Option<Picture> {
        let CursorImageStatus::Surface(surface) = self.cursor() else { return None };
        // The spot in the picture that points, like the tip of the arrow.
        let tip: Point<i32, Logical> = with_states(&surface, |states| {
            let about = states.data_map.get::<CursorImageSurfaceData>();
            about.and_then(|about| about.lock().ok()).map(|about| about.hotspot).unwrap_or_default()
        });
        let fit = Fit::exact(self.mouse.to_i32_round().into());
        Some(Picture { surface, skip: tip, fit, border: None, bar: None })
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
