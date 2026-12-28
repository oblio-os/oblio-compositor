use std::{error::Error, path::Path, process::Command, thread};

use super::desktop_file;

/// Open the app with this id. It starts in this folder, or where we are: your home folder. It hears how to reach us, and more
/// like that: names and what they are.
pub fn open(
    id: &str,
    folder: Option<&Path>,
    hears: impl IntoIterator<Item = (&'static str, String)>,
) -> Result<(), Box<dyn Error>> {
    let mut program = desktop_file::command(id)?;
    // In one that's gone it couldn't start at all.
    if let Some(folder) = folder.filter(|folder| folder.is_dir()) {
        program.current_dir(folder);
    }
    // It belongs to us, and not to the desktop we run in.
    program.env_remove("DISPLAY").env_remove(oblio_session::LINE).envs(hears);
    start(program)
}

fn start(mut program: Command) -> Result<(), Box<dyn Error>> {
    let mut running = program.spawn().map_err(|error| format!("{}: {error}", program.get_program().display()))?;
    // Something has to wait for it, or it stays in the process list after it ends.
    thread::spawn(move || running.wait());
    Ok(())
}
