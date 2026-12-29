// What a hand does, the way a mouse, a keyboard and a touchpad say it.

use smithay::backend::input::{
    AbsolutePositionEvent, ButtonState, Device, DeviceCapability, Event, GestureBeginEvent, GestureEndEvent,
    GestureHoldBeginEvent, GestureHoldEndEvent, GesturePinchBeginEvent, GesturePinchEndEvent, GesturePinchUpdateEvent,
    GestureSwipeBeginEvent, GestureSwipeEndEvent, GestureSwipeUpdateEvent, InputBackend, InputEvent, KeyState,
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

/// Something that fingers do on a touchpad.
#[derive(Clone, Copy)]
pub enum Gesture {
    Swipe,
    Pinch,
    Hold,
}

/// How that goes on.
#[derive(Clone, Copy)]
pub enum Step {
    /// This many fingers.
    Begin(u32),
    /// They went this far, and are this much further from each other than at the beginning.
    Go((f64, f64), f64),
    End {
        cancelled: bool,
    },
}

pub struct Fingers {
    time: u32,
    step: Step,
}

pub fn fingers(time: u32, gesture: Gesture, step: Step) -> InputEvent<Hand> {
    let event = Fingers { time, step };
    match (gesture, step) {
        (Gesture::Swipe, Step::Begin(_)) => InputEvent::GestureSwipeBegin { event },
        (Gesture::Swipe, Step::Go(..)) => InputEvent::GestureSwipeUpdate { event },
        (Gesture::Swipe, Step::End { .. }) => InputEvent::GestureSwipeEnd { event },
        (Gesture::Pinch, Step::Begin(_)) => InputEvent::GesturePinchBegin { event },
        (Gesture::Pinch, Step::Go(..)) => InputEvent::GesturePinchUpdate { event },
        (Gesture::Pinch, Step::End { .. }) => InputEvent::GesturePinchEnd { event },
        (Gesture::Hold, Step::Begin(_)) => InputEvent::GestureHoldBegin { event },
        (Gesture::Hold, Step::End { .. }) => InputEvent::GestureHoldEnd { event },
        (Gesture::Hold, Step::Go(..)) => unreachable!("fingers that rest go nowhere"),
    }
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
    type GestureSwipeBeginEvent = Fingers;
    type GestureSwipeUpdateEvent = Fingers;
    type GestureSwipeEndEvent = Fingers;
    type GesturePinchBeginEvent = Fingers;
    type GesturePinchUpdateEvent = Fingers;
    type GesturePinchEndEvent = Fingers;
    type GestureHoldBeginEvent = Fingers;
    type GestureHoldEndEvent = Fingers;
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

impl Event<Hand> for Fingers {
    fn time(&self) -> u64 {
        u64::from(self.time) * 1000
    }
    fn device(&self) -> Something {
        Something
    }
}

impl GestureBeginEvent<Hand> for Fingers {
    fn fingers(&self) -> u32 {
        if let Step::Begin(fingers) = self.step { fingers } else { 0 }
    }
}
impl GestureEndEvent<Hand> for Fingers {
    fn cancelled(&self) -> bool {
        matches!(self.step, Step::End { cancelled: true })
    }
}
impl GestureSwipeUpdateEvent<Hand> for Fingers {
    fn delta_x(&self) -> f64 {
        if let Step::Go((right, _), _) = self.step { right } else { 0.0 }
    }
    fn delta_y(&self) -> f64 {
        if let Step::Go((_, down), _) = self.step { down } else { 0.0 }
    }
}
impl GesturePinchUpdateEvent<Hand> for Fingers {
    fn delta_x(&self) -> f64 {
        GestureSwipeUpdateEvent::delta_x(self)
    }
    fn delta_y(&self) -> f64 {
        GestureSwipeUpdateEvent::delta_y(self)
    }
    fn scale(&self) -> f64 {
        if let Step::Go(_, scale) = self.step { scale } else { 1.0 }
    }
    fn rotation(&self) -> f64 {
        0.0
    }
}
impl GestureSwipeBeginEvent<Hand> for Fingers {}
impl GestureSwipeEndEvent<Hand> for Fingers {}
impl GesturePinchBeginEvent<Hand> for Fingers {}
impl GesturePinchEndEvent<Hand> for Fingers {}
impl GestureHoldBeginEvent<Hand> for Fingers {}
impl GestureHoldEndEvent<Hand> for Fingers {}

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
