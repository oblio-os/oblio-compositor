use std::{
    fmt::{Debug, Formatter, Result},
    path::PathBuf,
};

use oblio_world::Action;

use crate::settings::DefaultApp;

/// What someone asks for: you, with a key, the mouse or the touchpad, or an app for its own window.
#[derive(Clone, Debug, PartialEq)]
pub enum Request {
    /// Something about windows and desktops. The world knows what that does.
    World(Action),
    Open(DefaultApp, Folder),
    AskToClose(u64),
    /// One of the computer's text terminals.
    GoToTerminal(i32),
}

/// Where an app starts. Without one, that's your home folder.
#[derive(Clone, Default, PartialEq)]
pub struct Folder(pub Option<PathBuf>);

/// Requests get written down for after a crash. What your folders are called is nobody else's business.
impl Debug for Folder {
    fn fmt(&self, to: &mut Formatter) -> Result {
        to.write_str(if self.0.is_some() { "in a folder" } else { "at home" })
    }
}

impl From<Action> for Request {
    fn from(action: Action) -> Self {
        Self::World(action)
    }
}
