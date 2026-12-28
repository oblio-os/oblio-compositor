//! What apps draw on: a surface. How big the picture on one is, and numbers that apps send.

use smithay::{
    backend::renderer::utils::with_renderer_surface_state, reexports::wayland_server::protocol::wl_surface::WlSurface,
};

/// More pixels than any screen has. Most graphics cards can't draw anything bigger either.
const MOST: i32 = 16_384;

/// Apps can send any number, also by mistake. Past this one it means nothing, and our sums with it would go wrong. So every
/// place or size from an app goes through here first.
pub fn limited(pair: impl Into<(i32, i32)>) -> (i32, i32) {
    let (one, other) = pair.into();
    (one.clamp(-MOST, MOST), other.clamp(-MOST, MOST))
}

/// The size of the picture on this surface. Nothing until its app has drawn one.
pub fn drawn_size(surface: &WlSurface) -> Option<(i32, i32)> {
    with_renderer_surface_state(surface, |state| state.surface_size()).flatten().map(limited)
}
