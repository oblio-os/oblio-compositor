use std::{error::Error, fs, os::fd::OwnedFd};

use rustix::fs::inotify::{self, CreateFlags, WatchFlags};

use super::file;

/// Something to wait on: it has news when the settings file may have changed.
pub fn watch() -> Result<OwnedFd, Box<dyn Error>> {
    let news = inotify::init(CreateFlags::NONBLOCK | CreateFlags::CLOEXEC)?;
    let path = file::path()?;
    // Most editors put a new file in place of the old one, so we watch the folder. If the file is a link, also the folder
    // where the real one is. And only when a file is finished: halfway through saving it can be empty.
    for file in [Some(path.clone()), fs::canonicalize(path).ok()].into_iter().flatten() {
        if let Some(folder) = file.parent() {
            inotify::add_watch(&news, folder, WatchFlags::CLOSE_WRITE | WatchFlags::MOVED_TO)?;
        }
    }
    Ok(news)
}
