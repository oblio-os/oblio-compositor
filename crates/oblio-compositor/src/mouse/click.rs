use smithay::{
    backend::input::{ButtonState, Event, InputBackend, PointerButtonEvent},
    input::pointer::ButtonEvent,
    utils::{SERIAL_COUNTER, Serial},
};

use super::{Held, Over};
use crate::{app::Oblio, title_bar::Button};

/// The mouse buttons' numbers in Linux.
const LEFT: u32 = 0x110;
const RIGHT: u32 = 0x111;

impl Oblio {
    pub fn clicked<I: InputBackend>(&mut self, event: I::PointerButtonEvent) {
        let (button, state, time) = (event.button_code(), event.state(), event.time_msec());
        let serial = SERIAL_COUNTER.next_serial();
        let pointer = self.wayland.pointer.clone();

        // With another button still down, this one belongs to the same click.
        if state == ButtonState::Pressed && !pointer.is_grabbed() {
            self.pressed(button, serial, time);
        }
        let held = self.mouse.held;
        pointer.button(self, &ButtonEvent { button, state, serial, time });
        pointer.frame(self);

        if state == ButtonState::Released && !pointer.is_grabbed() {
            self.tell_pointer(time);
            // Sliding off a button before letting go cancels it.
            if let Some(Held::Button(id, button)) = held
                && self.mouse.over == Over::Bar(id, Some(button))
            {
                self.use_button(id, button);
            }
        }
    }

    /// A click uses the window it's on. After that it's ours, or the app's.
    fn pressed(&mut self, button: u32, click: Serial, time: u32) {
        let over = self.mouse.over;
        let id = match over {
            Over::Edge(id, _) | Over::Bar(id, _) => Some(id),
            Over::Else => self.under_mouse().map(|(id, ..)| id),
        };
        let Some(id) = id else { return };
        self.world.use_window(id);
        self.world_changed();

        let alt = self.wayland.keyboard.modifier_state().alt;
        let held = match (button, over) {
            (LEFT, _) if alt => self.by_its_window(id),
            (LEFT | RIGHT, Over::Edge(_, edges)) => self.by_its_edge(id, edges),
            (RIGHT, _) if alt => self.by_its_nearest_edge(id),
            (LEFT, Over::Bar(_, Some(button))) => Some(Held::Button(id, button)),
            (LEFT, Over::Bar(_, None)) if self.mouse.is_double_click(time) => {
                self.switch_maximised(id);
                None
            }
            (LEFT, Over::Bar(_, None)) => self.by_its_window(id),
            (_, Over::Edge(..) | Over::Bar(..)) => None,
            (_, Over::Else) => return,
        };
        self.hold(held, button, click);
    }

    fn use_button(&mut self, id: u64, button: Button) {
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
}
