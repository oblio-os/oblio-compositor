use std::collections::{BTreeMap, BTreeSet};

use crate::{Deal, DesktopNumber, Place, Shape, World};

/// The desktop and the place of every tile.
pub(crate) type TilePlaces = BTreeMap<u64, (DesktopNumber, Place)>;

/// Tiles that are about to change. Every app draws at its own pace, so what you see stays as it was until all of them are ready.
/// Then everything changes in one picture, and you never see a hole, an overlap or a stretched window.
pub(crate) struct Change {
    tiles: TilePlaces,
    /// What each app in it draws for. That stays the same until the change is over, whatever you do in the meantime. What you
    /// want by then is the next change.
    pub deals: BTreeMap<u64, Deal>,
}

impl World {
    /// Should the tiles be something else than what you see? Then a change starts, unless one is still going on.
    pub fn start_change(&mut self) -> bool {
        let tiles = self.tiles_wanted();
        if self.change.is_some() || tiles == self.tiles_shown {
            return false;
        }
        let windows: BTreeSet<u64> = tiles.keys().chain(self.tiles_shown.keys()).copied().collect();
        let deals = windows.into_iter().filter_map(|id| Some((id, self.deal(id)?))).collect();
        self.change = Some(Change { tiles, deals });
        true
    }

    /// Does this window change together with others now?
    pub fn is_changing(&self, id: u64) -> bool {
        self.change.as_ref().is_some_and(|change| change.deals.contains_key(&id))
    }

    /// An app has a picture for this deal. Returns whether it has to wait for others before you may see it.
    pub fn has_ready(&mut self, id: u64, deal: Deal) -> bool {
        let Some(window) = self.window_mut(id) else { return false };
        (window.ready, window.late) = (Some(deal), false);
        // A new tile waits until there's a place for it.
        self.is_changing(id) || (deal.frame.shape == Shape::Tiled && !self.tiles_shown.contains_key(&id))
    }

    /// Can you see the change now? Nobody waits for an app that you can't see, or that was too late the last time.
    pub fn change_is_ready(&self) -> bool {
        self.change.as_ref().is_none_or(|change| self.not_ready(change).is_empty())
    }

    /// From now on you see the new tiles, also when some app isn't ready. Returns the windows that changed.
    pub fn show_change(&mut self) -> Vec<u64> {
        let Some(change) = self.change.take() else { return Vec::new() };
        for id in self.not_ready(&change) {
            self.window_mut(id).into_iter().for_each(|window| window.late = true);
        }
        self.tiles_shown = change.tiles;
        let changed: Vec<u64> = change.deals.into_keys().collect();
        for id in &changed {
            self.window_mut(*id).into_iter().for_each(|window| window.ready = None);
        }
        changed
    }

    /// Closed or minimised windows on this desktop whose tile is still there. You keep seeing them until it's filled.
    pub fn leaving(&self) -> Vec<u64> {
        let on_screen = self.on_screen();
        let tiles =
            self.tiles_shown.iter().filter(|(id, (desktop, _))| *desktop == self.desktop && !on_screen.contains(id));
        tiles.map(|(id, _)| *id).collect()
    }

    /// Where you see a tile, also of a window that's leaving.
    pub fn tile_shown(&self, id: u64) -> Option<Place> {
        self.tiles_shown.get(&id).map(|(_, place)| *place)
    }

    /// The screen itself has another size. That's never a matter of waiting: everything fits it at once.
    pub(crate) fn change_at_once(&mut self) {
        self.change = None;
        self.tiles_shown = self.tiles_wanted();
    }

    fn not_ready(&self, change: &Change) -> Vec<u64> {
        let visible = self.visible();
        let not_ready = |(id, deal): (&u64, &Deal)| {
            let window = self.window(*id).filter(|window| !window.late && visible.contains(id))?;
            let has = window.ready.or(window.drawn.map(|drawn| drawn.deal));
            (has != Some(*deal)).then_some(*id)
        };
        change.deals.iter().filter_map(not_ready).collect()
    }

    fn tiles_wanted(&self) -> TilePlaces {
        let tiles = self.windows().iter().filter(|window| window.fills_its_tile() && !self.is_minimised(window.id));
        tiles.filter_map(|window| Some((window.id, (window.desktop, self.tile(window.id)?)))).collect()
    }
}
