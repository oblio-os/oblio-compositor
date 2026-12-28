use std::{
    error::Error,
    ffi::OsString,
    os::{
        fd::{FromRawFd, OwnedFd},
        unix::net::UnixListener,
    },
};

/// Where apps come in: a socket that `oblio-session` holds for us. It stays there when we stop, and the next one of us gets the
/// same one.
pub struct Door {
    /// How apps find it, like "wayland-2".
    pub(super) name: String,
    pub(super) socket: UnixListener,
}

impl Door {
    /// From what we were started with: `--socket NAME NUMBER`.
    pub(super) fn from_arguments(arguments: impl IntoIterator<Item = OsString>) -> Result<Self, Box<dyn Error>> {
        let arguments: Vec<_> =
            arguments.into_iter().map(OsString::into_string).collect::<Result<_, _>>().unwrap_or_default();
        let [option, name, number] = &arguments[..] else { return Err(HOW.into()) };
        let number: i32 = number.parse().ok().filter(|number| *number > 2 && option == "--socket").ok_or(HOW)?;
        // SAFETY: `oblio-session` gave it to us, and nothing else here knows about it.
        let socket = unsafe { OwnedFd::from_raw_fd(number) };
        // What we start doesn't get it.
        rustix::io::fcntl_setfd(&socket, rustix::io::FdFlags::CLOEXEC)?;
        Ok(Self { name: name.clone(), socket: socket.into() })
    }
}

const HOW: &str = "start it with oblio-session, like this: oblio-session oblio-compositor oblio-shell";
