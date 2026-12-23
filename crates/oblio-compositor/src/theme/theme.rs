use smithay::backend::renderer::Color32F;

/// How Oblio looks. What you can change yourself is in the settings.
pub struct Theme {
    pub background: Color32F,
    /// The title bar, for windows that have one.
    pub bar_height: i32,
    pub bar_in_use: Color32F,
    pub bar: Color32F,
    /// Behind a button under the pointer. Close has its own.
    pub hover: Color32F,
    pub close: Color32F,
    pub close_text: Color32F,
    pub text: Color32F,
    pub text_dim: Color32F,
    /// The first one that's installed.
    pub fonts: &'static [&'static str],
}

pub const MAIN_DARK: Theme = Theme {
    background: hex(0x1A1C26),
    bar_height: 32,
    bar_in_use: hex(0x1C1C20),
    bar: hex(0x141417),
    hover: Color32F::new(1.0, 1.0, 1.0, 0.12),
    close: hex(0xE5484D),
    close_text: hex(0xFFFFFF),
    text: hex(0xF2F2F5),
    text_dim: hex(0x9B9BA5),
    fonts: &["SF Pro", "Inter"],
};

pub const fn hex(rgb: u32) -> Color32F {
    Color32F::new(channel(rgb, 16), channel(rgb, 8), channel(rgb, 0), 1.0)
}

const fn channel(rgb: u32, shift: u32) -> f32 {
    ((rgb >> shift) & 0xFF) as f32 / 255.0
}
