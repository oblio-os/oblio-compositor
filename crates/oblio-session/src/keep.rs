use std::{
    error::Error,
    fs::File,
    os::{
        fd::AsRawFd,
        unix::process::{CommandExt, ExitStatusExt},
    },
    path::{Path, PathBuf},
    process::{Command, ExitStatus},
    sync::mpsc::Receiver,
    thread,
    time::Duration,
};

use rustix::process::Signal;

use crate::{
    patience::{End, Patience, Try},
    run::run,
    state::State,
};

/// What it needs may be free again a moment later, like the screen.
const PAUSE: Duration = Duration::from_millis(200);

/// A program that we keep running.
pub struct Program<'a> {
    pub official: &'a Path,
    /// The folder with your own ones. When there's one with the same name in it, that goes first. Every start looks again.
    pub mine: Option<&'a Path>,
    pub state: State,
    /// When there's news here, it was maybe not its own fault that it kept stopping, and it gets all its tries again. Without this, it only
    /// gets them once.
    pub new_chances: Option<Receiver<()>>,
}

impl Program<'_> {
    /// Start it, and start it again whenever it stops, until it ends well. An update can put a newer one in its place. If that one
    /// doesn't work, the last one that did comes back.
    ///
    /// `prepare` gets the command, and whether this is the very last try.
    pub fn keep(&self, prepare: impl Fn(&mut Command, bool)) -> Result<(), Box<dyn Error>> {
        let mine: Option<PathBuf> = self.mine.zip(self.official.file_name()).map(|(folder, name)| folder.join(name));
        let mut patience = Patience::default();
        // Open, so it's still there for us when an update has replaced it.
        let mut worked: Option<File> = None;
        loop {
            if self.new_chances.as_ref().is_some_and(|chances| chances.try_iter().count() > 0) {
                patience = Patience::default();
            }
            let mine = mine.as_deref().filter(|mine| mine.exists());
            let what = patience.next(worked.is_some(), mine.is_some());
            let place = mine.filter(|_| what != Some(Try::Official)).unwrap_or(self.official);
            let name = place.display();
            let Some(which) = what else {
                let given_up = format!("{name} keeps stopping right after it starts");
                let Some(chances) = &self.new_chances else { return Err(given_up.into()) };
                oblio_say::say!("oblio-session: {given_up}. It gets another chance when the compositor starts again");
                // Nobody left who can give it one: we're ending.
                chances.recv()?;
                patience = Patience::default();
                continue;
            };
            let last = patience.is_last_try(worked.is_some(), mine.is_some());
            let start = |mut command: Command| {
                prepare(&mut command, last);
                run(command, &self.state)
            };
            let (opened, end) = match which {
                Try::Newest | Try::Official => {
                    if which == Try::Official {
                        oblio_say::say!("oblio-session: going back to the official {name}");
                    }
                    match File::open(place) {
                        Ok(program) => (Some(program), start(Command::new(place))),
                        Err(error) => (None, Err(error)),
                    }
                }
                Try::LastThatWorked => {
                    oblio_say::say!("oblio-session: going back to the {name} that worked");
                    let path = format!("/proc/self/fd/{}", worked.as_ref().map_or(-1, AsRawFd::as_raw_fd));
                    let mut command = Command::new(path);
                    command.arg0(place);
                    (None, start(command))
                }
            };
            let why = end.as_ref().map_or(End::Failed, |(end, _)| why(*end));
            let worked_for = end.as_ref().map_or(Duration::ZERO, |(_, worked_for)| *worked_for);
            match end {
                Ok((end, _)) if end.success() => return Ok(()),
                Ok(_) if why == End::Froze => oblio_say::say!("oblio-session: {name} froze, so it was stopped"),
                Ok((end, _)) => oblio_say::say!("oblio-session: {name} stopped ({end})"),
                Err(error) => oblio_say::say!("oblio-session: {name}: {error}"),
            }
            if patience.stopped_after(worked_for, why) {
                // Otherwise this was the one that worked before.
                worked = opened.or(worked);
            } else if why != End::Asked {
                thread::sleep(PAUSE);
            }
        }
    }
}

fn why(end: ExitStatus) -> End {
    match end.signal() {
        Some(signal) if signal == Signal::TERM.as_raw() => End::Asked,
        // The compositor has the system do this when it freezes.
        Some(signal) if signal == Signal::ALARM.as_raw() => End::Froze,
        _ => End::Failed,
    }
}
