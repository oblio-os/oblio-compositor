use std::collections::VecDeque;

use oblio_world::Deal;
use smithay::utils::Serial;

/// What an app draws for. That only changes together with its picture: we ask the app to make room, and until it has drawn
/// that, everything stays as it was. Otherwise the frame and the picture wouldn't fit each other for a moment, and the window
/// would jump.
#[derive(Default)]
pub struct Agreement {
    /// What the picture on the screen now was drawn for.
    now: Deal,
    /// What we asked for since, and the message that said so.
    asked: Vec<(Serial, Deal)>,
    /// The app got the message. Its next picture is for this one.
    next: Option<Deal>,
    /// For every picture that may still have to wait: what it was drawn for, if that's something new.
    coming: VecDeque<Option<Deal>>,
}

impl Agreement {
    pub fn now(&self) -> Deal {
        self.now
    }

    /// The app hasn't answered the last thing we asked.
    pub fn is_waiting(&self) -> bool {
        !self.asked.is_empty()
    }

    /// How many pictures may still have to wait.
    #[cfg(test)]
    pub fn on_their_way(&self) -> usize {
        self.coming.len()
    }

    /// We want this. Returns whether the app has nothing to draw for it: there's no message, and no picture on its way.
    pub fn ask(&mut self, message: Option<Serial>, deal: Deal) -> bool {
        match (message, &mut self.next) {
            (Some(message), _) => self.asked.push((message, deal)),
            (None, Some(next)) => *next = deal,
            (None, None) => return self.now != deal && !self.coming.contains(&Some(deal)),
        }
        false
    }

    pub fn answered(&mut self, message: Serial) {
        if let Some(at) = self.asked.iter().position(|(asked, _)| *asked == message) {
            self.next = self.asked.drain(..=at).next_back().map(|(_, deal)| deal);
        }
    }

    /// The app has a new picture. Returns what it's for, if that's something new. It can still have to wait before you see it.
    pub fn picture_comes(&mut self) -> Option<Deal> {
        self.coming.push_back(self.next.take());
        self.coming.back().copied().flatten()
    }

    /// From now on you see the picture that came first.
    pub fn picture_shows(&mut self) {
        self.now = self.coming.pop_front().flatten().unwrap_or(self.now);
    }

    /// The picture that's there now is also right for this.
    pub fn keep_picture_for(&mut self, deal: Deal) {
        self.now = deal;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deal(width: i32) -> Deal {
        Deal { room: (width, 100), ..Deal::default() }
    }

    /// A picture that doesn't have to wait.
    fn draw(app: &mut Agreement) {
        app.picture_comes();
        app.picture_shows();
    }

    #[test]
    fn a_picture_on_its_way_counts_as_an_answer() {
        let mut app = Agreement::default();
        app.ask(Some(1.into()), deal(300));
        app.answered(1.into());
        app.picture_comes();
        // We'd ask the same again, and it's already there. It just can't be seen yet.
        assert!(!app.ask(None, deal(300)));
        app.picture_shows();
        assert_eq!(app.now(), deal(300));
        assert!(app.ask(None, deal(400)));
    }

    #[test]
    fn what_we_ask_counts_from_the_first_picture_after_the_answer() {
        let mut app = Agreement::default();
        app.ask(Some(1.into()), deal(300));
        draw(&mut app);
        assert_eq!((app.now(), app.is_waiting()), (Deal::default(), true));
        app.answered(1.into());
        assert_eq!((app.now(), app.is_waiting()), (Deal::default(), false));
        draw(&mut app);
        draw(&mut app);
        assert_eq!(app.now(), deal(300));
    }

    #[test]
    fn a_picture_that_waits_keeps_its_own_deal_whatever_we_ask_in_the_meantime() {
        let mut app = Agreement::default();
        for (message, width) in [(1, 300), (2, 400)] {
            app.ask(Some(message.into()), deal(width));
            app.answered(message.into());
            assert_eq!(app.picture_comes(), Some(deal(width)));
        }
        assert_eq!((app.picture_comes(), app.now()), (None, Deal::default()));
        for width in [300, 400, 400] {
            app.picture_shows();
            assert_eq!(app.now(), deal(width));
        }
    }

    #[test]
    fn an_answer_is_also_for_everything_we_asked_before_it() {
        let mut app = Agreement::default();
        for (message, width) in [(1, 300), (2, 400), (3, 500)] {
            app.ask(Some(message.into()), deal(width));
        }
        app.answered(9.into());
        app.answered(2.into());
        draw(&mut app);
        assert_eq!((app.now(), app.is_waiting()), (deal(400), true));
    }

    #[test]
    fn what_the_app_neednt_draw_for_counts_at_once_or_with_the_picture_it_is_making() {
        let mut app = Agreement::default();
        assert!(app.ask(None, deal(200)));
        app.keep_picture_for(deal(200));
        assert_eq!(app.now(), deal(200));
        app.ask(Some(1.into()), deal(300));
        app.answered(1.into());
        assert!(!app.ask(None, deal(301)));
        assert_eq!(app.now(), deal(200));
        draw(&mut app);
        assert_eq!(app.now(), deal(301));
    }
}
