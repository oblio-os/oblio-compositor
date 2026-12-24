use std::{error::Error, process::Command, thread};

use super::desktop_file;
use crate::{app::Oblio, settings::DefaultApp};

impl Oblio {
    /// Open the app that you chose for this in the settings.
    pub fn open_default(&self, which: DefaultApp) {
        let id = self.settings.default_apps.id(which);
        if let Err(error) = desktop_file::command(id).and_then(|command| self.start(command)) {
            eprintln!("can't open {id}: {error}");
        }
    }

    /// Start a program, connected to us and not to the desktop we run in.
    pub fn start(&self, mut program: Command) -> Result<(), Box<dyn Error>> {
        program.env("WAYLAND_DISPLAY", &self.socket).env_remove("DISPLAY").envs(self.mouse.cursors.for_apps());
        let mut running = program.spawn().map_err(|error| format!("{}: {error}", program.get_program().display()))?;
        // Something has to wait for it, or it stays in the process list after it ends.
        thread::spawn(move || running.wait());
        Ok(())
    }
}
