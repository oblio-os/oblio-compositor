use serde::{Deserialize, Serialize};

use crate::{Deal, DesktopNumber, Drawn, Edges, Place, Shape, returning::Returning};

/// What the world knows about a window.
#[derive(Serialize, Deserialize)]
pub(crate) struct Window {
    pub id: u64,
    /// The number that the system gave its app. It keeps that when we restart.
    pub process: i32,
    /// The name of its app. Empty until the app has said it.
    pub app: String,
    /// What it's called now. After a restart, this says which one it is.
    pub title: String,
    /// The window it belongs to, if it's a dialog.
    pub owner: Option<u64>,
    /// Some apps draw a title bar themselves.
    pub draws_its_own_bar: bool,
    /// The smallest size its app can still use.
    #[serde(skip)]
    pub needs: (i32, i32),
    /// Nothing until its app has drawn something.
    #[serde(skip)]
    pub drawn: Option<Drawn>,
    /// Its app has a new picture for this, and it waits until others are ready too.
    #[serde(skip)]
    pub ready: Option<Deal>,
    /// Others waited for its app in vain. They don't wait again until it draws.
    #[serde(skip)]
    pub late: bool,
    /// It was there before a restart, and its app hasn't drawn it again yet.
    #[serde(skip, default = "Returning::at_first")]
    pub returning: Option<Returning>,
    /// The one it's on.
    pub desktop: DesktopNumber,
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

    /// Does it take room from the other tiles? A new one only does when there's something to see of it. One that
    /// comes back always does: then the others don't have to change their size twice.
    pub fn fills_its_tile(&self) -> bool {
        self.tiled && (self.drawn.is_some() || self.ready.is_some() || self.returning.is_some())
    }
}
