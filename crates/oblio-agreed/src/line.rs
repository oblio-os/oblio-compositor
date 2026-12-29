use std::{
    env,
    fs::File,
    io::Write,
    os::{
        fd::{FromRawFd, OwnedFd},
        unix::process::parent_id,
    },
};

use rustix::io::{FdFlags, fcntl_setfd};

/// The variable that says where the line is. What a program starts itself shouldn't get it.
pub const LINE: &str = "OBLIO_SESSION_LINE";

pub const WAITS: &str = "waits";
pub const WORKS: &str = "works";

/// Our line to `oblio-session`. When something else started us, or an older one, nobody listens, and that's fine.
pub struct Line(Option<File>);

impl Line {
    /// Take it, once, right at the start.
    pub fn take() -> Self {
        Self(env::var(LINE).ok().and_then(|text| number(&text, parent_id())).and_then(open))
    }

    /// It can't show anything yet, and that's not a problem.
    pub fn waits(&mut self) {
        self.say(WAITS);
    }

    /// You can see it. There's nothing more to say after this, so only the first time counts.
    pub fn works(&mut self) {
        self.say(WORKS);
        self.0 = None;
    }

    fn say(&mut self, word: &str) {
        if let Some(line) = &mut self.0 {
            // Without anyone to hear it, we go on.
            let _ = line.write_all(format!("{word}\n").as_bytes());
        }
    }
}

/// The number of the file, but only when it's from who started us. It could be left over from someone else, and then that number is
/// another file.
fn number(text: &str, parent: u32) -> Option<i32> {
    let (process, number) = text.split_once(':')?;
    (process.parse() == Ok(parent)).then(|| number.parse().ok()).flatten().filter(|number| *number > 2)
}

fn open(number: i32) -> Option<File> {
    // SAFETY: `oblio-session` gave it to us, and nothing else here knows about it.
    let line = unsafe { OwnedFd::from_raw_fd(number) };
    // What we start doesn't get it.
    fcntl_setfd(&line, FdFlags::CLOEXEC).ok()?;
    Some(line.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_from_someone_else_isnt_ours() {
        assert_eq!(number("40:7", 40), Some(7));
        for text in ["41:7", "40:2", "40:-1", "7", "40:", ""] {
            assert_eq!(number(text, 40), None, "{text}");
        }
    }
}
