//! In place of a compositor, for the tests. The first time it works for a while. By then a broken one has its place, twice: it's
//! asked to stop for that one right after it came back. Then it ends well.

use std::{fs, process::ExitCode, thread::sleep, time::Duration};

use rustix::process::{Signal, getpid, kill_process};

fn main() -> ExitCode {
    let times = fs::read_to_string("times").unwrap_or_default().len();
    fs::write("times", "x".repeat(times + 1)).unwrap();
    match times {
        0 => {
            fs::rename("newer", "compositor").unwrap();
            sleep(Duration::from_millis(5100));
            ExitCode::FAILURE
        }
        1 => {
            kill_process(getpid(), Signal::TERM).unwrap();
            ExitCode::FAILURE
        }
        _ => ExitCode::SUCCESS,
    }
}
