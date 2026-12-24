use smithay::backend::renderer::Color32F;

/// How everything looks that Oblio draws itself: [theme] in the settings. The shell uses the same values.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    /// Everything that stands out.
    pub accent: Color32F,
    /// Behind everything.
    pub background: Color32F,
    /// What title bars are made of, and the text on them.
    pub surface: Color32F,
    pub text: Color32F,
    pub text_dim: Color32F,
    pub font: String,
    pub text_size: i32,
}

/// Behind the close button under the pointer, and the cross on it. Closing is red in every theme.
pub const CLOSE: Color32F = hex(0xE5484D);
pub const ON_CLOSE: Color32F = hex(0xFFFFFF);

impl Default for Theme {
    fn default() -> Self {
        Self {
            accent: hex(0xE6C784),
            background: hex(0x2B3A55),
            surface: hex(0x1C1C20),
            text: hex(0xF2F2F5),
            text_dim: hex(0x9B9BA5),
            font: String::from("Inter"),
            text_size: 13,
        }
    }
}

impl Theme {
    /// Halfway between the accent and this colour.
    pub fn soft_accent(&self, other: Color32F) -> Color32F {
        let half = |one: f32, other: f32| (one + other) / 2.0;
        let accent = self.accent;
        Color32F::new(half(accent.r(), other.r()), half(accent.g(), other.g()), half(accent.b(), other.b()), 1.0)
    }

    /// A title bar. Without the keyboard it's a bit darker.
    pub fn bar(&self, in_use: bool) -> Color32F {
        let part = if in_use { 1.0 } else { 0.72 };
        Color32F::new(self.surface.r() * part, self.surface.g() * part, self.surface.b() * part, 1.0)
    }

    pub fn text_on_bar(&self, in_use: bool) -> Color32F {
        if in_use { self.text } else { self.text_dim }
    }

    /// Behind a button under the pointer: a little of the text's colour, so you see it on any surface.
    pub fn hover(&self) -> Color32F {
        Color32F::new(self.text.r(), self.text.g(), self.text.b(), 0.12)
    }
}

pub const fn hex(rgb: u32) -> Color32F {
    Color32F::new(channel(rgb, 16), channel(rgb, 8), channel(rgb, 0), 1.0)
}

const fn channel(rgb: u32, shift: u32) -> f32 {
    ((rgb >> shift) & 0xFF) as f32 / 255.0
}
