//! In place of a compositor, for the tests: the first one works for a while and stops, the next one ends well.

use std::{fs, process::ExitCode, thread::sleep, time::Duration};

fn main() -> ExitCode {
    if fs::exists("worked").unwrap() {
        return ExitCode::SUCCESS;
    }
    // A newer one arrives, and it's broken.
    fs::rename("newer", "compositor").unwrap();
    sleep(Duration::from_millis(5100));
    fs::write("worked", "").unwrap();
    ExitCode::FAILURE
}
