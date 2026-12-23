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
}

impl Agreement {
    pub fn now(&self) -> Deal {
        self.now
    }

    /// The app hasn't answered the last thing we asked.
    pub fn is_waiting(&self) -> bool {
        !self.asked.is_empty()
    }

    /// We want this. Without a message, the app has nothing to change for it.
    pub fn ask(&mut self, message: Option<Serial>, deal: Deal) {
        match (message, &mut self.next) {
            (Some(message), _) => self.asked.push((message, deal)),
            (None, Some(next)) => *next = deal,
            (None, None) => self.now = deal,
        }
    }

    pub fn answered(&mut self, message: Serial) {
        if let Some(at) = self.asked.iter().position(|(asked, _)| *asked == message) {
            self.next = self.asked.drain(..=at).next_back().map(|(_, deal)| deal);
        }
    }

    pub fn has_new_picture(&mut self) {
        self.now = self.next.take().unwrap_or(self.now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deal(width: i32) -> Deal {
        Deal { room: (width, 100), ..Deal::default() }
    }

    #[test]
    fn what_we_ask_counts_from_the_first_picture_after_the_answer() {
        let mut app = Agreement::default();
        app.ask(Some(1.into()), deal(300));
        app.has_new_picture();
        assert_eq!((app.now(), app.is_waiting()), (Deal::default(), true));
        app.answered(1.into());
        assert_eq!((app.now(), app.is_waiting()), (Deal::default(), false));
        app.has_new_picture();
        app.has_new_picture();
        assert_eq!(app.now(), deal(300));
    }

    #[test]
    fn an_answer_is_also_for_everything_we_asked_before_it() {
        let mut app = Agreement::default();
        for (message, width) in [(1, 300), (2, 400), (3, 500)] {
            app.ask(Some(message.into()), deal(width));
        }
        app.answered(9.into());
        app.answered(2.into());
        app.has_new_picture();
        assert_eq!((app.now(), app.is_waiting()), (deal(400), true));
    }

    #[test]
    fn what_the_app_neednt_draw_for_counts_at_once_or_with_the_picture_it_is_making() {
        let mut app = Agreement::default();
        app.ask(None, deal(200));
        assert_eq!(app.now(), deal(200));
        app.ask(Some(1.into()), deal(300));
        app.answered(1.into());
        app.ask(None, deal(301));
        assert_eq!(app.now(), deal(200));
        app.has_new_picture();
        assert_eq!(app.now(), deal(301));
    }
}
