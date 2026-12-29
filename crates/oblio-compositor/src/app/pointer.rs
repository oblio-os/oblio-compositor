// Who hears of the mouse, and what you do with it.

use oblio_world::{Action, Edges, Place};
use smithay::{
    backend::input::{
        AbsolutePositionEvent, Axis, ButtonState, InputBackend, PointerAxisEvent, PointerButtonEvent,
        PointerMotionEvent,
    },
    input::pointer::{ButtonEvent, Focus, GrabStartData, MotionEvent},
    utils::{SERIAL_COUNTER, Serial},
};

use super::{Oblio, under::Under, wayland::OurClick};
use crate::{
    mouse::{Click, MIDDLE, scroll},
    popup::Owner,
};

// The person moves it, clicks, or scrolls.
impl Oblio {
    /// A mouse only knows how far it went.
    pub(super) fn moved_by<I: InputBackend>(&mut self, event: I::PointerMotionEvent) {
        self.mouse.move_by(event.delta(), self.world.screen());
    }

    /// A window knows where the mouse is, and so does a drawing tablet.
    pub(super) fn moved_to<I: InputBackend>(&mut self, event: I::PointerMotionAbsoluteEvent) {
        let Place { width, height, .. } = self.world.screen();
        self.mouse.move_to(event.position_transformed((width, height).into()));
    }

    pub(super) fn button<I: InputBackend>(&mut self, event: I::PointerButtonEvent) {
        let (button, serial) = (event.button_code(), SERIAL_COUNTER.next_serial());
        if event.state() == ButtonState::Pressed {
            if self.mouse.press(button) {
                self.click(button, serial);
            }
            // The app hears of this click next, and then there's nothing to paste.
            if button == MIDDLE {
                self.wayland.forget_selected();
            }
            // A click uses the window it's on. Its app has the keyboard before it hears of the click.
            self.tell();
            self.send_button(button, ButtonState::Pressed, serial);
        } else {
            let asked = self.mouse.let_go_of(button);
            self.send_button(button, ButtonState::Released, serial);
            asked.into_iter().for_each(|request| self.act(request));
        }
    }

    /// The app that has the mouse hears of it. That's nobody, when the click is ours.
    fn send_button(&mut self, button: u32, state: ButtonState, serial: Serial) {
        let pointer = self.wayland.pointer.clone();
        pointer.button(self, &ButtonEvent { button, state, serial, time: self.time });
        pointer.frame(self);
    }

    /// A click uses the window it's on. After that it's ours, or the app's.
    fn click(&mut self, button: u32, serial: Serial) {
        let Under { owner, over, part } = self.under_mouse(true);
        let ours = self.takes_clicks();
        // With a menu open, only its own app hears of a click. Any other click closes it first, and then does what it always does.
        if ours || part.is_none() || owner.as_ref() != self.popups.menu_of() {
            self.close_menu();
        }
        self.mouse.press_in(part);
        let id = match owner {
            Some(Owner::Window(id)) => id,
            Some(Owner::Layer(surface)) => return self.layers.click(&surface),
            None => return,
        };
        self.layers.leave();
        self.act(Action::Use(id));
        if let Click::Ours(action) = self.mouse.click(id, over, button, ours, self.time) {
            self.take_click(button, serial);
            action.into_iter().for_each(|action| self.act(action));
        }
    }

    pub(super) fn scrolled<I: InputBackend>(&mut self, event: I::PointerAxisEvent) {
        let ways = [Axis::Horizontal, Axis::Vertical].map(|axis| (axis, event.amount(axis), event.amount_v120(axis)));
        let pointer = self.wayland.pointer.clone();
        let natural = self.settings.touchpad.natural_scrolling;
        pointer.axis(self, scroll(self.time, event.source(), natural, ways));
        pointer.frame(self);
    }
}

// What you hold until you let go.
impl Oblio {
    /// An app says that you're dragging its window. The click was the app's, and from now on it's ours.
    pub(super) fn move_for_app(&mut self, id: u64, click: Serial) {
        self.take_from_app(Action::Grab(id, self.mouse.at().into()), click);
    }
    pub(super) fn resize_for_app(&mut self, id: u64, edges: Edges, click: Serial) {
        self.take_from_app(Action::GrabEdges(id, edges, self.mouse.at().into()), click);
    }

    fn take_from_app(&mut self, grab: Action, click: Serial) {
        let Some(start) = self.wayland.pointer.grab_start_data() else { return };
        self.act(grab);
        if self.world.holding().is_some() {
            self.take_click(start.button, click);
        }
    }

    /// This click is ours until you let go, also when you hold nothing with it. No app hears of it.
    fn take_click(&mut self, button: u32, click: Serial) {
        let start = GrabStartData { focus: None, button, location: self.mouse.at() };
        let pointer = self.wayland.pointer.clone();
        pointer.set_grab(self, OurClick(start), click, Focus::Clear);
    }

    /// What you hold goes along with the mouse. It can also be gone.
    pub(super) fn hold_on(&mut self) {
        self.act(Action::DragTo(self.mouse.at().into()));
        if self.mouse.pressed().is_some_and(|(id, _)| !self.world.visible().contains(&id)) {
            self.mouse.forget_button();
        }
    }

    /// You hold nothing any more.
    pub(super) fn let_go(&mut self) {
        self.mouse.forget_button();
        self.act(Action::LetGo);
    }

    pub fn holds_something(&self) -> bool {
        self.mouse.pressed().is_some() || self.world.holding().is_some()
    }
}

impl Oblio {
    /// Look what the mouse is on, and tell the app there. The mouse moved, or something under it did.
    pub(super) fn tell_pointer(&mut self) {
        let Under { over, part, .. } = self.under_mouse(self.mouse.is_free());
        self.mouse.is_on(over);
        let part = if self.popups.menu_of().is_some() { self.mouse.heard_by(part) } else { part };

        let pointer = self.wayland.pointer.clone();
        // During a click or in a menu, something else decides who hears of it.
        let knows =
            pointer.is_grabbed() || pointer.current_focus().as_ref() == part.as_ref().map(|(surface, _)| surface);
        if self.mouse.is_news(&part, knows) {
            let event =
                MotionEvent { location: self.mouse.at(), serial: SERIAL_COUNTER.next_serial(), time: self.time };
            pointer.motion(self, part, &event);
            pointer.frame(self);
        }
    }
}
