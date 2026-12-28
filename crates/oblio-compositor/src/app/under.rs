use oblio_world::Fit;
use smithay::{
    desktop::{WindowSurfaceType, utils::under_from_surface_tree},
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Point},
};

use super::Oblio;
use crate::{
    layer::Layer,
    mouse::{Over, Part},
    popup::Owner,
    screen::Drawing,
    window::AppWindow,
};

/// What's under the mouse.
#[derive(Default)]
pub struct Under {
    /// Whose it is. Nobody's, when it's only the background colour.
    pub owner: Option<Owner>,
    /// Something of ours that you can use there, like an edge.
    pub over: Over,
    /// Or something of a program: which part of it (a surface), and where that starts. Nothing where it doesn't want clicks.
    pub part: Part,
}

// What you see in front, you click. This is the only place that decides what that is.
impl Oblio {
    /// In front of the windows, and behind them.
    pub(super) fn visible_layers(&self) -> (Vec<&Layer>, Vec<&Layer>) {
        self.layers.visible(self.world.shows_fullscreen())
    }

    /// While a button is down, like when you select text, you're not looking for an edge.
    pub fn under_mouse(&self, edges_too: bool) -> Under {
        let (front, back) = self.visible_layers();
        let popup_of =
            |layer: &&Layer| self.popup_under(&Owner::Layer(layer.surface().clone()), self.layer_popups(layer));
        let layer = |layer: &&Layer| {
            let (owner, surface) = (Owner::Layer(layer.surface().clone()), layer.surface());
            Some(Under {
                part: Some(self.part_under(surface, layer.fit(), Point::default())?),
                owner: Some(owner),
                ..Under::default()
            })
        };
        let in_front = front.iter().chain(&back).find_map(popup_of).or_else(|| front.iter().find_map(layer));
        in_front.or_else(|| self.window_under(edges_too)).or_else(|| back.iter().find_map(layer)).unwrap_or_default()
    }

    fn window_under(&self, edges_too: bool) -> Option<Under> {
        let (x, y) = self.mouse.at().to_i32_floor::<i32>().into();
        let here = self.world.window_at(x, y);
        let bar = here.and_then(|id| self.title_bar_at(id, x, y));
        // You can grab an edge from outside its window too. Only the buttons on a title bar come first.
        let edges_too = edges_too && !matches!(bar, Some(Over::Bar(_, Some(_))));

        for id in self.world.visible() {
            let (window, owner) = (self.windows.get(id)?, Owner::Window(id));
            if let Some(popup) = self.popup_under(&owner, self.window_popups(window)) {
                return Some(popup);
            }
            let edges = self.world.edges_at(id, x, y, self.settings.windows.resize_area).filter(|_| edges_too);
            let over = edges.map(|edges| Over::Edge(id, edges)).or(bar.filter(|_| here == Some(id)));
            if over.is_some() || here == Some(id) {
                // A window is one thing, border and all: a click on it never goes to what's behind it.
                let part = if over.is_none() { self.app_under(window, x, y) } else { None };
                return Some(Under { owner: Some(owner), over: over.unwrap_or_default(), part });
            }
        }
        None
    }

    /// The part of an app that you see here. What sticks out of its room is cut off.
    fn app_under(&self, window: &AppWindow, x: i32, y: i32) -> Part {
        let inside = self.world.frame_shown(window.id())?.inside(self.world.shown(window.id())?);
        let fit = self.world.fit(window.id()).filter(|_| inside.contains(x, y))?;
        self.part_under(window.surface(), fit, window.geometry().loc)
    }

    fn popup_under(&self, owner: &Owner, popups: Vec<Drawing>) -> Option<Under> {
        let part = popups.iter().find_map(|popup| self.part_under(&popup.surface, popup.fit, Point::default()))?;
        Some(Under { owner: Some(owner.clone()), part: Some(part), ..Under::default() })
    }

    /// Is the mouse on this picture? Not where the app says that clicks go through.
    fn part_under(&self, surface: &WlSurface, fit: Fit, skip: Point<i32, Logical>) -> Part {
        let at = Point::from(fit.in_picture(self.mouse.at().into())) + skip.to_f64();
        let (part, start) = under_from_surface_tree(surface, at, (0, 0), WindowSurfaceType::ALL)?;
        Some((part, self.mouse.at() - (at - start.to_f64())))
    }
}
