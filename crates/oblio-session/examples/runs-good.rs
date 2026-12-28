//! In place of a compositor, for the tests. It becomes the script in `good.sh`. A script can't be started any more when its file is
//! replaced, and a program can.

use std::{error::Error, os::unix::process::CommandExt, process::Command};

fn main() -> Result<(), Box<dyn Error>> {
    Err(Command::new("/bin/sh").arg("good.sh").exec().into())
}
