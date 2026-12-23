/// How a window fills the screen.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Shape {
    /// It doesn't: it has its own place and size.
    #[default]
    Normal,
    /// The whole screen, with its border and title bar.
    Maximised,
    /// The whole screen, and only the app.
    Fullscreen,
}

impl Shape {
    pub fn fills_the_screen(self) -> bool {
        self != Self::Normal
    }
}
