use oblio_world::Frame;
use smithay::{
    desktop::utils::bbox_from_surface_tree,
    utils::{Logical, Rectangle, Serial},
    wayland::{
        compositor::with_states,
        shell::xdg::{SurfaceCachedState, ToplevelSurface, XdgToplevelSurfaceData},
    },
};

/// What an app draws for: the frame we put around it, and the room that leaves, in pixels.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Deal {
    pub frame: Frame,
    pub room: (i32, i32),
}

/// An app's window. Its frame only changes together with the app's picture: we ask the app to make room, and until it has
/// drawn that, both stay as they were. Otherwise they wouldn't fit each other for a moment, and the window would jump.
pub struct AppWindow {
    pub id: u64,
    pub surface: ToplevelSurface,
    /// The app asked for something, and waits for an answer. Also when nothing changes.
    pub wants_answer: bool,
    /// What the picture on the screen now was drawn for.
    now: Deal,
    /// What we asked for since, and the message that said so.
    asked: Vec<(Serial, Deal)>,
    /// The app got the message. Its next picture is for this one.
    next: Option<Deal>,
}

impl AppWindow {
    pub fn new(id: u64, surface: ToplevelSurface) -> Self {
        Self { id, surface, wants_answer: false, now: Deal::default(), asked: Vec::new(), next: None }
    }

    /// The frame that fits the picture on the screen now.
    pub fn frame(&self) -> Frame {
        self.now.frame
    }

    /// The room we had for the app when it drew this picture.
    pub fn drawn_for(&self) -> (i32, i32) {
        self.now.room
    }

    /// We want this. Without a message, the app has nothing to change for it.
    pub fn ask(&mut self, message: Option<Serial>, deal: Deal) {
        match message {
            Some(message) => self.asked.push((message, deal)),
            None if !self.asked.is_empty() => {}
            None if self.next.is_some() => self.next = Some(deal),
            None => self.now = deal,
        }
    }

    pub fn answered(&mut self, message: Serial) {
        if let Some(at) = self.asked.iter().position(|(asked, _)| *asked == message) {
            self.next = self.asked.drain(..=at).next_back().map(|(_, deal)| deal);
        }
    }

    /// Returns whether its frame changed with it.
    pub fn has_new_picture(&mut self) -> bool {
        let old = self.now;
        self.now = self.next.take().unwrap_or(old);
        self.now.frame != old.frame
    }

    /// Which part of the app's picture is the window. Some apps draw their title bar or a shadow outside of it, and say so.
    pub fn geometry(&self) -> Rectangle<i32, Logical> {
        let all = || bbox_from_surface_tree(self.surface.wl_surface(), (0, 0));
        self.said().geometry.unwrap_or_else(all)
    }

    /// The size the app drew.
    pub fn size(&self) -> (i32, i32) {
        self.geometry().size.into()
    }

    /// Has the app drawn anything yet?
    pub fn is_drawn(&self) -> bool {
        !self.geometry().is_empty()
    }

    /// The smallest size the app can still use.
    pub fn needs(&self) -> (i32, i32) {
        self.said().min_size.into()
    }

    /// Has the app answered the last thing we told it?
    pub fn has_answered(&self) -> bool {
        with_states(self.surface.wl_surface(), |states| {
            let about = states.data_map.get::<XdgToplevelSurfaceData>();
            about.and_then(|about| about.lock().ok()).is_none_or(|about| about.pending_configures().is_empty())
        })
    }

    /// What the app said about its window with its last picture.
    fn said(&self) -> SurfaceCachedState {
        with_states(self.surface.wl_surface(), |states| *states.cached_state.get::<SurfaceCachedState>().current())
    }
}
