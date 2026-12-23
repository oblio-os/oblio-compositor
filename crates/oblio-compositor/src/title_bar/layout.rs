use crate::settings::{ButtonSide, TitleBarSettings};

/// The buttons on a title bar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Button {
    Minimise,
    Maximise,
    Close,
}

/// Where the parts of a title bar go.
pub struct Layout {
    pub width: i32,
    pub height: i32,
    pub side: ButtonSide,
}

impl Layout {
    pub fn new(width: i32, height: i32, look: &TitleBarSettings) -> Self {
        Self { width, height, side: look.buttons }
    }

    /// This much of the bar's height, in whole pixels.
    pub fn share(&self, percent: i32) -> i32 {
        (self.height * percent + 50) / 100
    }

    /// The buttons that fit, and where each starts. Each is a square as tall as the bar. The first one is at the side of the
    /// window, and stays longest when the bar gets narrow.
    pub fn buttons(&self) -> Vec<(Button, i32)> {
        use Button::{Close, Maximise, Minimise};
        let order = match self.side {
            ButtonSide::Left => [Close, Minimise, Maximise],
            ButtonSide::Right => [Close, Maximise, Minimise],
            ButtonSide::Hidden => return Vec::new(),
        };
        let place = |(at, button)| {
            let from_the_side = self.share(15) + at as i32 * self.height;
            let fits = from_the_side + self.height + self.share(35) <= self.width;
            let right = self.width - from_the_side - self.height;
            fits.then_some((button, if self.side == ButtonSide::Left { from_the_side } else { right }))
        };
        order.into_iter().enumerate().filter_map(place).collect()
    }

    pub fn button_at(&self, x: i32) -> Option<Button> {
        self.buttons().into_iter().find(|(_, at)| (*at..at + self.height).contains(&x)).map(|(button, _)| button)
    }

    /// From where to where the title may go.
    pub fn title(&self) -> (i32, i32) {
        let (mut from, mut to) = (self.share(35), self.width - self.share(35));
        if let Some((_, last)) = self.buttons().last() {
            match self.side {
                ButtonSide::Left => from = last + self.height + self.share(20),
                _ => to = last - self.share(20),
            }
        }
        (from, to)
    }
}
