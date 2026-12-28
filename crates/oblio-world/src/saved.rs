use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    DesktopNumber, Edges, Place, World,
    desktops::{Desktop, Desktops},
    order::{Minimised, Used},
    returning::Returning,
    state::State,
    tiles::{Tile, Tiles},
    windows::{Window, Windows},
};

/// The world as it's written down for after a restart. What isn't in here, we hear again anyway.
///
/// The next compositor can be newer or older than this one, and it has to read this too. So a new field needs a default, and an old one
/// stays. `tests/saved.json` is what an older one wrote.
#[derive(Serialize, Deserialize)]
pub(crate) struct Saved {
    windows: Vec<SavedWindow>,
    next_id: u64,
    /// The one you used last at the end, and the same for the minimised ones.
    recent: Vec<u64>,
    minimised: Vec<u64>,
    /// The ones of those that went away to show the desktop.
    #[serde(default)]
    away_together: Vec<u64>,
    /// The one on screen.
    desktop: DesktopNumber,
    desktops: BTreeMap<DesktopNumber, SavedDesktop>,
}

/// Written out field by field, so that nothing here changes when a window inside gets another form.
#[derive(Serialize, Deserialize)]
struct SavedWindow {
    id: u64,
    process: i32,
    app: String,
    title: String,
    owner: Option<u64>,
    draws_its_own_bar: bool,
    desktop: DesktopNumber,
    floats_at: Place,
    pulled: Edges,
    /// Only for an older compositor. We ask the tiles.
    #[serde(default)]
    tiled: bool,
    maximised: bool,
    fullscreen: bool,
}

#[derive(Serialize, Deserialize)]
struct SavedDesktop {
    tiles_new_windows: bool,
    tiles: SavedTiles,
}

#[derive(Serialize, Deserialize)]
struct SavedTiles {
    all: Option<Tile>,
    /// The one that was there first at the start.
    order: Vec<u64>,
    /// Only for an older compositor.
    #[serde(default)]
    rearranged: u32,
}

impl From<World> for Saved {
    fn from(world: World) -> Self {
        let state = world.into_state();
        let save_window = |window: &Window| SavedWindow {
            id: window.id(),
            process: window.process,
            app: window.app.clone(),
            title: window.title.clone(),
            owner: window.owner(),
            draws_its_own_bar: window.draws_its_own_bar,
            desktop: window.desktop,
            floats_at: window.floats_at,
            pulled: window.pulled,
            tiled: state.is_tiled(window.id()),
            maximised: window.maximised,
            fullscreen: window.fullscreen,
        };
        let (windows, next_id) = (state.windows.iter().map(save_window).collect(), state.windows.next_id());
        let State { used, minimised, desktops, .. } = state;
        let (minimised, away_together) = minimised.into_lists();
        let (desktop, desktops) = desktops.into_parts();
        let save = |desktop: Desktop| {
            let (all, order) = desktop.tiles().clone().into_parts();
            let tiles = SavedTiles { all, order, rearranged: 0 };
            SavedDesktop { tiles_new_windows: desktop.tiles_new_windows, tiles }
        };
        Self {
            windows,
            next_id,
            recent: used.into_list(),
            minimised,
            away_together,
            desktop,
            desktops: desktops.into_iter().map(|(number, desktop)| (number, save(desktop))).collect(),
        }
    }
}

impl From<Saved> for World {
    fn from(saved: Saved) -> Self {
        let mut state = State::new();
        let read_window = |saved: SavedWindow| {
            let mut window = Window::new(saved.id);
            window.process = saved.process;
            (window.app, window.title) = (saved.app, saved.title);
            window.draws_its_own_bar = saved.draws_its_own_bar;
            window.returning = Some(Returning::Awaited);
            (window.desktop, window.floats_at, window.pulled) = (saved.desktop, saved.floats_at, saved.pulled);
            (window.maximised, window.fullscreen) = (saved.maximised, saved.fullscreen);
            (window, saved.owner)
        };
        state.windows = Windows::from_before(saved.windows.into_iter().map(read_window).collect(), saved.next_id);
        state.used = Used::from_before(saved.recent, |id| state.windows.get(id).is_some());
        state.minimised = Minimised::from_before(saved.minimised, &saved.away_together);
        let read = |saved: SavedDesktop| {
            Desktop::from_before(saved.tiles_new_windows, Tiles::from_before(saved.tiles.all, saved.tiles.order))
        };
        let desktops = saved.desktops.into_iter().map(|(number, desktop)| (number, read(desktop))).collect();
        state.desktops = Desktops::from_before(saved.desktop, desktops);
        Self::of(state)
    }
}
