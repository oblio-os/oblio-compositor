use std::error::Error;

use smithay::{
    input::{Seat, SeatState, keyboard::KeyboardHandle, pointer::PointerHandle},
    output::Output,
    reexports::{
        calloop::LoopHandle,
        wayland_protocols_misc::server_decoration::server::org_kde_kwin_server_decoration_manager::Mode as DefaultMode,
        wayland_server::{DisplayHandle, Resource},
    },
    wayland::{
        compositor::CompositorState,
        cursor_shape::CursorShapeManagerState,
        pointer_gestures::PointerGesturesState,
        selection::{data_device::DataDeviceState, primary_selection::PrimarySelectionState},
        shell::{
            kde::decoration::KdeDecorationState,
            wlr_layer::WlrLayerShellState,
            xdg::{XdgShellState, decoration::XdgDecorationState},
        },
        shm::ShmState,
        viewporter::ViewporterState,
    },
};

use super::{ClientState, card::CardPictures, output};
use crate::{
    app::Oblio,
    input::{REPEAT_DELAY, REPEAT_RATE},
    shell::OblioShellV1,
};

/// One entry for each thing apps can ask us about.
pub struct Wayland {
    pub display: DisplayHandle,
    /// For what we have to wait for because of an app.
    pub events: LoopHandle<'static, Oblio>,
    pub(super) compositor: CompositorState,
    pub(super) shell: XdgShellState,
    pub(super) layers: WlrLayerShellState,
    pub(super) shm: ShmState,
    pub card_pictures: CardPictures,
    pub(super) seats: SeatState<Oblio>,
    pub(super) seat: Seat<Oblio>,
    /// The two texts that apps can paste.
    pub(super) copied: DataDeviceState,
    pub(super) selected: PrimarySelectionState,
    pub(super) frames: KdeDecorationState,
    pub keyboard: KeyboardHandle<Oblio>,
    pub pointer: PointerHandle<Oblio>,
    pub output: Output,
}

impl Wayland {
    pub fn new(display: &DisplayHandle, events: LoopHandle<'static, Oblio>) -> Result<Self, Box<dyn Error>> {
        let mut seats = SeatState::new();
        let mut seat = seats.new_wl_seat(display, "oblio");
        let keyboard = seat.add_keyboard(Default::default(), REPEAT_DELAY, REPEAT_RATE)?;
        let pointer = seat.add_pointer();

        CursorShapeManagerState::new::<Oblio>(display);
        XdgDecorationState::new::<Oblio>(display);
        PointerGesturesState::new::<Oblio>(display);
        ViewporterState::new::<Oblio>(display);
        display.create_global::<Oblio, OblioShellV1, _>(OblioShellV1::interface().version, ());

        Ok(Self {
            display: display.clone(),
            events,
            compositor: CompositorState::new::<Oblio>(display),
            shell: XdgShellState::new::<Oblio>(display),
            // Bars, the background, and what's over everything. An app could make a false password box with it.
            layers: WlrLayerShellState::new_with_filter::<Oblio, _>(display, ClientState::is_the_shell),
            shm: ShmState::new::<Oblio>(display, []),
            card_pictures: CardPictures::new(),
            seats,
            seat,
            copied: DataDeviceState::new::<Oblio>(display),
            selected: PrimarySelectionState::new::<Oblio>(display),
            frames: KdeDecorationState::new::<Oblio>(display, DefaultMode::Server),
            keyboard,
            pointer,
            output: output::new(display),
        })
    }
}
