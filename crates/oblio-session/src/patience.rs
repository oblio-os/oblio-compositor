use std::time::Duration;

/// Longer than this, and it did work.
const WORKED: Duration = Duration::from_secs(5);
const TRIES: u32 = 5;
const ALL_TRIES: u32 = 2 * TRIES;

/// Which one to start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Try {
    Newest,
    LastThatWorked,
}

/// How often a program may stop right after it started. Without an end to it, a broken one would start forever.
#[derive(Default)]
pub struct Patience {
    failed: u32,
}

impl Patience {
    /// `None` when there's nothing left to try.
    pub fn next(&self, one_worked: bool) -> Option<Try> {
        match self.failed {
            0..TRIES => Some(Try::Newest),
            TRIES..ALL_TRIES if one_worked => Some(Try::LastThatWorked),
            _ => None,
        }
    }

    /// It stopped after this long. When it was asked to, that's for a new one, and that isn't its fault. Did it work?
    pub fn stopped_after(&mut self, ran: Duration, asked: bool) -> bool {
        let worked = ran >= WORKED;
        self.failed = if worked || asked { 0 } else { self.failed + 1 };
        worked
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHORT: Duration = Duration::from_millis(10);

    fn failed(times: u32) -> Patience {
        let mut patience = Patience::default();
        for _ in 0..times {
            assert!(!patience.stopped_after(SHORT, false));
        }
        patience
    }

    #[test]
    fn a_program_that_never_works_is_given_up() {
        assert_eq!(failed(4).next(false), Some(Try::Newest));
        assert_eq!(failed(5).next(false), None);
    }

    #[test]
    fn after_a_broken_one_the_last_that_worked_gets_its_turn() {
        assert_eq!(failed(4).next(true), Some(Try::Newest));
        assert_eq!(failed(5).next(true), Some(Try::LastThatWorked));
        assert_eq!(failed(9).next(true), Some(Try::LastThatWorked));
        assert_eq!(failed(10).next(true), None);
    }

    #[test]
    fn one_that_worked_may_always_start_again() {
        let mut patience = failed(5);
        assert!(patience.stopped_after(WORKED, false));
        assert_eq!(patience.next(true), Some(Try::Newest));
    }

    #[test]
    fn asking_for_a_new_one_starts_the_count_again() {
        let mut patience = failed(5);
        assert!(!patience.stopped_after(SHORT, true));
        assert_eq!(patience.next(false), Some(Try::Newest));
    }
}
