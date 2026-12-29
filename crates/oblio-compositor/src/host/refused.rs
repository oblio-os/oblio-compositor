/// This many pictures in a row, with a tenth of a second in between, and a card that still doesn't want any won't get better by itself.
const TRIES: u32 = 10;

/// The graphics card can refuse a picture, and it never says why. So we leave out what's extra first, then start over, and only give up when
/// nothing helps.
#[derive(Debug, Default, PartialEq)]
pub struct Refused {
    in_a_row: u32,
    /// It can't lay the cursor over the picture itself, so we draw it.
    draws_cursor: bool,
}

/// What to try next.
#[derive(Debug, PartialEq)]
pub enum Next {
    DrawTheCursor,
    StartOver,
    /// Then `oblio-session` starts another one of us.
    GiveUp,
}

impl Refused {
    /// Moving the mouse draws nothing then.
    pub fn may_lay_the_cursor(&self) -> bool {
        !self.draws_cursor
    }

    pub fn took_one(&mut self) {
        self.in_a_row = 0;
    }

    pub fn another(&mut self) -> Next {
        self.in_a_row += 1;
        if !self.draws_cursor {
            self.draws_cursor = true;
            Next::DrawTheCursor
        } else if self.in_a_row < TRIES {
            Next::StartOver
        } else {
            Next::GiveUp
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_extra_goes_first_and_giving_up_comes_last() {
        let mut refused = Refused::default();
        assert!(refused.may_lay_the_cursor());
        assert_eq!(refused.another(), Next::DrawTheCursor);
        assert!(!refused.may_lay_the_cursor());
        (2..TRIES).for_each(|_| assert_eq!(refused.another(), Next::StartOver));
        assert_eq!(refused.another(), Next::GiveUp);
    }

    #[test]
    fn a_picture_that_it_takes_gives_it_all_its_tries_again() {
        let mut refused = Refused::default();
        (1..TRIES).for_each(|_| _ = refused.another());
        refused.took_one();
        // But not the cursor: that would go wrong every time.
        assert!(!refused.may_lay_the_cursor());
        (1..TRIES).for_each(|_| assert_eq!(refused.another(), Next::StartOver));
        assert_eq!(refused.another(), Next::GiveUp);
    }
}
