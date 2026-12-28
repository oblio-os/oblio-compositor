// Copy and paste.

use smithay::{
    delegate_data_device,
    wayland::selection::{
        SelectionHandler,
        data_device::{ClientDndGrabHandler, DataDeviceHandler, DataDeviceState, ServerDndGrabHandler},
    },
};

use crate::app::Oblio;

impl SelectionHandler for Oblio {
    type SelectionUserData = ();
}
impl DataDeviceHandler for Oblio {
    fn data_device_state(&self) -> &DataDeviceState {
        &self.wayland.clipboard
    }
}
impl ClientDndGrabHandler for Oblio {}
impl ServerDndGrabHandler for Oblio {}
delegate_data_device!(Oblio);
