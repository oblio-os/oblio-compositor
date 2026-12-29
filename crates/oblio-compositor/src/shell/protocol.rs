//! Made from `oblio-shell.xml`, when this is built. There you can read what the words mean.

#![allow(clippy::all, missing_docs, non_upper_case_globals, non_camel_case_types, unused)]

use smithay::reexports::wayland_server;

pub mod __interfaces {
    use smithay::reexports::wayland_server::{backend as wayland_backend, protocol::__interfaces::*};
    wayland_scanner::generate_interfaces!("src/shell/oblio-shell.xml");
}
use self::__interfaces::*;

// Only this tells cargo to build it again when a word changes.
const _: &str = include_str!("oblio-shell.xml");

wayland_scanner::generate_server_code!("src/shell/oblio-shell.xml");
