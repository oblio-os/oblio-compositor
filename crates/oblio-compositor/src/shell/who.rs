use std::{fs, os::unix::net::UnixStream, process};

use rustix::net::sockopt::socket_peercred;

/// Whether the shell is on the other end. That one hears things that are nobody else's business, like what's open.
///
/// `oblio-session` starts it, like it started us, and it never starts an app. Apps come from us or from the shell.
pub fn is_the_shell(app: &UnixStream) -> bool {
    socket_peercred(app).is_ok_and(|app| is_next_to_us(app.pid.as_raw_nonzero().get().unsigned_abs()))
}

/// Whether the same one started it as us.
fn is_next_to_us(process: u32) -> bool {
    let ours = parent(process::id());
    // Process 1 takes in everything that has nobody left.
    ours.is_some_and(|ours| ours > 1) && parent(process) == ours
}

/// The process that started this one.
fn parent(process: u32) -> Option<u32> {
    // `12 (its name) S 11 ...`, and there can be anything in its name.
    let known = fs::read_to_string(format!("/proc/{process}/stat")).ok()?;
    known.rsplit_once(')')?.1.split_whitespace().nth(1)?.parse().ok()
}

#[cfg(test)]
mod tests {
    use std::{os::unix::process::parent_id, process::Command};

    use super::*;

    #[test]
    fn what_we_start_isnt_the_shell() {
        let mut app = Command::new("sleep").arg("5").spawn().unwrap();
        let (started_by, passes) = (parent(app.id()), is_next_to_us(app.id()));
        app.kill().unwrap();
        app.wait().unwrap();
        assert_eq!((started_by, passes), (Some(process::id()), false));
        assert_eq!((parent(process::id()), parent(u32::MAX)), (Some(parent_id()), None));
        assert!(!is_next_to_us(u32::MAX));
    }

    #[test]
    fn what_started_with_us_is() {
        // Both ends are ours, and we're next to ourselves.
        assert!(is_the_shell(&UnixStream::pair().unwrap().0));
    }
}
