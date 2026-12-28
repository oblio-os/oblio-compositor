use oblio_world::{Deal, Drawn};
use smithay::{
    desktop::utils::bbox_from_surface_tree,
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Rectangle},
    wayland::{
        compositor::{BufferAssignment, SurfaceAttributes, with_states},
        shell::xdg::{SurfaceCachedState, ToplevelSurface, XdgToplevelSurfaceData, XdgToplevelSurfaceRoleAttributes},
    },
};

use super::agreement::Agreement;
use crate::surface::{drawn_size, limited};

/// An app's window: what it said, and what it drew.
pub struct AppWindow {
    pub(super) id: u64,
    pub(super) toplevel: ToplevelSurface,
    pub(super) agreement: Agreement,
    /// The app asked for something, and waits for an answer. Also when nothing changes.
    pub(super) wants_answer: bool,
}

impl AppWindow {
    pub(super) fn new(id: u64, toplevel: ToplevelSurface) -> Self {
        Self { id, toplevel, agreement: Agreement::default(), wants_answer: false }
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    /// The app has said what kind of window it is, and it heard what it should look like.
    pub fn is_open(&self) -> bool {
        self.toplevel.is_initial_configure_sent()
    }

    /// Only a question: the app closes the window itself, maybe after asking you to save something.
    pub fn ask_to_close(&self) {
        self.toplevel.send_close();
    }

    pub fn surface(&self) -> &WlSurface {
        self.toplevel.wl_surface()
    }

    /// What the app drew, if there's anything to see yet.
    pub fn drawn(&self) -> Option<Drawn> {
        drawn_size(self.surface())?;
        Some(Drawn { deal: self.agreement.now(), size: limited(self.geometry().size) })
    }

    /// There's a new picture that nobody has seen yet. Returns what it's for, if that's something new. Without anything to see, there's
    /// nothing to wait for either.
    pub(super) fn picture_comes(&mut self) -> Option<Deal> {
        let deal = self.agreement.picture_comes();
        let new = with_states(self.surface(), |states| {
            let mut said = states.cached_state.get::<SurfaceAttributes>();
            said.pending().buffer.as_ref().map(|buffer| matches!(buffer, BufferAssignment::NewBuffer(_)))
        });
        deal.filter(|_| new.unwrap_or(drawn_size(self.surface()).is_some()))
    }

    /// How many pictures may still have to wait.
    #[cfg(test)]
    pub fn on_their_way(&self) -> usize {
        self.agreement.on_their_way()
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
    pub(super) fn knows_its_size(&self) -> bool {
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
