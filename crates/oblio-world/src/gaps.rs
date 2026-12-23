/// The empty space around tiled windows, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gaps {
    /// Between two windows.
    pub inner: i32,
    /// Between the windows and the edge of their room: the screen, or a bar.
    pub outer: i32,
}

impl Default for Gaps {
    fn default() -> Self {
        Self { inner: 10, outer: 20 }
    }
}
