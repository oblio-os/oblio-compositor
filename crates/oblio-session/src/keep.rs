use std::{error::Error, os::unix::process::CommandExt, process::Command, time::Instant};

use rustix::process::{Signal, set_parent_process_death_signal};

use crate::patience::Patience;

/// Start this program, and start it again whenever it stops, until it ends well. What to start is asked every time, so a newer
/// version of the program is picked up.
pub fn keep(program: impl Fn() -> Command) -> Result<(), Box<dyn Error>> {
    let mut patience = Patience::default();
    loop {
        let mut command = program();
        let name = command.get_program().display().to_string();
        // SAFETY: only tells the system something, which is fine between fork and exec.
        unsafe {
            // Without us, it would have nobody to start it again.
            command.pre_exec(|| Ok(set_parent_process_death_signal(Some(Signal::TERM))?));
        }
        let start = Instant::now();
        let end = command.spawn().and_then(|mut running| running.wait()).map_err(|error| format!("{name}: {error}"))?;
        if end.success() {
            return Ok(());
        }
        eprintln!("oblio-session: {name} stopped ({end})");
        if !patience.is_left_after(start.elapsed()) {
            return Err(format!("{name} keeps stopping right after it starts").into());
        }
    }
}
