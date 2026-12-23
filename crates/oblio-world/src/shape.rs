/// How much of the screen a window fills.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Shape {
    /// It doesn't: it has its own place and size.
    #[default]
    Normal,
    /// It shares the room with the other tiled windows.
    Tiled,
    /// All the room that the panels leave, with its border and title bar.
    Maximised,
    /// The whole screen, over the panels too, and only the app.
    Fullscreen,
}

impl Shape {
    pub fn fills_the_screen(self) -> bool {
        matches!(self, Self::Maximised | Self::Fullscreen)
    }

    /// Only then a window follows its app, which may round its size. In any other shape its place is what it is, and the app's
    /// picture has to fit.
    pub fn has_its_own_size(self) -> bool {
        self == Self::Normal
    }
}
