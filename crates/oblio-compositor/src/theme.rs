//! What title bars and borders make of the colours in [theme]. Which colours those are, is only in the settings.

use oblio_settings::{Color, Theme};
use smithay::backend::renderer::Color32F;

/// Behind the close button under the pointer, and the cross on it. Closing is red in every theme.
pub const CLOSE: Color32F = drawn(Color(0xE5484D));
pub const ON_CLOSE: Color32F = drawn(Color(0xFFFFFF));

/// The way the graphics card wants it.
pub const fn drawn(Color(rgb): Color) -> Color32F {
    Color32F::new(channel(rgb, 16), channel(rgb, 8), channel(rgb, 0), 1.0)
}

const fn channel(rgb: u32, shift: u32) -> f32 {
    ((rgb >> shift) & 0xFF) as f32 / 255.0
}

/// Halfway between the accent and this colour.
pub fn soft_accent(theme: &Theme, other: Color) -> Color32F {
    let half = |one: f32, other: f32| (one + other) / 2.0;
    let (accent, other) = (drawn(theme.accent), drawn(other));
    Color32F::new(half(accent.r(), other.r()), half(accent.g(), other.g()), half(accent.b(), other.b()), 1.0)
}

/// A title bar. Without the keyboard it's a bit darker.
pub fn bar(theme: &Theme, in_use: bool) -> Color32F {
    let (surface, part) = (drawn(theme.surface), if in_use { 1.0 } else { 0.72 });
    Color32F::new(surface.r() * part, surface.g() * part, surface.b() * part, 1.0)
}

pub fn text_on_bar(theme: &Theme, in_use: bool) -> Color32F {
    drawn(if in_use { theme.text } else { theme.text_dim })
}

/// Behind a button under the pointer: a little of the text's colour, so you see it on any surface.
pub fn hover(theme: &Theme) -> Color32F {
    let text = drawn(theme.text);
    Color32F::new(text.r(), text.g(), text.b(), 0.12)
}
