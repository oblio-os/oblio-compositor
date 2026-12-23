use oblio_world::Drawn;
use smithay::{
    desktop::utils::bbox_from_surface_tree,
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Rectangle},
    wayland::{
        compositor::with_states,
        shell::xdg::{SurfaceCachedState, ToplevelSurface, XdgToplevelSurfaceData, XdgToplevelSurfaceRoleAttributes},
    },
};

use super::agreement::Agreement;
use crate::wayland::{drawn_size, limited};

/// An app's window: what it said, and what it drew.
pub struct AppWindow {
    pub id: u64,
    pub toplevel: ToplevelSurface,
    pub agreement: Agreement,
    /// The app asked for something, and waits for an answer. Also when nothing changes.
    pub wants_answer: bool,
}

impl AppWindow {
    pub fn new(id: u64, toplevel: ToplevelSurface) -> Self {
        Self { id, toplevel, agreement: Agreement::default(), wants_answer: false }
    }

    pub fn surface(&self) -> &WlSurface {
        self.toplevel.wl_surface()
    }

    /// What the app drew, if there's anything to see yet.
    pub fn drawn(&self) -> Option<Drawn> {
        drawn_size(self.surface())?;
        Some(Drawn { deal: self.agreement.now(), size: limited(self.geometry().size) })
    }

    /// Which part of the app's picture is the window. Some apps draw their title bar or a shadow outside of it, and say so.
    pub fn geometry(&self) -> Rectangle<i32, Logical> {
        let picture = bbox_from_surface_tree(self.surface(), (0, 0));
        let said = self.said().geometry.map(|part| Rectangle::new(limited(part.loc).into(), limited(part.size).into()));
        // There's never more of a window than what the app drew.
        said.and_then(|part| part.intersection(picture)).filter(|part| !part.is_empty()).unwrap_or(picture)
    }

    /// The smallest size the app can still use.
    pub fn needs(&self) -> (i32, i32) {
        let (width, height) = limited(self.said().min_size);
        (width.max(0), height.max(0))
    }

    /// You can't resize it. Then the smallest size the app can use is also the biggest.
    pub fn has_fixed_size(&self) -> bool {
        let said = self.said();
        said.min_size.w > 0 && said.min_size.h > 0 && said.min_size == said.max_size
    }

    /// A dialog, or something small like it. How big those are, their app knows best.
    pub fn knows_its_size(&self) -> bool {
        self.toplevel.parent().is_some() || self.has_fixed_size()
    }

    /// What the app said about its window with its last picture.
    fn said(&self) -> SurfaceCachedState {
        with_states(self.surface(), |states| *states.cached_state.get::<SurfaceCachedState>().current())
    }

    /// The name of its app.
    pub fn app(&self) -> String {
        self.about(|about| about.app_id.clone())
    }

    pub fn title(&self) -> String {
        self.about(|about| about.title.clone())
    }

    fn about(&self, what: impl Fn(&XdgToplevelSurfaceRoleAttributes) -> Option<String>) -> String {
        with_states(self.surface(), |states| {
            let about = states.data_map.get::<XdgToplevelSurfaceData>()?.lock().ok()?;
            what(&about)
        })
        .unwrap_or_default()
    }
}
