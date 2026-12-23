use crate::{Edges, Place};

/// Something that has its own spot on the screen and isn't a window: a bar, a dock, the wallpaper.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Panel {
    /// The edges of the screen it sticks to. Without any it's in the middle, and between two opposite ones too.
    pub edges: Edges,
    /// How big it is. 0 is as wide or tall as fits between its edges.
    pub size: (i32, i32),
    pub margin: Margin,
    pub keeps: Keeps,
    /// Can you see it already? Before that, nothing moves out of its way.
    pub drawn: bool,
}

/// How far it stays away from the edges it sticks to, in pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Margin {
    pub left: i32,
    pub right: i32,
    pub top: i32,
    pub bottom: i32,
}

/// The room a panel keeps for itself.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Keeps {
    /// This many pixels from its edge, besides its margin. Windows and other panels stay out of them.
    Room(i32),
    /// None, but it stays out of the room of others.
    #[default]
    Nothing,
    /// None, and it goes under or over the others, like a wallpaper.
    NothingAndIgnoresOthers,
}

/// The one edge that a panel keeps room at. In a corner or in the middle, it isn't clear which that would be.
#[derive(Clone, Copy, PartialEq)]
enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

impl Panel {
    fn side(&self) -> Option<Side> {
        let Edges { left, right, top, bottom } = self.edges;
        match (left != right, top != bottom) {
            (true, false) => Some(if left { Side::Left } else { Side::Right }),
            (false, true) => Some(if top { Side::Top } else { Side::Bottom }),
            _ => None,
        }
    }

    fn place(&self, room: Place) -> Place {
        let Self { edges, size, margin, .. } = self;
        let (x, width) = along((room.x, room.width), size.0, (edges.left, margin.left), (edges.right, margin.right));
        let (y, height) = along((room.y, room.height), size.1, (edges.top, margin.top), (edges.bottom, margin.bottom));
        Place { x, y, width, height }
    }

    /// What's left of the room next to this panel. One that would leave nothing gets nothing: windows go under or over it then.
    fn leaves(&self, side: Side, keeps: i32, room: Place) -> Place {
        let Place { mut x, mut y, mut width, mut height } = room;
        match side {
            Side::Left => (x, width) = (x + keeps + self.margin.left, width - keeps - self.margin.left),
            Side::Right => width -= keeps + self.margin.right,
            Side::Top => (y, height) = (y + keeps + self.margin.top, height - keeps - self.margin.top),
            Side::Bottom => height -= keeps + self.margin.bottom,
        }
        if width > 0 && height > 0 { Place { x, y, width, height } } else { room }
    }
}

/// Where something of this size goes in one direction, and how long it is. Near is left or top, far is right or bottom: whether
/// it sticks to that edge, and its margin there.
fn along((start, length): (i32, i32), size: i32, near: (bool, i32), far: (bool, i32)) -> (i32, i32) {
    let margin = |(sticks, margin): (bool, i32)| if sticks { margin } else { 0 };
    let start = start + margin(near);
    let free = length - margin(near) - margin(far);
    let size = if size == 0 { free.max(1) } else { size };
    match (near.0, far.0) {
        (true, false) => (start, size),
        (false, true) => (start + free - size, size),
        _ => (start + (free - size) / 2, size),
    }
}

/// Where every panel goes, and the room that's left for windows. The ones at the top and bottom come first, and the ones on the
/// sides fit between them.
pub fn arrange(screen: Place, panels: &[Panel]) -> (Vec<Place>, Place) {
    let mut room = screen;
    let mut places = vec![screen; panels.len()];
    let keeps_room = |panel: &Panel| match (panel.keeps, panel.side()) {
        (Keeps::Room(pixels), Some(side)) => Some((side, pixels)),
        _ => None,
    };
    for sides in [[Side::Top, Side::Bottom], [Side::Left, Side::Right]] {
        for (panel, place) in panels.iter().zip(&mut places) {
            if let Some((side, pixels)) = keeps_room(panel).filter(|(side, _)| sides.contains(side)) {
                *place = panel.place(room);
                if panel.drawn {
                    room = panel.leaves(side, pixels, room);
                }
            }
        }
    }
    for (panel, place) in panels.iter().zip(&mut places).filter(|(panel, _)| keeps_room(panel).is_none()) {
        *place = panel.place(if panel.keeps == Keeps::NothingAndIgnoresOthers { screen } else { room });
    }
    (places, room)
}
