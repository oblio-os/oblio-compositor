/// The buttons on a title bar.
#[derive(Clone, Copy, PartialEq)]
pub enum Button {
    Minimise,
    Maximise,
    Close,
}

impl Button {
    /// From left to right.
    pub const ALL: [Self; 3] = [Self::Minimise, Self::Maximise, Self::Close];
}

/// Where the parts of a title bar go. Everything follows from its height.
pub struct Layout {
    pub width: i32,
    pub height: i32,
}

impl Layout {
    /// This much of the bar's height, in whole pixels.
    pub fn share(&self, percent: i32) -> i32 {
        (self.height * percent + 50) / 100
    }

    /// Where a button starts. Each is a square as tall as the bar. Too narrow? They drop out from the left, close last.
    pub fn button(&self, button: Button) -> Option<i32> {
        let from_the_right = match button {
            Button::Close => 1,
            Button::Maximise => 2,
            Button::Minimise => 3,
        };
        let x = self.width - self.share(15) - from_the_right * self.height;
        (x >= self.share(35)).then_some(x)
    }

    pub fn button_at(&self, x: i32) -> Option<Button> {
        Button::ALL
            .into_iter()
            .find(|button| self.button(*button).is_some_and(|at| (at..at + self.height).contains(&x)))
    }

    /// From where to where the title may go.
    pub fn title(&self) -> (i32, i32) {
        let buttons = Button::ALL.into_iter().find_map(|button| self.button(button));
        (self.share(35), buttons.unwrap_or(self.width - self.share(15)) - self.share(20))
    }
}
