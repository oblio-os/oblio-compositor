use crate::{Drawn, Edges, Place, Shape};

/// What the world knows about a window.
pub(crate) struct Window {
    pub id: u64,
    /// The name of its app. Empty until the app has said it.
    pub app: String,
    /// Some apps draw a title bar themselves.
    pub draws_its_own_bar: bool,
    /// The smallest size its app can still use.
    pub needs: (i32, i32),
    /// Nothing until its app has drawn something.
    pub drawn: Option<Drawn>,
    /// The desktop it's on: 1, 2, 3...
    pub desktop: u64,
    /// Its place and size when it floats. It's kept while the window is tiled, maximised or fullscreen.
    pub floats_at: Place,
    /// The edges you pulled last. The opposite ones stay still.
    pub pulled: Edges,
    /// It has a tile, and otherwise it floats. Also while it's maximised or fullscreen.
    pub tiled: bool,
    pub maximised: bool,
    /// Goes before maximised. After it, the window is what it was.
    pub fullscreen: bool,
}

impl Window {
    /// The shape it should have.
    pub fn shape(&self) -> Shape {
        match self {
            Self { fullscreen: true, .. } => Shape::Fullscreen,
            Self { maximised: true, .. } => Shape::Maximised,
            Self { tiled: true, .. } => Shape::Tiled,
            _ => Shape::Normal,
        }
    }

    /// The shape you see now.
    pub fn drawn_shape(&self) -> Option<Shape> {
        self.drawn.map(|drawn| drawn.deal.frame.shape)
    }

    /// Others only make room when its app has drawn it as a tile, and take it back when it's drawn as something else. So you
    /// never see an empty hole. What's behind a window that fills the screen, you don't see at all.
    pub fn fills_its_tile(&self) -> bool {
        match self.drawn_shape() {
            None | Some(Shape::Normal) => false,
            Some(Shape::Tiled) => true,
            Some(Shape::Maximised | Shape::Fullscreen) => self.tiled,
        }
    }
}
