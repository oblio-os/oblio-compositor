use serde::{Deserialize, Serialize};

use crate::{
    Edges, Place, Shape, Side,
    state::State,
    tiles::{Pull, Tiles},
};

/// How far an edge goes each time, in pixels.
const STEP: i32 = 40;

/// The edges that you're moving with the arrows. They stay the same until you let go of our key, so that the opposite arrow takes back
/// what you did.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct ArrowEdges {
    window: u64,
    /// The tiles just after it. When they're something else now, you start again.
    made: Option<Tiles>,
    /// Is it the right one, and not the left? Nothing until you moved one of them.
    right: Option<bool>,
    /// The same for the bottom one.
    bottom: Option<bool>,
    /// To which side you went each time, and the tiles before that. The last one at the end.
    steps: Vec<(Side, Tiles)>,
}

// Resizing with the arrows. It's the same as pulling that edge with the mouse: what's behind it says whether another tile gets the
// room, or nobody.
impl State {
    /// Move an edge of a window to this side: the right or the bottom one. If that one is at the edge of the screen and the opposite
    /// one isn't, it's the opposite one. So between two tiles the line always goes where the arrow points, whichever you're using. If
    /// both are, it's the one that can go that way.
    ///
    /// While you hold the arrow, an edge stops at the edge of the screen. Or else the window would get bigger first, and then smaller
    /// from the other side. Only when you press it again, the opposite edge goes that way.
    ///
    /// If your last step was the opposite one, a tile takes that back: then everything is exactly as it was.
    pub(crate) fn resize(&mut self, id: u64, side: Side, held: bool) {
        match self.shape(id) {
            Shape::Normal => self.resize_floating(id, side),
            Shape::Tiled => self.resize_tile(id, side, held),
            Shape::Maximised | Shape::Fullscreen => {}
        }
    }

    fn resize_tile(&mut self, id: u64, side: Side, held: bool) {
        let Some(tile) = self.tile(id) else { return };
        let (lines, sideways) = (self.lines(id), side.is_sideways());
        let (near, far) = if sideways { (lines.left, lines.right) } else { (lines.top, lines.bottom) };

        let fresh = ArrowEdges { window: id, made: None, right: None, bottom: None, steps: Vec::new() };
        let goes_on = |arrow: &ArrowEdges| arrow.window == id && arrow.made.as_ref() == self.tiles_of(id);
        let mut arrow = self.arrow_edges.clone().filter(goes_on).unwrap_or(fresh);
        arrow.made = None;
        if let Some((_, before)) = arrow.steps.pop_if(|(went, _)| *went == side.opposite()) {
            self.arrow_edges = Some(arrow);
            self.tiles_of_mut(id).into_iter().for_each(|tiles| *tiles = before.clone());
            return;
        }
        arrow.steps.extend(self.tiles_of(id).map(|tiles| (side, tiles.clone())));
        let last = if sideways { &mut arrow.right } else { &mut arrow.bottom };
        let to_far = matches!(side, Side::Right | Side::Bottom);
        let mut is_far = last.unwrap_or(if far || near { far } else { !to_far });
        let at_the_end = is_far == to_far && !(if is_far { far } else { near });
        is_far ^= at_the_end && !held;
        *last = Some(is_far);
        self.arrow_edges = Some(arrow);

        // Away from the edge of the screen it goes far enough for another window at once. Less than that would be a strip that nothing
        // fits in.
        let smallest = self.choices.sizes.smallest;
        let smallest = if sideways { smallest.0 } else { smallest.1 };
        let has_line = if is_far { far } else { near };
        let step = if has_line { STEP } else { STEP.max(smallest + self.choices.sizes.inner_gap) };
        let by = if to_far { step } else { -step };
        let edges = Edges {
            left: sideways && !is_far,
            right: sideways && is_far,
            top: !sideways && !is_far,
            bottom: !sideways && is_far,
        };
        self.pull_tile(id, tile, edges, if sideways { (by, 0) } else { (0, by) });
    }

    /// What the arrows made isn't known before the rules ran, so this is one of them. A step where nothing moved doesn't count.
    pub(crate) fn arrows_know_the_tiles_they_made(&mut self) {
        let Some(mut arrow) = self.arrow_edges.take() else { return };
        if arrow.made.is_none() {
            arrow.made = self.tiles_of(arrow.window).cloned();
            arrow.steps.pop_if(|(_, before)| Some(&*before) == arrow.made.as_ref());
        }
        // Without its window, there's nothing to go on with.
        self.arrow_edges = arrow.made.is_some().then_some(arrow);
    }

    /// A floating window goes on until the edge of the window space.
    fn resize_floating(&mut self, id: u64, side: Side) {
        let (Some(from), space) = (self.place(id), self.window_space()) else { return };
        let left = |room: i32| STEP.min(room.max(0));
        let (edges, by) = match side {
            Side::Left => (Edges { right: true, ..Edges::default() }, (-STEP, 0)),
            Side::Right => (Edges { right: true, ..Edges::default() }, (left(from.left_until(space)), 0)),
            Side::Top => (Edges { bottom: true, ..Edges::default() }, (0, -STEP)),
            Side::Bottom => {
                let room = from.turned(side).left_until(space.turned(side));
                (Edges { bottom: true, ..Edges::default() }, (0, left(room)))
            }
        };
        self.pull_window(id, from, edges, by);
    }

    /// Move the lines between a tile and what's next to it, or its own edge when there's nothing.
    pub(crate) fn pull_tile(&mut self, id: u64, from: Place, edges: Edges, by: (i32, i32)) {
        let Some(sharing) = self.sharing_with(id) else { return };
        let Some(all) = self.tiles_of_mut(id) else { return };
        let (x, y) = (from.x + by.0, from.y + by.1);
        for (pulled, sideways, far, to) in [
            (edges.left, true, false, x),
            (edges.right, true, true, x + from.width),
            (edges.top, false, false, y),
            (edges.bottom, false, true, y + from.height),
        ] {
            if pulled {
                all.pull(Pull { window: id, sideways, far, to }, sharing.space());
            }
        }
    }
}
