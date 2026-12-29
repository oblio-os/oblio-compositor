use std::{cell::RefCell, rc::Rc};

use smithay::{
    backend::{input::InputEvent, libinput::LibinputInputBackend},
    input::keyboard::LedState,
    reexports::input::{Device, DeviceCapability},
};

/// The keyboards and touchpads of the computer, and what they should do. In a window there are none: those belong to the desktop around us.
#[derive(Clone, Default)]
pub struct Devices(Rc<RefCell<Known>>);

#[derive(Default)]
struct Known {
    all: Vec<Device>,
    wants: Wants,
}

/// The same for all of them.
#[derive(Clone, Copy, Default)]
struct Wants {
    tap_to_click: bool,
    /// Like the one of Caps Lock.
    lights: LedState,
}

impl Devices {
    /// One can come and go: you plug it in, or you were in a text terminal, where the lights are of that terminal. A new one does what the
    /// others do.
    pub(super) fn hear(&self, event: &InputEvent<LibinputInputBackend>) {
        let mut known = self.0.borrow_mut();
        match event {
            InputEvent::DeviceAdded { device } => {
                let mut device = device.clone();
                known.wants.tell_touchpad(&mut device);
                known.wants.tell_keyboard(&mut device);
                known.all.push(device);
            }
            InputEvent::DeviceRemoved { device } => known.all.retain(|other| other != device),
            _ => {}
        }
    }

    pub fn set_tap_to_click(&self, on: bool) {
        let Known { all, wants } = &mut *self.0.borrow_mut();
        wants.tap_to_click = on;
        all.iter_mut().for_each(|device| wants.tell_touchpad(device));
    }

    /// Something else is on now on the keyboard, like Caps Lock.
    pub fn set_lights(&self, lights: LedState) {
        let Known { all, wants } = &mut *self.0.borrow_mut();
        wants.lights = lights;
        all.iter_mut().for_each(|device| wants.tell_keyboard(device));
    }

    #[cfg(test)]
    pub fn lights(&self) -> LedState {
        self.0.borrow().wants.lights
    }
}

impl Wants {
    fn tell_touchpad(self, device: &mut Device) {
        // Only something that can tell fingers apart is a touchpad.
        if device.config_tap_finger_count() == 0 {
            return;
        }
        if let Err(error) = device.config_tap_set_enabled(self.tap_to_click) {
            oblio_say::say!("can't change tapping on {}: {error:?}", device.name());
        }
    }

    fn tell_keyboard(self, device: &mut Device) {
        if device.has_capability(DeviceCapability::Keyboard) {
            device.led_update(self.lights.into());
        }
    }
}
