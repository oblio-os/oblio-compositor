// What we tell apps about the screen.

use smithay::{
    delegate_output,
    output::{Mode, Output, PhysicalProperties, Subpixel},
    reexports::wayland_server::DisplayHandle,
    utils::{Physical, Size},
    wayland::output::{OutputHandler, OutputManagerState},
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
    pub fn tell_screen_size(&self, size: Size<i32, Physical>) {
        let mode = Mode { size, refresh: 60_000 };
        if self.output.current_mode() != Some(mode) {
            self.output.change_current_state(Some(mode), None, None, Some((0, 0).into()));
        }
    }
}

impl OutputHandler for Oblio {}
delegate_output!(Oblio);
