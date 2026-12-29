// Copy and paste. Apps keep two texts with us: what you copied, and what's selected, which some paste with Shift+Insert.
//
// The middle button pastes nothing. We can't just leave out what's selected for that: without it, Firefox pastes what you copied instead.

use smithay::{
    delegate_data_device, delegate_primary_selection,
    reexports::wayland_server::Client,
    wayland::selection::{
        SelectionHandler,
        data_device::{
            ClientDndGrabHandler, DataDeviceHandler, DataDeviceState, ServerDndGrabHandler, set_data_device_focus,
        },
        primary_selection::{
            PrimarySelectionHandler, PrimarySelectionState, clear_primary_selection, set_primary_focus,
        },
    },
};

use super::Wayland;
use crate::app::Oblio;

impl Wayland {
    /// Only this app may see what you copied or selected, and change it.
    pub(super) fn lets_paste(&self, app: Option<Client>) {
        set_data_device_focus(&self.display, &self.seat, app.clone());
        set_primary_focus(&self.display, &self.seat, app);
    }

    /// Nothing is selected any more, also for the app that you selected it in. What you copied stays.
    pub fn forget_selected(&self) {
        clear_primary_selection(&self.display, &self.seat);
    }
}

impl SelectionHandler for Oblio {
    type SelectionUserData = ();
}
impl DataDeviceHandler for Oblio {
    fn data_device_state(&self) -> &DataDeviceState {
        &self.wayland.copied
    }
}
impl PrimarySelectionHandler for Oblio {
    fn primary_selection_state(&self) -> &PrimarySelectionState {
        &self.wayland.selected
    }
}
impl ClientDndGrabHandler for Oblio {}
impl ServerDndGrabHandler for Oblio {}
delegate_data_device!(Oblio);
delegate_primary_selection!(Oblio);
