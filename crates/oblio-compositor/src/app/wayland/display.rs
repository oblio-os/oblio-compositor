use smithay::reexports::wayland_server::{Display, backend::InitError};

use crate::app::Oblio;

/// How many bytes of messages an app may leave unread. Every move of the mouse over it is one, about 40 bytes. With the library's own 4096,
/// an app that was busy for a moment lost its connection, and most apps end then, with your work.
const UNREAD: usize = 1 << 20;

/// Where apps connect to.
pub fn display() -> Result<Display<Oblio>, InitError> {
    let display = Display::new()?;
    display.handle().set_default_max_buffer_size(UNREAD);
    Ok(display)
}
