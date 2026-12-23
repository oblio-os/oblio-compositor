use oblio_world::{Edges, Grip};
use smithay::{
    input::pointer::{Focus, GrabStartData},
    utils::Serial,
};

use super::grab::OurClick;
use crate::{app::Oblio, title_bar::Button};

/// What you hold until you let go of the mouse button.
#[derive(Clone, Debug, PartialEq)]
pub enum Held {
    /// A window or its edges. The world knows what that does.
    Window(Grip),
    /// A button on a title bar.
    Button(u64, Button),
}

impl Oblio {
    /// An app says that you're dragging its window. The click was the app's, and from now on it's ours.
    pub fn move_for_app(&mut self, id: u64, click: Serial) {
        self.take_from_app(self.world.grab(id, self.mouse.at.into()), click);
    }
    pub fn resize_for_app(&mut self, id: u64, edges: Edges, click: Serial) {
        self.take_from_app(self.world.grab_edges(id, edges, self.mouse.at.into()), click);
    }

    fn take_from_app(&mut self, grip: Option<Grip>, click: Serial) {
        if let (Some(grip), Some(start)) = (grip, self.wayland.pointer.grab_start_data()) {
            self.hold(Some(Held::Window(grip)), start.button, click);
        }
    }

    /// This click is ours until you let go, also when you hold nothing with it. No app hears of it.
    pub(super) fn hold(&mut self, held: Option<Held>, button: u32, click: Serial) {
        let start = GrabStartData { focus: None, button, location: self.mouse.at };
        let pointer = self.wayland.pointer.clone();
        pointer.set_grab(self, OurClick(start), click, Focus::Clear);
        self.mouse.held = held;
        self.changed = true;
    }

    /// The mouse moved, so what you hold does too.
    pub(super) fn drag_along(&mut self) {
        if let Some(Held::Window(grip)) = &self.mouse.held {
            self.mouse.held = self.world.drag(grip.clone(), self.mouse.at.into()).map(Held::Window);
            self.changed = true;
        }
    }

    /// Something changed. Then what you held can be gone, or be something else now.
    pub(super) fn let_go_of_what_changed(&mut self) {
        let still_there = match &self.mouse.held {
            Some(Held::Window(grip)) => self.world.is_held(grip),
            Some(Held::Button(id, _)) => self.world.visible().contains(id),
            None => return,
        };
        if !still_there {
            self.let_go();
        }
    }

    /// You hold nothing any more.
    pub(super) fn let_go(&mut self) {
        if let Some(Held::Window(grip)) = self.mouse.held.take() {
            self.world.let_go(grip, self.mouse.at.into());
        }
        self.changed = true;
    }

    /// The window whose edges you're pulling.
    pub fn resizing(&self) -> Option<u64> {
        match &self.mouse.held {
            Some(Held::Window(grip)) if grip.edges().is_some() => Some(grip.window()),
            _ => None,
        }
    }
}
