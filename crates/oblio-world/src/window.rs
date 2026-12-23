use crate::Place;

pub struct Window {
    pub id: u64,
    pub app: String,
    /// The desktop it's on: 1, 2, 3...
    pub desktop: u64,
    /// Its real place. Ask `World::place` for where to show it.
    pub place: Place,
}
