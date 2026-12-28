use serde::{Deserialize, Serialize};

use crate::Frame;

/// What an app draws for: the frame we put around it, and the room that leaves, in pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Deal {
    pub frame: Frame,
    pub room: (i32, i32),
}

/// What you see of a window now. That isn't always what we asked for: apps are late, or draw another size.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Drawn {
    /// What the app drew it for.
    pub deal: Deal,
    /// The size of its picture.
    pub size: (i32, i32),
}
