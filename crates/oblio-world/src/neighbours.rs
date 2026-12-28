use std::f64::consts::PI;

use serde::{Deserialize, Serialize};

use crate::{Place, Shape, Side, state::State};

/// A floating window is on that side when it's at most this far from straight ahead. Every window is on some side of another.
const AHEAD: f64 = 0.3 * PI;

/// The way you went with the arrows while you held the key. Letting go of it, or using a window in another way, ends it.
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Path {
    here: Stop,
    /// Where you came from, and to which side you went there. The last one at the end.
    steps: Vec<(Stop, Side)>,
}

/// A window on the path.
#[derive(Clone, Copy, Serialize, Deserialize)]
struct Stop {
    window: u64,
    /// Where it was then.
    place: Place,
    /// The line you followed to get here, and whether that goes sideways. You stay on it until you turn.
    line: Option<(i32, bool)>,
}

impl Path {
    /// Are you still where it went, and is the window before that still there too?
    fn fits(&self, here: (u64, Place), others: &[(u64, Place)]) -> bool {
        let is = |stop: &Stop| (stop.window, stop.place);
        is(&self.here) == here && self.steps.last().is_none_or(|(from, _)| others.contains(&is(from)))
    }
}

// Going from window to window with the arrows: straight ahead, from the middle of the window in use. Everything here is turned
// first, so that "ahead" is always to the right.
impl State {
    /// Use the window on this side of the one in use. If you just came from there, you go back. From a tile you go to a tile, and
    /// from a floating window to a floating one. If there's nothing, you stay. Only windows that you can see count.
    pub(crate) fn use_neighbour(&mut self, side: Side) {
        if let Some(path) = self.path_to(side) {
            self.use_window(path.here.window);
            self.path = Some(path);
        }
    }

    /// The windows that the arrows would take you to now.
    pub fn within_reach(&self) -> Vec<u64> {
        let sides = [Side::Left, Side::Right, Side::Top, Side::Bottom];
        sides.into_iter().filter_map(|side| Some(self.path_to(side)?.here.window)).collect()
    }

    /// The path after one more step to this side, if there's a window.
    fn path_to(&self, side: Side) -> Option<Path> {
        let window = self.last_used()?;
        let place = self.place_to_go(window)?;
        let others = self.others_like(window);
        let path = self.path.clone().filter(|path| path.fits((window, place), &others));
        let mut path = path.unwrap_or_else(|| Path { here: Stop { window, place, line: None }, steps: Vec::new() });

        let back = path.steps.last().filter(|(_, went)| *went == side.opposite());
        if let Some((from, _)) = back.copied() {
            path.steps.pop();
            path.here = from;
        } else {
            let next = self.straight_ahead(path.here, side, &others)?;
            path.steps.push((path.here, side));
            path.here = next;
        }
        Some(path)
    }

    /// You let go of the key: the next arrow starts from the middle of the window in use, or resizes it from the right or the bottom.
    pub(crate) fn end_path(&mut self) {
        self.path = None;
        self.arrow_edges = None;
    }

    /// The other windows that you can see, tiled or floating like this one, and their places.
    fn others_like(&self, window: u64) -> Vec<(u64, Place)> {
        let floats = |id: u64| self.shape(id) == Shape::Normal;
        let others = self.visible().into_iter().filter(|id| *id != window && floats(*id) == floats(window));
        others.filter_map(|id| Some((id, self.place_to_go(id)?))).collect()
    }

    fn straight_ahead(&self, here: Stop, side: Side, others: &[(u64, Place)]) -> Option<Stop> {
        let from = here.place.turned(side);
        let at =
            here.line.filter(|(_, sideways)| *sideways == side.is_sideways()).map_or(from.middle().1, |(at, _)| at);
        let there = others.iter().map(|(id, place)| (*id, place.turned(side)));
        let floats = self.shape(here.window) == Shape::Normal;
        let (window, to) = if floats { next_floating(from, at, there) } else { self.next_tile(from, at, there) }?;
        let place = others.iter().find(|(id, _)| *id == window)?.1;
        Some(Stop { window, place, line: Some((goes_on(at, from, to), side.is_sideways())) })
    }

    /// A tile counts where it's going, and a floating window as big as its app drew it.
    fn place_to_go(&self, id: u64) -> Option<Place> {
        self.shown(id).filter(|_| self.shape(id) == Shape::Normal).or(self.place(id))
    }

    /// Of the tiles that touch this one there, the one that the line runs into. In the gap between two, it's the first. If only
    /// something empty is there, it's the next one after that, and of several the one nearest to the line.
    fn next_tile(&self, from: Place, at: i32, others: impl Iterator<Item = (u64, Place)>) -> Option<(u64, Place)> {
        let gap = self.choices.sizes.inner_gap;
        let ahead: Vec<_> = others.filter(|(_, tile)| tile.x >= from.x + from.width).collect();
        let touches = |tile: &Place| tile.x == from.x + from.width + gap && shared(from, *tile).is_some();
        let touching = ahead.iter().filter(|(_, tile)| touches(tile));
        let next = touching.filter(|(_, tile)| at < tile.y + tile.height + gap.max(1)).min_by_key(|(_, tile)| tile.y);
        let aside = |tile: &Place| (tile.y - at).max(at - tile.y - tile.height).max(0);
        next.or_else(|| ahead.iter().min_by_key(|(_, tile)| (shared(from, *tile).is_none(), tile.x, aside(tile))))
            .copied()
    }
}

/// The nearest floating window ahead, from the line to its middle. The more it's to the side, the further away it counts.
fn next_floating(from: Place, at: i32, others: impl Iterator<Item = (u64, Place)>) -> Option<(u64, Place)> {
    let there = others.filter_map(|(id, place)| {
        let to = place.middle();
        let (ahead, aside) = (f64::from(to.0 - from.middle().0), f64::from((to.1 - at).abs()));
        (ahead > 0.0 && aside.atan2(ahead) < AHEAD).then_some((ahead + aside + aside * aside / ahead, (id, place)))
    });
    there.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, next)| next)
}

/// Where the line goes on in the next window. If it doesn't go through that, it moves to the middle of what they share.
fn goes_on(at: i32, from: Place, to: Place) -> i32 {
    if (to.y..to.y + to.height).contains(&at) {
        return at;
    }
    shared(from, to).map_or(to.middle().1, |(start, end)| (start + end) / 2)
}

/// From where to where they're next to each other.
fn shared(one: Place, other: Place) -> Option<(i32, i32)> {
    let (start, end) = (one.y.max(other.y), (one.y + one.height).min(other.y + other.height));
    (start < end).then_some((start, end))
}
