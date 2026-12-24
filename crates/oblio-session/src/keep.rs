use std::{
    error::Error,
    fs::File,
    io,
    os::{
        fd::AsRawFd,
        unix::process::{CommandExt, ExitStatusExt},
    },
    path::Path,
    process::{Command, ExitStatus},
    thread,
    time::{Duration, Instant},
};

use rustix::process::{Signal, set_parent_process_death_signal};

use crate::patience::{End, Patience, Try};

/// What it needs may be free again a moment later, like the screen.
const PAUSE: Duration = Duration::from_millis(200);

/// Start this program, and start it again whenever it stops, until it ends well. An update can put a newer one in its place. If
/// that one doesn't work, the last one that did comes back.
///
/// When there's one with the same name in the folder with your own ones, that goes first. Every start looks again.
pub fn keep(official: &Path, mine: Option<&Path>, prepare: impl Fn(&mut Command)) -> Result<(), Box<dyn Error>> {
    let mine = mine.zip(official.file_name()).map(|(folder, name)| folder.join(name));
    let mut patience = Patience::default();
    // Open, so it's still there for us when an update has replaced it.
    let mut worked: Option<File> = None;
    loop {
        let start = Instant::now();
        let mine = mine.as_deref().filter(|mine| mine.exists());
        let what = patience.next(worked.is_some(), mine.is_some());
        let place = mine.filter(|_| what != Some(Try::Official)).unwrap_or(official);
        let name = place.display();
        let (opened, end) = match what {
            Some(which @ (Try::Newest | Try::Official)) => {
                if which == Try::Official {
                    eprintln!("oblio-session: going back to the official {name}");
                }
                match File::open(place) {
                    Ok(program) => (Some(program), run(Command::new(place), &prepare)),
                    Err(error) => (None, Err(error)),
                }
            }
            Some(Try::LastThatWorked) => {
                eprintln!("oblio-session: going back to the {name} that worked");
                let path = format!("/proc/self/fd/{}", worked.as_ref().map_or(-1, AsRawFd::as_raw_fd));
                let mut command = Command::new(path);
                command.arg0(place);
                (None, run(command, &prepare))
            }
            None => return Err(format!("{name} keeps stopping right after it starts").into()),
        };
        let why = match end.as_ref().ok().and_then(ExitStatus::signal) {
            Some(signal) if signal == Signal::TERM.as_raw() => End::Asked,
            // The compositor has the system do this when it freezes.
            Some(signal) if signal == Signal::ALARM.as_raw() => End::Froze,
            _ => End::Failed,
        };
        match end {
            Ok(end) if end.success() => return Ok(()),
            Ok(_) if why == End::Froze => eprintln!("oblio-session: {name} froze, so it was stopped"),
            Ok(end) => eprintln!("oblio-session: {name} stopped ({end})"),
            Err(error) => eprintln!("oblio-session: {name}: {error}"),
        }
        if patience.stopped_after(start.elapsed(), why) {
            // Otherwise this was the one that worked before.
            worked = opened.or(worked);
        } else if why != End::Asked {
            thread::sleep(PAUSE);
        }
    }
}

/// Until it stops.
fn run(mut command: Command, prepare: impl Fn(&mut Command)) -> io::Result<ExitStatus> {
    prepare(&mut command);
    // SAFETY: only tells the system something, which is fine between fork and exec.
    unsafe {
        // Without us, it would have nobody to start it again.
        command.pre_exec(|| Ok(set_parent_process_death_signal(Some(Signal::TERM))?));
    }
    command.spawn()?.wait()
}
