// What we tell apps about the screen.

use smithay::{
    delegate_output,
    output::{Mode, Output, PhysicalProperties, Subpixel},
    reexports::wayland_server::DisplayHandle,
    utils::{Logical, Physical, Size},
    wayland::output::OutputHandler,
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
    output
}

impl Wayland {
    pub fn screen_size(&self) -> Size<i32, Logical> {
        self.output.current_mode().map(|mode| mode.size.to_logical(1)).unwrap_or_default()
    }

    pub fn set_screen_size(&self, size: Size<i32, Physical>) {
        let mode = Mode { size, refresh: 60_000 };
        self.output.change_current_state(Some(mode), None, None, Some((0, 0).into()));
    }
}

impl OutputHandler for Oblio {}
delegate_output!(Oblio);
