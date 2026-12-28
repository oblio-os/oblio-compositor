use std::{
    error::Error,
    fs,
    os::unix::process::parent_id,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use oblio_say::Trouble;
use oblio_world::{Event, World};

use super::Oblio;

/// Apps come back at once, or not at all. An app that isn't running any more, we don't wait for.
const LONGEST_WAIT: Duration = Duration::from_secs(10);
const LOOK_EVERY: Duration = Duration::from_millis(100);

/// The world as it is now, in a file, so that the next compositor can go on with it. With it is the number of the
/// `oblio-session` that started us: its apps are the ones that can come back. The system throws the file away when you log out.
pub struct Memory {
    file: PathBuf,
    /// What's in the file.
    text: String,
    trouble: Trouble,
    started: Instant,
}

impl Memory {
    pub(super) fn of(socket: &str) -> Result<Self, Box<dyn Error>> {
        Ok(Self::in_file(oblio_session::memory(socket).ok_or("XDG_RUNTIME_DIR isn't set")?))
    }

    pub fn in_file(file: PathBuf) -> Self {
        Self { file, text: String::new(), trouble: Trouble::default(), started: Instant::now() }
    }

    /// The world that the last compositor left. Without one, or when that one wrote it in another way, it's a new one.
    pub(super) fn world(&self) -> World {
        let Ok(text) = fs::read_to_string(&self.file) else { return World::new() };
        match serde_json::from_str::<(u32, World)>(&text) {
            Ok((session, world)) if session == parent_id() => world,
            Ok(_) => World::new(),
            Err(error) => {
                oblio_say::say!("windows don't come back to their places: {error}");
                World::new()
            }
        }
    }

    fn save(&mut self, world: &World) -> Result<(), Box<dyn Error>> {
        let text = serde_json::to_string(&(parent_id(), world))?;
        if text != self.text {
            // In one go: we can be stopped at any moment, and half a world is no use.
            let new = self.file.with_extension("new");
            fs::write(&new, &text)?;
            fs::rename(new, &self.file)?;
            self.text = text;
        }
        Ok(())
    }
}

impl Oblio {
    /// Write down where everything is. While you hold something it's still on its way.
    pub fn remember(&mut self) {
        if !self.wayland.pointer.is_grabbed() {
            let saved = self.memory.save(&self.world);
            self.memory.trouble.hear("can't remember where the windows are", saved);
        }
    }

    /// When to look again if the apps from before a restart are back. Nothing if there are none.
    pub(super) fn next_look_for_apps(&self) -> Option<Instant> {
        (!self.world.awaited().is_empty()).then(|| Instant::now() + LOOK_EVERY)
    }

    /// The apps that won't come back leave their places to the others.
    pub(super) fn stop_waiting_for_apps(&mut self) {
        let too_late = self.memory.started.elapsed() > LONGEST_WAIT;
        for process in self.world.awaited() {
            if too_late || !Path::new(&format!("/proc/{process}")).exists() {
                self.world.happens(Event::StaysAway { process });
            }
        }
    }
}
