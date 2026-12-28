use std::{
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom, stderr},
    os::fd::AsFd,
    path::{Path, PathBuf},
    thread::{self, sleep},
    time::Duration,
};

use rustix::fs::{OFlags, fcntl_getfl, fcntl_setfl, inotify};

/// How big it may get. That's a lot of lines: a normal day is less than a hundredth of this.
const BIGGEST: u64 = 10 << 20;
/// Something can write without a pause. This is soon enough to look again.
const PAUSE: Duration = Duration::from_secs(1);

/// What we say goes into a file, together with what the compositor, the shell and your apps say. They all have that file open, so it
/// always stays the same one. When it's too big, its last part goes into another file next to it, and it starts from the top.
///
/// If we don't write into a file, there's nothing to do.
pub fn keep_small() {
    if let Err(error) = watched().and_then(|log| {
        let Some((log, path)) = log else { return Ok(()) };
        // Without this, everyone would go on writing where they were, after a big hole.
        fcntl_setfl(&log, fcntl_getfl(&log)? | OFlags::APPEND)?;
        // This sleeps until someone writes something.
        let news = inotify::init(inotify::CreateFlags::CLOEXEC)?;
        inotify::add_watch(&news, &path, inotify::WatchFlags::MODIFY)?;
        thread::Builder::new().spawn(move || stay_small(&log, &path, File::from(news), BIGGEST)).map(drop)
    }) {
        oblio_say::say!("oblio-session: the log can get as big as it wants: {error}");
    }
}

/// The log and where it is, if it's a file.
fn watched() -> io::Result<Option<(File, PathBuf)>> {
    let log = File::from(stderr().as_fd().try_clone_to_owned()?);
    Ok(if log.metadata()?.is_file() { Some((log, fs::read_link("/proc/self/fd/2")?)) } else { None })
}

fn stay_small(log: &File, path: &Path, mut news: File, biggest: u64) {
    let mut lines = [0; 4096];
    // What's in there doesn't matter: only that there's something.
    while news.read(&mut lines).is_ok() {
        if log.metadata().is_ok_and(|log| log.len() > biggest) {
            start_again(log, path, biggest);
        }
        sleep(PAUSE);
    }
}

fn start_again(log: &File, path: &Path, biggest: u64) {
    let before = path.with_added_extension("old");
    let kept = keep_the_last_part(path, &before, biggest);
    // Also when that didn't work: a full disk is worse than a lost log.
    let _ = log.set_len(0);
    match kept {
        Ok(()) => {
            oblio_say::say!("oblio-session: the log got too big. What was before this is in {}", before.display())
        }
        Err(error) => oblio_say::say!("oblio-session: the log got too big, and what was in it is gone: {error}"),
    }
}

fn keep_the_last_part(path: &Path, before: &Path, biggest: u64) -> io::Result<()> {
    let mut log = File::open(path)?;
    let start = log.metadata()?.len().saturating_sub(biggest);
    log.seek(SeekFrom::Start(start))?;
    io::copy(&mut log.take(biggest), &mut File::create(before)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    #[test]
    fn a_log_that_got_too_big_starts_again_and_keeps_its_last_part() {
        let folder = std::env::temp_dir().join(format!("oblio-tests-log-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("desktop.log");
        let mut log = File::options().append(true).create(true).open(&path).unwrap();
        // An app that has it open as well.
        let mut app = log.try_clone().unwrap();
        log.write_all(b"first\nlast\n").unwrap();
        start_again(&log, &path, 5);
        app.write_all(b"after\n").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "after\n");
        assert_eq!(fs::read_to_string(folder.join("desktop.log.old")).unwrap(), "last\n");
        fs::remove_dir_all(folder).unwrap();
    }
}
