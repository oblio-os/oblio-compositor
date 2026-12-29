// What we tell apps about the screen.

use smithay::{
    delegate_output,
    output::{Mode, Output, PhysicalProperties, Subpixel},
    reexports::wayland_server::{DisplayHandle, protocol::wl_surface::WlSurface},
    utils::{Physical, Size},
    wayland::{
        compositor::{SurfaceData, TraversalAction, with_surface_tree_downward},
        output::{OutputHandler, OutputManagerState},
    },
};

use super::Wayland;
use crate::app::Oblio;

pub(super) fn new(display: &DisplayHandle) -> Output {
    let about = PhysicalProperties {
        size: (0, 0).into(),
        subpixel: Subpixel::Unknown,
        make: "Oblio".into(),
        model: "window".into(),
    };
    let output = Output::new("window".into(), about);
    output.create_global::<Oblio>(display);
    // Bars ask for the screen's name and size in another way.
    OutputManagerState::new_with_xdg_output::<Oblio>(display);
    output
}

impl Wayland {
    /// Apps only hear of it when it's a new size.
    pub fn tell_screen(&self, size: Size<i32, Physical>, refresh: i32) {
        let mode = Mode { size, refresh };
        let old = self.output.current_mode();
        if old != Some(mode) {
            self.output.change_current_state(Some(mode), None, None, Some((0, 0).into()));
            // A window has only one size, not a list to choose from like a real screen.
            old.into_iter().for_each(|old| self.output.delete_mode(old));
        }
    }

    /// Do you see this, with everything on it? Its app only hears it when that changes. From the screen it's on, an app can know how fast that
    /// is, and how big things should be.
    pub fn tell_its_screen(&self, surface: &WlSurface, is_on: bool) {
        let tell = |surface: &WlSurface| if is_on { self.output.enter(surface) } else { self.output.leave(surface) };
        let all = |_: &WlSurface, _: &SurfaceData, (): &()| TraversalAction::DoChildren(());
        with_surface_tree_downward(surface, (), all, |surface, _, ()| tell(surface), |_, _, ()| true);
    }
}

impl OutputHandler for Oblio {}
delegate_output!(Oblio);
