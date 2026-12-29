use std::{error::Error, path::Path, process::Command, thread};

use super::{desktop_file, files};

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
    program.env_remove("DISPLAY").env_remove(oblio_agreed::LINE).envs(hears);
    start(program)
}

fn start(mut program: Command) -> Result<(), Box<dyn Error>> {
    files::allow_what_was(&mut program);
    let mut running = program.spawn().map_err(|error| format!("{}: {error}", program.get_program().display()))?;
    // Something has to wait for it, or it stays in the process list after it ends.
    thread::spawn(move || running.wait());
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::{fs, time::Duration};

    use super::*;

    #[test]
    fn an_app_may_open_as_many_files_as_without_us() {
        let few = files::from_few_to_more().to_string();
        let said = std::env::temp_dir().join(format!("oblio-files-{}", std::process::id()));
        let mut program = Command::new("sh");
        // It's there at once when it's complete.
        program.args(["-c", r#"ulimit -Sn > "$0.new" && mv "$0.new" "$0""#]).arg(&said);
        start(program).unwrap();
        let read = (0..500).find_map(|_| {
            thread::sleep(Duration::from_millis(10));
            fs::read_to_string(&said).ok()
        });
        let _ = fs::remove_file(&said);
        assert_eq!(read.expect("it didn't start").trim(), few);
    }
}
