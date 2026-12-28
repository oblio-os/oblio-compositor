use std::{cell::RefCell, rc::Rc};

use smithay::{
    backend::{input::InputEvent, libinput::LibinputInputBackend},
    reexports::input::Device,
};

/// The touchpads of the computer. In a window there are none: those belong to the desktop around us.
#[derive(Clone, Default)]
pub struct Touchpads(Rc<RefCell<Known>>);

#[derive(Default)]
struct Known {
    all: Vec<Device>,
    tap_to_click: bool,
}

impl Touchpads {
    /// One can come and go: you plug it in, or you were in a text terminal. A new one gets what you chose too.
    pub(super) fn hear(&self, event: &InputEvent<LibinputInputBackend>) {
        let mut known = self.0.borrow_mut();
        match event {
            // Only something that can tell fingers apart is a touchpad.
            InputEvent::DeviceAdded { device } if device.config_tap_finger_count() > 0 => {
                known.all.push(device.clone());
                known.tell();
            }
            InputEvent::DeviceRemoved { device } => known.all.retain(|other| other != device),
            _ => {}
        }
    }

    pub fn set_tap_to_click(&self, on: bool) {
        let mut known = self.0.borrow_mut();
        known.tap_to_click = on;
        known.tell();
    }
}

impl Known {
    fn tell(&mut self) {
        for touchpad in &mut self.all {
            if let Err(error) = touchpad.config_tap_set_enabled(self.tap_to_click) {
                oblio_say::say!("can't change tapping on {}: {error:?}", touchpad.name());
            }
        }
    }
}
