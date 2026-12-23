use std::error::Error;

use smithay::{
    input::{SeatState, keyboard::KeyboardHandle, pointer::PointerHandle},
    output::Output,
    reexports::{
        wayland_protocols_misc::server_decoration::server::org_kde_kwin_server_decoration_manager::Mode as DefaultMode,
        wayland_server::DisplayHandle,
    },
    wayland::{
        compositor::CompositorState,
        cursor_shape::CursorShapeManagerState,
        selection::data_device::DataDeviceState,
        shell::{
            kde::decoration::KdeDecorationState,
            wlr_layer::WlrLayerShellState,
            xdg::{XdgShellState, decoration::XdgDecorationState},
        },
        shm::ShmState,
    },
};

use super::output;
use crate::app::Oblio;

/// One entry for each thing apps can ask us about.
pub struct Wayland {
    pub(super) display: DisplayHandle,
    pub(super) compositor: CompositorState,
    pub(super) shell: XdgShellState,
    pub(super) layers: WlrLayerShellState,
    pub(super) shm: ShmState,
    pub(super) seats: SeatState<Oblio>,
    pub(super) clipboard: DataDeviceState,
    pub(super) frames: KdeDecorationState,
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

        CursorShapeManagerState::new::<Oblio>(display);
        XdgDecorationState::new::<Oblio>(display);

        Ok(Self {
            display: display.clone(),
            compositor: CompositorState::new::<Oblio>(display),
            shell: XdgShellState::new::<Oblio>(display),
            layers: WlrLayerShellState::new::<Oblio>(display),
            shm: ShmState::new::<Oblio>(display, []),
            seats,
            clipboard: DataDeviceState::new::<Oblio>(display),
            frames: KdeDecorationState::new::<Oblio>(display, DefaultMode::Server),
            keyboard,
            pointer,
            output: output::new(display),
        })
    }
}
