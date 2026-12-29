use std::{io, os::unix::process::CommandExt, process::Command, sync::OnceLock};

use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};

/// What we were allowed before we asked for more.
static BEFORE: OnceLock<Rlimit> = OnceLock::new();

/// Every app that's connected takes a few open files, and so does every picture on the graphics card. At first we may have 1024, and
/// after that no new app gets in. The system lets us have a lot more, we only have to say so.
pub fn allow_more() {
    let before = *BEFORE.get_or_init(|| getrlimit(Resource::Nofile));
    if let Err(error) = setrlimit(Resource::Nofile, Rlimit { current: before.maximum, ..before }) {
        oblio_say::say!("no more than {:?} files can be open: {error}", before.current);
    }
}

/// This program gets what we had before. Some old ones go wrong with more than 1024.
pub fn allow_what_was(program: &mut Command) {
    let Some(before) = BEFORE.get().copied() else { return };
    let set = move || setrlimit(Resource::Nofile, before).map_err(io::Error::from);
    // SAFETY: this runs in the new program, before it's really that. It only asks the system something, and that's allowed there.
    unsafe { program.pre_exec(set) };
}

/// As if we could only have a few open files, and then asked for more. Whoever runs the tests may have no such limit. Returns the few.
#[cfg(test)]
pub fn from_few_to_more() -> u64 {
    const FEW: u64 = 1000;
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let now = getrlimit(Resource::Nofile);
        setrlimit(Resource::Nofile, Rlimit { current: Some(FEW), ..now }).unwrap();
        allow_more();
    });
    FEW
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn we_may_open_as_many_files_as_the_system_lets_us() {
        let few = from_few_to_more();
        // Asking again doesn't forget what it was.
        allow_more();
        let now = getrlimit(Resource::Nofile);
        assert_eq!((now.current, BEFORE.get().unwrap().current), (now.maximum, Some(few)));
    }
}
