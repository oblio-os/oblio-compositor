//! What the person does with the keyboard, which keys are ours, and swipes on the touchpad. The mouse has a folder of its own.

mod direction_guide;
mod keyboard;
mod keys;
mod repeat;
mod shortcut;
mod shortcuts;
mod swipe;

pub use direction_guide::DirectionGuide;
pub use keyboard::OurKeys;
pub use repeat::{DELAY as REPEAT_DELAY, RATE as REPEAT_RATE, Repeat};
pub use shortcut::Shortcut;
pub use shortcuts::Shortcuts;
pub use swipe::Swipe;
