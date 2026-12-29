//! In place of a compositor, for the tests. It says how it's doing like the real ones do, and writes down what `oblio-session` made of it.

use std::{
    env, fs,
    os::unix::process::parent_id,
    thread::sleep,
    time::{Duration, Instant},
};

use oblio_agreed::Line;

fn main() {
    let state = format!("{}/oblio-session-{}/compositor", env::var("XDG_RUNTIME_DIR").unwrap(), parent_id());
    // What it says now, as soon as that's something else than this. On a busy computer that can take a while.
    let after = |before: &str| {
        let start = Instant::now();
        loop {
            let now =
                fs::read_to_string(&state).unwrap_or_default().split_whitespace().last().unwrap_or(before).to_owned();
            if now != before || start.elapsed() > Duration::from_secs(20) {
                return now;
            }
            sleep(Duration::from_millis(20));
        }
    };
    let mut line = Line::take();
    line.waits();
    let first = after("starts");
    line.works();
    fs::write("heard", format!("{first} {}", after(&first))).unwrap();
}
