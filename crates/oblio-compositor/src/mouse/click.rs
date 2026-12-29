use oblio_world::Action;

use super::{Mouse, Over, Part};
use crate::{request::Request, title_bar::Button};

/// The mouse buttons' numbers in Linux.
const LEFT: u32 = 0x110;
const RIGHT: u32 = 0x111;
pub const MIDDLE: u32 = 0x112;

/// Whose click it is.
#[derive(Debug, PartialEq)]
pub enum Click {
    /// Of the app that it's on.
    Theirs,
    /// Ours, until you let go of it. Then no app hears of it. Most do something at once.
    Ours(Option<Action>),
}

impl Mouse {
    /// A button goes down. Returns whether it's a new click: with another one still down, this one belongs to the same click.
    pub fn press(&mut self, button: u32) -> bool {
        let new = self.is_free();
        self.down.retain(|down| *down != button);
        self.down.push(button);
        new
    }

    /// A new click is on this part of an app.
    pub fn press_in(&mut self, part: Part) {
        self.pressed_in = part;
    }

    /// A new click on this window, and on this part of it if that's one of ours. With our key it's always ours.
    pub fn click(&mut self, id: u64, over: Over, button: u32, our_key: bool, time: u32) -> Click {
        let at = self.at.into();
        Click::Ours(Some(match (button, over) {
            (LEFT, _) if our_key => Action::Grab(id, at),
            (LEFT | RIGHT, Over::Edge(_, edges)) => Action::GrabEdges(id, edges, at),
            (RIGHT, _) if our_key => Action::GrabEdgesFrom(id, at),
            (LEFT, Over::Bar(_, Some(button))) => {
                self.pressed = Some((id, button));
                return Click::Ours(None);
            }
            (LEFT, Over::Bar(_, None)) if self.is_double_click(time) => Action::SwitchMaximised(id),
            (LEFT, Over::Bar(_, None)) => Action::Grab(id, at),
            (_, Over::Edge(..) | Over::Bar(..)) => return Click::Ours(None),
            (_, Over::Else) => return Click::Theirs,
        }))
    }

    /// A button comes up. On a title bar, that's when its button does what it's for. Sliding off it before that cancels it.
    pub fn let_go_of(&mut self, button: u32) -> Option<Request> {
        self.down.retain(|down| *down != button);
        let (id, button) = self.pressed.filter(|_| self.is_free())?;
        (self.over == Over::Bar(id, Some(button))).then(|| match button {
            Button::Minimise => Action::Minimise(id).into(),
            Button::Maximise => Action::SwitchMaximised(id).into(),
            Button::Close => Request::AskToClose(id),
        })
    }

    /// The button on this window's title bar that's lit, and whether you're pressing it. None while you hold a window.
    pub fn lit(&self, window: u64, holding: bool) -> Option<(Button, bool)> {
        match (self.pressed, self.over) {
            (Some((id, button)), _) => (id == window).then_some((button, true)),
            (None, Over::Bar(id, Some(button))) if id == window && !holding => Some((button, false)),
            _ => None,
        }
    }

    /// The click is over, so no button is pressed any more. Or you can't see its window now.
    pub fn forget_button(&mut self) {
        self.pressed = None;
    }

    /// Two presses within 0.4 seconds, in nearly the same spot. A third one starts over.
    pub(super) fn is_double_click(&mut self, time: u32) -> bool {
        let double = self.last_press.take().is_some_and(|(then, there)| {
            let away = self.at - there;
            time.wrapping_sub(then) <= 400 && away.x.hypot(away.y) <= 6.0
        });
        if !double {
            self.last_press = Some((time, self.at));
        }
        double
    }
}
