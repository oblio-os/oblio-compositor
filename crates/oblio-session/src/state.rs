use std::{
    env, fs,
    path::{Path, PathBuf},
    process::id,
};

/// How everything is doing, for `oblio-desktop`: a file for each program that we keep running, with its process and one word. It's in
/// `$XDG_RUNTIME_DIR/oblio-session-PROCESS/`.
///
/// `starts`, `waits` when that can take long, and `works` when it has worked for a while.
pub struct States(Option<PathBuf>);

impl States {
    pub fn new() -> Self {
        let folder =
            env::var_os("XDG_RUNTIME_DIR").map(|folder| Path::new(&folder).join(format!("oblio-session-{}", id())));
        Self(folder.filter(|folder| match fs::create_dir_all(folder) {
            Ok(()) => true,
            Err(error) => {
                oblio_say::say!("oblio-session: {}: {error}", folder.display());
                false
            }
        }))
    }

    /// For the program with this path.
    pub fn of(&self, program: &Path) -> State {
        State(self.0.as_ref().zip(program.file_name()).map(|(folder, name)| folder.join(name)))
    }
}

impl Drop for States {
    fn drop(&mut self) {
        if let Some(folder) = &self.0 {
            let _ = fs::remove_dir_all(folder);
        }
    }
}

pub struct State(Option<PathBuf>);

impl State {
    pub fn starts(&self, process: u32) {
        self.write(process, "starts");
    }

    pub fn waits(&self, process: u32) {
        self.write(process, "waits");
    }

    pub fn works(&self, process: u32) {
        self.write(process, "works");
    }

    /// Without it everything still runs, so when it can't be written, we go on.
    fn write(&self, process: u32, word: &str) {
        if let Some(file) = &self.0 {
            let _ = fs::write(file, format!("{process} {word}\n"));
        }
    }
}
