use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{Deal, DesktopNumber, Place, Shape, state::State};

/// The desktop and the place of every tile.
pub(crate) type TilePlaces = BTreeMap<u64, (DesktopNumber, Place)>;

/// Tiles that are about to change. Every app draws at its own pace, so what you see stays as it was until all of them are ready.
/// Then everything changes in one picture, and you never see a hole, an overlap or a stretched window.
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Change {
    tiles: TilePlaces,
    /// What each app in it draws for. That stays the same until the change is over, whatever you do in the meantime. What you
    /// want by then is the next change.
    pub deals: BTreeMap<u64, Deal>,
}

impl State {
    /// Should the tiles be something else than what you see? Not while a change is still going on.
    pub(crate) fn wants_change(&self) -> bool {
        self.change.is_none() && self.tiles_wanted() != self.tiles_shown
    }

    pub(crate) fn start_change(&mut self) {
        let tiles = self.tiles_wanted();
        let windows: BTreeSet<u64> = tiles.keys().chain(self.tiles_shown.keys()).copied().collect();
        let deals = windows.into_iter().filter_map(|id| Some((id, self.deal(id)?))).collect();
        self.change = Some(Change { tiles, deals });
    }

    /// The windows that change together now.
    pub(crate) fn changing(&self) -> Vec<u64> {
        self.change.iter().flat_map(|change| change.deals.keys().copied()).collect()
    }

    /// Does this window change together with others now?
    pub fn is_changing(&self, id: u64) -> bool {
        self.change.as_ref().is_some_and(|change| change.deals.contains_key(&id))
    }

    /// A picture for what we ask now waits for the others. One for something that we asked before this change doesn't: nobody waits for
    /// it. A new tile always waits until there's a place for it.
    pub(crate) fn has_to_wait(&self, id: u64, deal: Deal) -> bool {
        let has_no_place = deal.frame.shape == Shape::Tiled && !self.tiles_shown.contains_key(&id);
        self.window(id).is_some() && (self.asked(id) == Some(deal) || has_no_place)
    }

    pub(crate) fn is_ready(&mut self, id: u64, deal: Deal) {
        if self.asked(id).is_none_or(|asked| asked == deal)
            && let Some(window) = self.window_mut(id)
        {
            (window.ready, window.late) = (Some(deal), false);
        }
    }

    /// What its app draws for, for this change.
    fn asked(&self, id: u64) -> Option<Deal> {
        self.change.as_ref()?.deals.get(&id).copied()
    }

    /// Can you see the change now? Nobody waits for an app that you can't see, or that was too late the last time.
    pub fn change_is_ready(&self) -> bool {
        self.change.as_ref().is_none_or(|change| self.not_ready(change).is_empty())
    }

    /// From now on you see the new tiles, also when some app isn't ready.
    pub(crate) fn show_change(&mut self) {
        let Some(change) = self.change.take() else { return };
        for id in self.not_ready(&change) {
            self.window_mut(id).into_iter().for_each(|window| window.late = true);
        }
        self.tiles_shown = change.tiles;
        for id in change.deals.into_keys() {
            self.window_mut(id).into_iter().for_each(|window| window.ready = None);
        }
    }

    /// Windows that closed, were minimised or went to another desktop, and whose tile here is still there. You keep seeing them until it's filled.
    pub fn leaving(&self) -> Vec<u64> {
        let on_screen = self.on_screen();
        let tiles =
            self.tiles_shown.iter().filter(|(id, (desktop, _))| *desktop == self.desktop() && !on_screen.contains(id));
        tiles.map(|(id, _)| *id).collect()
    }

    /// Where you see a tile, also of a window that's leaving.
    pub fn tile_shown(&self, id: u64) -> Option<Place> {
        self.tiles_shown.get(&id).map(|(_, place)| *place)
    }

    /// The screen itself has another size. That's never a matter of waiting: everything fits it at once.
    pub(crate) fn another_screen_shows_at_once(&mut self) {
        if self.shown_on != self.screen {
            (self.change, self.tiles_shown, self.shown_on) = (None, self.tiles_wanted(), self.screen);
        }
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
        let mut wanted = TilePlaces::new();
        for desktop in self.all_desktops() {
            let sharing = self.sharing(desktop, None);
            let places = self.desktops.get(desktop).tiles().places(sharing.space());
            let places = places.into_iter().filter(|(id, _)| self.fills_its_tile(*id));
            wanted.extend(places.map(|(id, place)| (id, (desktop, place))));
        }
        wanted
    }
}
