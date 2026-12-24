use smithay::backend::{input::InputEvent, libinput::LibinputInputBackend, winit::WinitInput};

/// What we hear from outside.
pub enum News {
    /// The person did something in our window, or on the computer itself.
    InWindow(InputEvent<WinitInput>),
    OnComputer(InputEvent<LibinputInputBackend>),
    /// The keyboard isn't ours any more, so we won't hear it when a key goes up.
    KeyboardGone,
    /// What's on the screen is old or gone.
    DrawAgain,
    Closed,
}
