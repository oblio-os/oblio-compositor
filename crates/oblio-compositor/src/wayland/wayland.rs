use std::error::Error;

use smithay::{
    input::{SeatState, keyboard::KeyboardHandle, pointer::PointerHandle},
    output::Output,
    reexports::wayland_server::DisplayHandle,
    wayland::{
        compositor::CompositorState, selection::data_device::DataDeviceState, shell::xdg::XdgShellState, shm::ShmState,
    },
};

use super::output;
use crate::app::Oblio;

/// One entry for each thing apps can ask us about.
pub struct Wayland {
    pub(super) display: DisplayHandle,
    pub(super) compositor: CompositorState,
    pub(super) shell: XdgShellState,
    pub(super) shm: ShmState,
    pub(super) seats: SeatState<Oblio>,
    pub(super) clipboard: DataDeviceState,
    pub keyboard: KeyboardHandle<Oblio>,
    pub pointer: PointerHandle<Oblio>,
    pub output: Output,
}

impl Wayland {
    pub fn new(display: &DisplayHandle) -> Result<Self, Box<dyn Error>> {
        let mut seats = SeatState::new();
        let mut seat = seats.new_wl_seat(display, "oblio");
        // A held key repeats after 400 ms, 25 times a second.
        let keyboard = seat.add_keyboard(Default::default(), 400, 25)?;
        let pointer = seat.add_pointer();

        Ok(Self {
            display: display.clone(),
            compositor: CompositorState::new::<Oblio>(display),
            shell: XdgShellState::new::<Oblio>(display),
            shm: ShmState::new::<Oblio>(display, []),
            seats,
            clipboard: DataDeviceState::new::<Oblio>(display),
            keyboard,
            pointer,
            output: output::new(display),
        })
    }
}
