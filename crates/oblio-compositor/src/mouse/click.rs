use smithay::{
    backend::input::{ButtonState, Event, InputBackend, PointerButtonEvent},
    input::pointer::ButtonEvent,
    utils::{SERIAL_COUNTER, Serial},
};

use super::{Held, Over};
use crate::{
    app::{Oblio, Owner},
    title_bar::Button,
};

/// The mouse buttons' numbers in Linux.
const LEFT: u32 = 0x110;
const RIGHT: u32 = 0x111;

impl Oblio {
    pub fn clicked<I: InputBackend>(&mut self, event: I::PointerButtonEvent) {
        let (button, state, time) = (event.button_code(), event.state(), event.time_msec());
        let serial = SERIAL_COUNTER.next_serial();
        let pointer = self.wayland.pointer.clone();

        // With another button still down, this one belongs to the same click.
        if state == ButtonState::Pressed && self.mouse.down.is_empty() {
            self.pressed(button, serial, time);
        }
        self.mouse.down.retain(|down| *down != button);
        if state == ButtonState::Pressed {
            self.mouse.down.push(button);
        }
        let held = self.mouse.held;
        pointer.button(self, &ButtonEvent { button, state, serial, time });
        pointer.frame(self);

        if self.mouse.down.is_empty() {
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
        let on = match over {
            Over::Edge(id, _) | Over::Bar(id, _) => Some(Owner::Window(id)),
            Over::Else => self.under_mouse().map(|under| under.owner),
        };
        let alt = self.wayland.keyboard.modifier_state().alt;
        // With a menu open, only its own app hears of a click. Any other click closes it first, and then does what it always does.
        if self.popups.menu_of().is_some() && (alt || over != Over::Else || on.as_ref() != self.popups.menu_of()) {
            self.close_menu();
        }
        let id = match on {
            Some(Owner::Window(id)) => id,
            Some(Owner::Layer(surface)) => return self.use_layer(&surface),
            None => return,
        };
        self.leave_layers();
        self.world.use_window(id);
        self.world_changed();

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
