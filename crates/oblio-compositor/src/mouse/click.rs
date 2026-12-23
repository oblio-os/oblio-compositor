use oblio_world::Grip;
use smithay::{
    backend::input::{ButtonState, InputBackend, PointerButtonEvent},
    input::pointer::ButtonEvent,
    utils::{SERIAL_COUNTER, Serial},
};

use super::{Held, Over};
use crate::{
    app::{Oblio, Owner, Under},
    title_bar::Button,
};

/// The mouse buttons' numbers in Linux.
const LEFT: u32 = 0x110;
const RIGHT: u32 = 0x111;

impl Oblio {
    pub fn clicked<I: InputBackend>(&mut self, event: I::PointerButtonEvent) {
        let (button, state, time) = (event.button_code(), event.state(), self.time);
        let serial = SERIAL_COUNTER.next_serial();
        let pointer = self.wayland.pointer.clone();

        // With another button still down, this one belongs to the same click.
        if state == ButtonState::Pressed && self.mouse.down.is_empty() {
            self.pressed(button, serial);
        }
        self.mouse.down.retain(|down| *down != button);
        if state == ButtonState::Pressed {
            self.mouse.down.push(button);
        }
        let held = self.mouse.held.clone();
        pointer.button(self, &ButtonEvent { button, state, serial, time });
        pointer.frame(self);

        if self.mouse.down.is_empty() {
            self.tell_pointer();
            // Sliding off a button before letting go cancels it.
            if let Some(Held::Button(id, button)) = held
                && self.mouse.over == Over::Bar(id, Some(button))
            {
                self.use_button(id, button);
            }
        }
    }

    /// A click uses the window it's on. After that it's ours, or the app's.
    fn pressed(&mut self, button: u32, click: Serial) {
        let Under { owner, over, part } = self.under_mouse(true);
        let alt = self.wayland.keyboard.modifier_state().alt;
        // With a menu open, only its own app hears of a click. Any other click closes it first, and then does what it always does.
        if self.popups.menu_of().is_some() && (alt || part.is_none() || owner.as_ref() != self.popups.menu_of()) {
            self.close_menu();
        }
        let id = match owner {
            Some(Owner::Window(id)) => id,
            Some(Owner::Layer(surface)) => return self.use_layer(&surface),
            None => return,
        };
        self.leave_layers();
        self.world.use_window(id);
        self.world_changed();

        let (mouse, window) = (self.mouse.at.into(), |grip: Option<Grip>| grip.map(Held::Window));
        let held = match (button, over) {
            (LEFT, _) if alt => window(self.world.grab(id, mouse)),
            (LEFT | RIGHT, Over::Edge(_, edges)) => window(self.world.grab_edges(id, edges, mouse)),
            (RIGHT, _) if alt => window(self.world.grab_nearest_edges(id, mouse)),
            (LEFT, Over::Bar(_, Some(button))) => Some(Held::Button(id, button)),
            (LEFT, Over::Bar(_, None)) if self.mouse.is_double_click(self.time) => {
                self.world.switch_maximised(id);
                self.world_changed();
                None
            }
            (LEFT, Over::Bar(_, None)) => window(self.world.grab(id, mouse)),
            (_, Over::Edge(..) | Over::Bar(..)) => None,
            (_, Over::Else) => return,
        };
        self.hold(held, button, click);
    }

    fn use_button(&mut self, id: u64, button: Button) {
        match button {
            Button::Minimise => self.world.minimise(id),
            Button::Maximise => self.world.switch_maximised(id),
            Button::Close => self.ask_to_close(id),
        }
        self.world_changed();
    }
}
