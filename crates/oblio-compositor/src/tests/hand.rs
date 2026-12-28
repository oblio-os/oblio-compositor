// What a hand does, the way a mouse and a keyboard say it.

use smithay::backend::input::{
    AbsolutePositionEvent, ButtonState, Device, DeviceCapability, Event, InputBackend, InputEvent, KeyState,
    KeyboardKeyEvent, Keycode, PointerButtonEvent, PointerMotionAbsoluteEvent, UnusedEvent,
};

pub struct Hand;

#[derive(PartialEq, Eq, Hash)]
pub struct Something;

pub struct Key {
    time: u32,
    key: u32,
    down: bool,
}

pub struct Button {
    time: u32,
    button: u32,
    down: bool,
}

pub struct Move {
    time: u32,
    to: (f64, f64),
}

pub fn key(time: u32, key: u32, down: bool) -> InputEvent<Hand> {
    InputEvent::Keyboard { event: Key { time, key, down } }
}

pub fn button(time: u32, button: u32, down: bool) -> InputEvent<Hand> {
    InputEvent::PointerButton { event: Button { time, button, down } }
}

pub fn move_to(time: u32, to: (f64, f64)) -> InputEvent<Hand> {
    InputEvent::PointerMotionAbsolute { event: Move { time, to } }
}

impl InputBackend for Hand {
    type Device = Something;
    type KeyboardKeyEvent = Key;
    type PointerButtonEvent = Button;
    type PointerMotionAbsoluteEvent = Move;

    type PointerAxisEvent = UnusedEvent;
    type PointerMotionEvent = UnusedEvent;
    type GestureSwipeBeginEvent = UnusedEvent;
    type GestureSwipeUpdateEvent = UnusedEvent;
    type GestureSwipeEndEvent = UnusedEvent;
    type GesturePinchBeginEvent = UnusedEvent;
    type GesturePinchUpdateEvent = UnusedEvent;
    type GesturePinchEndEvent = UnusedEvent;
    type GestureHoldBeginEvent = UnusedEvent;
    type GestureHoldEndEvent = UnusedEvent;
    type TouchDownEvent = UnusedEvent;
    type TouchUpEvent = UnusedEvent;
    type TouchMotionEvent = UnusedEvent;
    type TouchCancelEvent = UnusedEvent;
    type TouchFrameEvent = UnusedEvent;
    type TabletToolAxisEvent = UnusedEvent;
    type TabletToolProximityEvent = UnusedEvent;
    type TabletToolTipEvent = UnusedEvent;
    type TabletToolButtonEvent = UnusedEvent;
    type SwitchToggleEvent = UnusedEvent;
    type SpecialEvent = UnusedEvent;
}

impl Device for Something {
    fn id(&self) -> String {
        "hand".into()
    }
    fn name(&self) -> String {
        "hand".into()
    }
    fn has_capability(&self, _: DeviceCapability) -> bool {
        true
    }
    fn usb_id(&self) -> Option<(u32, u32)> {
        None
    }
    fn syspath(&self) -> Option<std::path::PathBuf> {
        None
    }
}

impl Event<Hand> for Key {
    fn time(&self) -> u64 {
        u64::from(self.time) * 1000
    }
    fn device(&self) -> Something {
        Something
    }
}
impl Event<Hand> for Button {
    fn time(&self) -> u64 {
        u64::from(self.time) * 1000
    }
    fn device(&self) -> Something {
        Something
    }
}
impl Event<Hand> for Move {
    fn time(&self) -> u64 {
        u64::from(self.time) * 1000
    }
    fn device(&self) -> Something {
        Something
    }
}

impl KeyboardKeyEvent<Hand> for Key {
    fn key_code(&self) -> Keycode {
        // The numbers of Linux, 8 further: a habit from the first Unix desktops.
        Keycode::new(self.key + 8)
    }
    fn state(&self) -> KeyState {
        if self.down { KeyState::Pressed } else { KeyState::Released }
    }
    fn count(&self) -> u32 {
        1
    }
}

impl PointerButtonEvent<Hand> for Button {
    fn button_code(&self) -> u32 {
        self.button
    }
    fn state(&self) -> ButtonState {
        if self.down { ButtonState::Pressed } else { ButtonState::Released }
    }
}

impl AbsolutePositionEvent<Hand> for Move {
    fn x(&self) -> f64 {
        self.to.0
    }
    fn y(&self) -> f64 {
        self.to.1
    }
    fn x_transformed(&self, _: i32) -> f64 {
        self.to.0
    }
    fn y_transformed(&self, _: i32) -> f64 {
        self.to.1
    }
}
impl PointerMotionAbsoluteEvent<Hand> for Move {}
