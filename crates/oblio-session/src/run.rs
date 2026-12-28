use std::{
    fs::File,
    io::{self, Read},
    os::{
        fd::{AsRawFd, BorrowedFd, OwnedFd},
        unix::process::CommandExt,
    },
    process::{Child, Command, ExitStatus, id},
    time::{Duration, Instant},
};

use oblio_session::{LINE, WAITS, WORKS};
use rustix::{
    event::{PollFd, PollFlags, Timespec, poll},
    io::{Errno, FdFlags, fcntl_setfd},
    pipe::{PipeFlags, pipe_with},
    process::{Pid, PidfdFlags, Signal, pidfd_open, set_parent_process_death_signal},
};

use crate::{patience::WORKED, state::State};

/// How a program that we started is doing.
struct Running {
    /// Since it said that it works. If it never says anything, since it started: then that's all we know.
    works_since: Option<Instant>,
    /// Half a word can come in too.
    heard: String,
}

/// Start it, and listen to it until it stops. Returns how it ended, and how long it had worked by then.
pub fn run(mut command: Command, state: &State) -> io::Result<(ExitStatus, Duration)> {
    let (line, its_end) = pipe_with(PipeFlags::CLOEXEC)?;
    command.env(LINE, format!("{}:{}", id(), its_end.as_raw_fd()));
    let number = its_end.as_raw_fd();
    // SAFETY: only tells the system something, which is fine between fork and exec.
    unsafe {
        command.pre_exec(move || {
            // Without us, it would have nobody to start it again.
            set_parent_process_death_signal(Some(Signal::TERM))?;
            // Only this program gets its end of the line, and not another one that starts at the same time.
            fcntl_setfd(BorrowedFd::borrow_raw(number), FdFlags::empty())?;
            Ok(())
        });
    }
    let mut child = command.spawn()?;
    drop(its_end);
    let mut running = Running { works_since: Some(Instant::now()), heard: String::new() };
    state.starts(child.id());
    if let Err(error) = running.listen(&child, line, state) {
        // It runs, and that's more important than how it's doing.
        oblio_say::say!("oblio-session: can't hear how a program is doing: {error}");
    }
    let end = child.wait()?;
    Ok((end, running.works_since.map_or(Duration::ZERO, |since| since.elapsed())))
}

impl Running {
    /// Until it stops.
    fn listen(&mut self, child: &Child, line: OwnedFd, state: &State) -> io::Result<()> {
        let process = Pid::from_child(child);
        let stops = pidfd_open(process, PidfdFlags::empty())?;
        let mut line = Some(File::from(line));
        let mut told = false;
        loop {
            // It has worked long enough at this moment. After that, there's nothing to wake up for.
            let left = self.works_since.filter(|_| !told).map(|since| WORKED.saturating_sub(since.elapsed()));
            if left == Some(Duration::ZERO) {
                state.works(child.id());
                told = true;
                continue;
            }
            let left = left.and_then(|left| Timespec::try_from(left).ok());
            let mut news = vec![PollFd::new(&stops, PollFlags::IN)];
            news.extend(line.as_ref().map(|line| PollFd::new(line, PollFlags::IN)));
            match poll(&mut news, left.as_ref()) {
                Err(Errno::INTR) => continue,
                other => other?,
            };
            let [stopped, said] = [0, 1].map(|which| news.get(which).is_some_and(|news| !news.revents().is_empty()));
            // Its last words count too, so first these.
            if said && let Some(open) = &mut line {
                let mut words = [0; 64];
                match open.read(&mut words)? {
                    // It closed the line, and will never say anything again.
                    0 => line = None,
                    length => self.hear(&String::from_utf8_lossy(&words[..length]), child.id(), state),
                }
            } else if stopped {
                return Ok(());
            }
        }
    }

    fn hear(&mut self, words: &str, process: u32, state: &State) {
        self.heard += words;
        while let Some((word, rest)) = self.heard.split_once('\n') {
            if word == WAITS {
                self.works_since = None;
                state.waits(process);
            } else if word == WORKS {
                self.works_since = Some(Instant::now());
            }
            self.heard = rest.to_owned();
        }
        // Nobody says anything this long. It isn't for us.
        if self.heard.len() > 64 {
            self.heard.clear();
        }
    }
}
