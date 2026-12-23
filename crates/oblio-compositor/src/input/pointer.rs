use smithay::{
    backend::input::{
        AbsolutePositionEvent, Axis, ButtonState, Event, InputBackend, PointerAxisEvent, PointerButtonEvent,
    },
    input::pointer::{AxisFrame, ButtonEvent, CursorImageStatus, MotionEvent},
    utils::SERIAL_COUNTER,
};

use crate::{app::Oblio, title_bar::Button};

/// The mouse buttons' numbers in Linux.
const LEFT_BUTTON: u32 = 0x110;
const RIGHT_BUTTON: u32 = 0x111;

impl Oblio {
    pub(super) fn moved<I: InputBackend>(&mut self, event: I::PointerMotionAbsoluteEvent) {
        self.mouse = event.position_transformed(self.world.screen.into());
        if self.drag.is_some() {
            self.drag_along();
        } else {
            self.tell_pointer(event.time_msec());
        }
    }

    pub(super) fn clicked<I: InputBackend>(&mut self, event: I::PointerButtonEvent) {
        let (button, state, time) = (event.button_code(), event.state(), event.time_msec());
        let pointer = self.wayland.pointer.clone();

        if state == ButtonState::Pressed
            && let Some((id, edges)) = self.edge
        {
            self.world.use_window(id);
            self.world_changed();
            // Alt works the same here as everywhere on the window.
            match button {
                LEFT_BUTTON if self.wayland.keyboard.modifier_state().alt => self.start_move(id),
                LEFT_BUTTON | RIGHT_BUTTON => self.start_resize(id, edges),
                _ => {}
            }
            return;
        }
        if state == ButtonState::Pressed
            && let Some(id) = self.bar.map(|(id, _)| id).or_else(|| Some(self.under_mouse()?.0))
        {
            let bar = self.bar;
            self.world.use_window(id);
            self.world_changed();
            if self.wayland.keyboard.modifier_state().alt {
                // These clicks are ours. The app never hears of them.
                match button {
                    LEFT_BUTTON => return self.start_move(id),
                    RIGHT_BUTTON => return self.start_resize_here(id),
                    _ => {}
                }
            }
            if let Some((_, on)) = bar {
                // The title bar is ours too.
                match on {
                    _ if button != LEFT_BUTTON => {}
                    Some(on) => self.pressed = Some((id, on)),
                    None if self.is_double_click(time) => self.switch_maximised(id),
                    None => self.start_move(id),
                }
                return;
            }
        }
        if state == ButtonState::Released
            && button == LEFT_BUTTON
            && let Some(pressed) = self.pressed.take()
        {
            self.changed = true;
            self.tell_pointer(time);
            // Sliding off the button before letting go cancels it.
            if self.bar == Some((pressed.0, Some(pressed.1))) {
                self.press(pressed.0, pressed.1);
            }
            return;
        }
        // An app only hears of letting go if it heard of the press.
        if state == ButtonState::Pressed || pointer.is_grabbed() {
            pointer.button(self, &ButtonEvent { button, state, serial: SERIAL_COUNTER.next_serial(), time });
            pointer.frame(self);
        }
        if state == ButtonState::Released && self.drag.take().is_some() {
            self.changed = true;
            self.tell_pointer(time);
        }
    }

    pub(super) fn scrolled<I: InputBackend>(&mut self, event: I::PointerAxisEvent) {
        let mut scroll = AxisFrame::new(event.time_msec()).source(event.source());
        for axis in [Axis::Horizontal, Axis::Vertical] {
            // A wheel counts in steps of 120; a touchpad gives the distance itself.
            let steps = event.amount_v120(axis);
            let distance = event.amount(axis).or(steps.map(|steps| steps / 8.0)).unwrap_or(0.0);
            if distance != 0.0 {
                scroll = scroll.value(axis, distance);
                if let Some(steps) = steps {
                    scroll = scroll.v120(axis, steps as i32);
                }
            }
        }
        let pointer = self.wayland.pointer.clone();
        pointer.axis(self, scroll);
        pointer.frame(self);
    }

    /// A title bar's button.
    fn press(&mut self, id: u64, button: Button) {
        match button {
            Button::Minimise => self.minimise(id),
            Button::Maximise => self.switch_maximised(id),
            Button::Close => {
                if let Some(window) = self.window(id) {
                    window.surface.send_close();
                }
            }
        }
    }

    /// Two presses on a title bar within 0.4 seconds, in nearly the same spot.
    fn is_double_click(&mut self, time: u32) -> bool {
        let last = self.bar_pressed.take();
        let double = last.is_some_and(|(then, there)| {
            let away = self.mouse - there;
            time.wrapping_sub(then) <= 400 && away.x.hypot(away.y) <= 6.0
        });
        if !double {
            self.bar_pressed = Some((time, self.mouse));
        }
        double
    }

    /// Tell the app under the pointer where the pointer is. On an edge or a title bar it's ours, and no app hears of it.
    pub fn tell_pointer(&mut self, time: u32) {
        let pointer = self.wayland.pointer.clone();
        // While you hold a button in an app, like when selecting text, you're not looking for an edge.
        let busy = pointer.is_grabbed() || self.pressed.is_some();
        let edge = if busy { None } else { self.edge_under_mouse() };
        let bar = if pointer.is_grabbed() || edge.is_some() { None } else { self.title_bar_under_mouse() };
        if edge != self.edge || bar != self.bar || matches!(self.app_cursor, CursorImageStatus::Surface(_)) {
            self.edge = edge;
            self.bar = bar;
            self.changed = true;
        }
        let under = if edge.is_some() || bar.is_some() || self.pressed.is_some() { None } else { self.under_mouse() };
        let under = under.map(|(_, surface, start)| (surface, start));
        pointer.motion(self, under, &MotionEvent { location: self.mouse, serial: SERIAL_COUNTER.next_serial(), time });
        pointer.frame(self);
    }
}
