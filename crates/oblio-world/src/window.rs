use crate::{Edges, Place};

pub struct Window {
    pub id: u64,
    pub app: String,
    /// Some apps draw a title bar themselves.
    pub draws_its_own_bar: bool,
    /// Its app has drawn it, so there's something to see.
    pub drawn: bool,
    /// The desktop it's on: 1, 2, 3...
    pub desktop: u64,
    /// Where it floats, also while it's tiled, maximised or fullscreen. Ask `World::place` for where to show it.
    pub place: Place,
    /// The edges you pulled last. The opposite ones stay still.
    pub pulled: Edges,
    pub maximised: bool,
    /// Goes before maximised. After it, the window is what it was.
    pub fullscreen: bool,
}
