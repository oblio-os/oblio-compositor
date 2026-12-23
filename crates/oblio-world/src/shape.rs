/// How much of the screen a window fills.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Shape {
    /// It doesn't: it has its own place and size.
    #[default]
    Normal,
    /// All the room that the panels leave, with its border and title bar.
    Maximised,
    /// The whole screen, over the panels too, and only the app.
    Fullscreen,
}

impl Shape {
    pub fn fills_the_screen(self) -> bool {
        self != Self::Normal
    }
}
