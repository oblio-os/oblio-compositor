use std::time::{Duration, Instant};

/// A picture is on the screen within a few hundredths of a second. After this long, it's never going to be.
const LOST: Duration = Duration::from_secs(2);
/// The graphics card sometimes says "not now". This is soon enough to try again, and it doesn't keep us busy.
const NOT_NOW: Duration = Duration::from_millis(100);

/// The graphics card takes one picture at a time, and says when you can see it. It's not always right about that, so we never wait longer
/// than this.
#[derive(Default)]
pub struct Waiting(Option<Instant>);

impl Waiting {
    /// It took a picture.
    pub fn for_the_screen(&mut self, now: Instant) {
        self.0 = Some(now + LOST);
    }

    /// It didn't want one.
    pub fn before_trying_again(&mut self, now: Instant) {
        self.0 = Some(now + NOT_NOW);
    }

    /// It can take the next one.
    pub fn is_over(&mut self) {
        self.0 = None;
    }

    /// Until this moment. Nothing when there's nothing to wait for.
    pub fn until(&self) -> Option<Instant> {
        self.0
    }

    pub fn is_too_long(&self, now: Instant) -> bool {
        self.0.is_some_and(|until| until <= now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_never_waits_forever() {
        let (mut waiting, now) = (Waiting::default(), Instant::now());
        assert!(!waiting.is_too_long(now + LOST));
        waiting.for_the_screen(now);
        assert_eq!([now, now + LOST].map(|now| waiting.is_too_long(now)), [false, true]);
        waiting.before_trying_again(now);
        assert_eq!([now, now + NOT_NOW].map(|now| waiting.is_too_long(now)), [false, true]);
        waiting.is_over();
        assert_eq!(waiting.until(), None);
    }
}
