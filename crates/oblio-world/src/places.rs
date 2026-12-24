use crate::{Deal, Drawn, Edges, Fit, Frame, Panel, Place, Shape, World, panel, tiles::Space, window::Window};

/// No window gets smaller than this, or you couldn't grab it any more.
const SMALLEST: (i32, i32) = (160, 100);

/// How far the next new window is from one in the same place, and after how many it starts over.
const STEP: i32 = 30;
const STEPS: i32 = 6;

// Where everything is, in pixels.
impl World {
    /// The screen has this size, and these panels are on it. Returns where each of them goes.
    pub fn arrange(&mut self, screen: (i32, i32), panels: &[Panel]) -> Vec<Place> {
        let other_screen = self.screen != screen;
        self.screen = screen;
        let (places, left) = panel::arrange(self.screen(), panels);
        self.window_space = left;
        if other_screen {
            self.change_at_once();
        }
        places
    }

    /// The whole screen.
    pub fn screen(&self) -> Place {
        Place { x: 0, y: 0, width: self.screen.0, height: self.screen.1 }
    }

    /// Where windows can be: the part of the screen that bars and docks leave.
    pub fn window_space(&self) -> Place {
        self.window_space
    }

    /// Around the mouse, 60% x 65% of the window space, and all of it inside. If another window is exactly there, it's a step
    /// further, to the side with more room.
    pub(crate) fn new_place(&self, mouse: (i32, i32)) -> Place {
        let (space, middle) = (self.window_space, self.window_space.middle());
        let size = Place { x: 0, y: 0, width: space.width * 60 / 100, height: space.height * 65 / 100 };
        let first = size.around(mouse).within(space);
        let step = |mouse: i32, middle: i32| if mouse > middle { -STEP } else { STEP };
        let (right, down) = (step(mouse.0, middle.0), step(mouse.1, middle.1));
        let places = (0..STEPS).map(|n| Place { x: first.x + n * right, y: first.y + n * down, ..first });
        let floating = self.on_screen().into_iter().filter_map(|id| self.window(id)).filter(|window| !window.tiled);
        let taken: Vec<(i32, i32)> = floating.map(|window| (window.floats_at.x, window.floats_at.y)).collect();
        places.into_iter().find(|place| !taken.contains(&(place.x, place.y))).unwrap_or(first)
    }

    /// Where a window should be, in the shape it should have. On a smaller screen that can differ from its real place, which is
    /// kept.
    pub fn place(&self, id: u64) -> Option<Place> {
        let window = self.window(id)?;
        Some(self.place_in(window, window.shape()))
    }

    /// Where you see a window now, if you see it: in the shape its app drew last. A floating window has the size that its app drew. Any other
    /// window fills its place, whatever its app drew.
    pub fn shown(&self, id: u64) -> Option<Place> {
        let window = self.window(id)?;
        let Drawn { deal: Deal { frame, .. }, size } = window.drawn?;
        let place = match frame.shape {
            // Without a tile its app is late: it floats already, and has to draw for that.
            Shape::Tiled if window.tiled => self.tile_shown(id)?,
            Shape::Tiled => self.tile_shown(id).unwrap_or_else(|| self.floating(window)),
            shape => self.place_in(window, shape),
        };
        let follows = frame.shape.has_its_own_size();
        Some(if follows { place.with_size(frame.around(size), window.pulled) } else { place })
    }

    /// The place that goes with this shape.
    fn place_in(&self, window: &Window, shape: Shape) -> Place {
        match shape {
            Shape::Normal => self.floating(window),
            Shape::Tiled => self.tile(window.id).unwrap_or_else(|| self.floating(window)),
            Shape::Maximised => self.tiled_room(),
            Shape::Fullscreen => self.screen(),
        }
    }

    /// Where a window floats: moved over when you couldn't reach enough of it. What counts for that is the size its app drew.
    pub(crate) fn floating(&self, window: &Window) -> Place {
        let place = window.floats_at;
        let size = match window.drawn {
            Some(drawn) if drawn.deal.frame.shape.has_its_own_size() => drawn.deal.frame.around(drawn.size),
            _ => (place.width, place.height),
        };
        let real = place.with_size(size, window.pulled);
        let reachable = real.reachable(self.window_space);
        Place { x: place.x + reachable.x - real.x, y: place.y + reachable.y - real.y, ..place }
    }

    /// Where a window is when it's tiled.
    pub(crate) fn tile(&self, id: u64) -> Option<Place> {
        self.tiles_of(id)?.place(id, self.tiled_space(&self.tiled_with(id)))
    }

    /// Where the tiles are, all together.
    pub(crate) fn tiled_room(&self) -> Place {
        self.window_space.inside(self.sizes.outer_gap)
    }

    pub(crate) fn tiled_space<'a>(&self, windows: &'a [u64]) -> Space<'a> {
        Space { room: self.tiled_room(), gap: self.sizes.inner_gap, windows }
    }

    /// The tiled windows that take room on the desktop of this one, and this one itself: also when it doesn't yet, its tile has
    /// the size that it needs when it does.
    pub(crate) fn tiled_with(&self, id: u64) -> Vec<u64> {
        let desktop = self.desktop_of(id);
        let takes_room = |window: &&Window| {
            let fills = window.fills_its_tile() && !self.is_minimised(window.id);
            window.id == id || (fills && Some(window.desktop) == desktop)
        };
        self.windows().iter().filter(takes_room).map(|window| window.id).collect()
    }

    /// What a window's app should draw for.
    pub fn deal(&self, id: u64) -> Option<Deal> {
        if let Some(deal) = self.change.as_ref().and_then(|change| change.deals.get(&id)) {
            return Some(*deal);
        }
        // One without an app has nobody to draw it.
        let window = self.window(id).filter(|_| !self.is_awaited(id))?;
        let frame = self.frame(window);
        let room = frame.room(self.place(id)?, window.needs);
        Some(Deal { frame, room: (room.width, room.height) })
    }

    /// The frame that a window should have.
    fn frame(&self, window: &Window) -> Frame {
        let shape = window.shape();
        if shape == Shape::Fullscreen {
            return Frame { shape, border: 0, bar: 0 };
        }
        let bar = if self.has_title_bar(window.id) { self.sizes.title_bar } else { 0 };
        Frame { shape, border: self.sizes.border, bar }
    }

    /// The smallest a window may get: what its app needs, and never too small to grab.
    pub(crate) fn smallest(&self, id: u64) -> (i32, i32) {
        let (width, height) = self.window(id).map(|window| self.frame(window).around(window.needs)).unwrap_or_default();
        (width.max(SMALLEST.0), height.max(SMALLEST.1))
    }

    /// The frame you see around a window now. It fits the picture its app drew last.
    pub fn frame_shown(&self, id: u64) -> Option<Frame> {
        Some(self.window(id)?.drawn?.deal.frame)
    }

    /// Where the app's picture goes inside its window.
    pub fn fit(&self, id: u64) -> Option<Fit> {
        let window = self.window(id)?;
        let Drawn { deal: Deal { frame, room: drawn_for }, size } = window.drawn?;
        let room = frame.room(self.shown(id)?, window.needs);
        // A floating window is made around the app's picture, so that always fits.
        let exact = frame.shape.has_its_own_size();
        Some(if exact { Fit::exact((room.x, room.y)) } else { Fit::new(room, drawn_for, size) })
    }

    /// The window you see at this point, with everything we put around it.
    pub fn window_at(&self, x: i32, y: i32) -> Option<u64> {
        self.visible().into_iter().find(|id| self.shown(*id).is_some_and(|place| place.contains(x, y)))
    }

    /// The edges of a window you'd pull from this point. You can grab one from this far on both sides of the border, and from
    /// anywhere between two tiles.
    pub fn edges_at(&self, id: u64, x: i32, y: i32, area: i32) -> Option<Edges> {
        let frame = self.frame_shown(id)?;
        let outside = if frame.shape == Shape::Tiled { area.max((self.sizes.inner_gap + 1) / 2) } else { area };
        self.shown(id)?.edges_at(x, y, frame.border + area, outside)?.and(self.edges_to_pull(id))
    }

    /// The edges you can pull: all of a floating window, and those between two tiles. None while the app still has to draw the
    /// shape it should have: then you'd pull at something else than what you see.
    pub fn edges_to_pull(&self, id: u64) -> Edges {
        let Some(window) = self.window(id).filter(|window| window.drawn_shape() == Some(window.shape())) else {
            return Edges::default();
        };
        match (window.shape(), self.tiles_of(id)) {
            (Shape::Normal, _) => Edges::ALL,
            (Shape::Tiled, Some(tiles)) => tiles.shared_edges(id, &self.tiled_with(id)),
            _ => Edges::default(),
        }
    }
}
