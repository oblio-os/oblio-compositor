use std::{env, path::PathBuf};

/// Where the compositor writes down its windows, for the next one. This is the name of its socket. When no compositor works,
/// `oblio-session` puts this file away, and tries once more without it.
///
/// The system throws it away when you log out.
pub fn memory(socket: &str) -> Option<PathBuf> {
    Some(PathBuf::from(env::var_os("XDG_RUNTIME_DIR")?).join(format!("oblio-{socket}.json")))
}
