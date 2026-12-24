use smithay::backend::session::{Session, libseat::LibSeatSession};

/// The text terminals of the computer, on Ctrl+Alt+F1, F2 and so on. They still work when a desktop is stuck.
pub struct Terminals(Option<LibSeatSession>);

impl Terminals {
    /// In a window, they belong to the desktop around us.
    pub(super) fn none() -> Self {
        Self(None)
    }

    pub(super) fn of(session: LibSeatSession) -> Self {
        Self(Some(session))
    }

    pub fn go_to(&mut self, number: i32) {
        if let Some(session) = &mut self.0
            && let Err(error) = session.change_vt(number)
        {
            eprintln!("can't go to terminal {number}: {error}");
        }
    }
}
