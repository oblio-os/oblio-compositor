/// What the desktop itself takes, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sizes {
    /// How thick the border around every window is.
    pub border: i32,
    /// How tall a title bar is.
    pub title_bar: i32,
    /// The empty space between two tiled windows.
    pub inner_gap: i32,
    /// The empty space between the tiled windows and the edge of their room: the screen, or a bar.
    pub outer_gap: i32,
}

impl Default for Sizes {
    fn default() -> Self {
        Self { border: 2, title_bar: 32, inner_gap: 10, outer_gap: 20 }
    }
}
