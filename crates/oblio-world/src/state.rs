use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    Choices, DesktopNumber, Place,
    desktops::Desktops,
    hand::Held,
    neighbours::Path,
    order::{Minimised, Used},
    resizing::ArrowEdges,
    tiles::Tiles,
    together::{Change, TilePlaces},
    windows::{Window, Windows},
};

/// Every fact about the desktop, and each of them only once. What follows from others isn't in here: you ask for it.
///
/// Everybody may look at it, but only `World` can change it: that way the rules always run after it.
#[derive(Clone, Serialize, Deserialize)]
pub struct State {
    pub(crate) choices: Choices,
    pub(crate) windows: Windows,
    /// Which windows are open, and in what order you used them.
    pub(crate) used: Used,
    pub(crate) minimised: Minimised,
    pub(crate) desktops: Desktops,
    /// The way you're going with the arrows.
    pub(crate) path: Option<Path>,
    /// The edges that you're moving with them.
    pub(crate) arrow_edges: Option<ArrowEdges>,
    /// What you hold with the mouse.
    pub(crate) held: Option<Held>,
    /// The tiles as you see them now.
    pub(crate) tiles_shown: TilePlaces,
    /// The size of the screen that they're on.
    pub(crate) shown_on: (i32, i32),
    /// What they're changing into, while that's going on.
    pub(crate) change: Option<Change>,
    /// The width and height of the screen.
    pub(crate) screen: (i32, i32),
    /// The part of it that panels leave for windows.
    pub(crate) window_space: Place,
}

impl State {
    pub(crate) fn new() -> Self {
        let screen = (1280, 800);
        Self {
            choices: Choices::default(),
            windows: Windows::new(),
            used: Used::default(),
            minimised: Minimised::default(),
            desktops: Desktops::from_before(DesktopNumber(1), BTreeMap::new()),
            path: None,
            arrow_edges: None,
            held: None,
            tiles_shown: TilePlaces::new(),
            shown_on: screen,
            change: None,
            screen,
            window_space: Place { x: 0, y: 0, width: screen.0, height: screen.1 },
        }
    }

    pub fn choices(&self) -> &Choices {
        &self.choices
    }

    pub(crate) fn window(&self, id: u64) -> Option<&Window> {
        self.windows.get(id)
    }

    pub(crate) fn window_mut(&mut self, id: u64) -> Option<&mut Window> {
        self.windows.get_mut(id)
    }

    /// The desktop a window is on, if there is such a window.
    pub fn desktop_of(&self, id: u64) -> Option<DesktopNumber> {
        self.window(id).map(|window| window.desktop)
    }

    /// How the desktop of this window is divided.
    pub(crate) fn tiles_of(&self, id: u64) -> Option<&Tiles> {
        Some(self.desktops.get(self.desktop_of(id)?).tiles())
    }

    pub(crate) fn tiles_of_mut(&mut self, id: u64) -> Option<&mut Tiles> {
        let desktop = self.desktop_of(id)?;
        Some(self.desktops.get_mut(desktop).tiles_mut())
    }

    /// Does it have a tile? Also while it's maximised or fullscreen, or minimised. Otherwise it floats.
    pub(crate) fn is_tiled(&self, id: u64) -> bool {
        self.tiles_of(id).is_some_and(|tiles| tiles.has(id))
    }
}
