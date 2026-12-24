use std::time::Duration;

/// Longer than this, and it did work.
const WORKED: Duration = Duration::from_secs(5);
/// A frozen program is only stopped after a while, and that time says nothing.
const WORKED_UNTIL_IT_FROZE: Duration = Duration::from_secs(30);
/// For each one there is to start.
const TRIES: u32 = 5;

/// Which one to start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Try {
    Newest,
    LastThatWorked,
    /// The newest one is your own, and this is the one that came with Oblio.
    Official,
}

/// Why it stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// Someone asked it to, for a new one. That isn't its fault.
    Asked,
    Froze,
    /// It broke, or just ended.
    Failed,
}

/// How often a program may stop right after it started. Without an end to it, a broken one would start forever.
#[derive(Default)]
pub struct Patience {
    failed: u32,
    froze: u32,
}

impl Patience {
    /// `None` when there's nothing left to try. One that froze only gets another chance when there's nothing after it: you'd have
    /// to wait every time.
    pub fn next(&self, one_worked: bool, one_is_official: bool) -> Option<Try> {
        let last = one_worked.then_some(Try::LastThatWorked);
        let there_are: Vec<Try> =
            [Some(Try::Newest), last, one_is_official.then_some(Try::Official)].into_iter().flatten().collect();
        let after_freezes = (self.froze as usize).min(there_are.len() - 1);
        there_are.get(after_freezes.max((self.failed / TRIES) as usize)).copied()
    }

    /// It stopped after this long. Did it work?
    pub fn stopped_after(&mut self, ran: Duration, end: End) -> bool {
        let worked = ran >= if end == End::Froze { WORKED_UNTIL_IT_FROZE } else { WORKED };
        if worked || end == End::Asked {
            *self = Self::default();
        } else {
            self.failed += 1;
            self.froze += u32::from(end == End::Froze);
        }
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
            assert!(!patience.stopped_after(SHORT, End::Failed));
        }
        patience
    }

    #[test]
    fn a_program_that_never_works_is_given_up() {
        assert_eq!(failed(4).next(false, false), Some(Try::Newest));
        assert_eq!(failed(5).next(false, false), None);
    }

    #[test]
    fn after_a_broken_one_the_last_that_worked_gets_its_turn() {
        assert_eq!(failed(4).next(true, false), Some(Try::Newest));
        assert_eq!(failed(5).next(true, false), Some(Try::LastThatWorked));
        assert_eq!(failed(9).next(true, false), Some(Try::LastThatWorked));
        assert_eq!(failed(10).next(true, false), None);
    }

    #[test]
    fn one_that_worked_may_always_start_again() {
        let mut patience = failed(5);
        assert!(patience.stopped_after(WORKED, End::Failed));
        assert_eq!(patience.next(true, false), Some(Try::Newest));
    }

    #[test]
    fn asking_for_a_new_one_starts_the_count_again() {
        let mut patience = failed(5);
        assert!(!patience.stopped_after(SHORT, End::Asked));
        assert_eq!(patience.next(false, false), Some(Try::Newest));
    }

    #[test]
    fn one_that_froze_gives_way_at_once_if_another_worked() {
        let mut patience = Patience::default();
        assert!(!patience.stopped_after(WORKED * 2, End::Froze));
        assert_eq!(patience.next(true, false), Some(Try::LastThatWorked));
        assert_eq!(patience.next(false, false), Some(Try::Newest));
        // The one from before runs again. After an update, the newest gets its turn.
        assert!(!patience.stopped_after(SHORT, End::Asked));
        assert_eq!(patience.next(true, false), Some(Try::Newest));
    }

    #[test]
    fn a_freeze_after_a_long_time_is_no_reason_to_go_back() {
        let mut patience = Patience::default();
        assert!(patience.stopped_after(WORKED_UNTIL_IT_FROZE, End::Froze));
        assert_eq!(patience.next(true, false), Some(Try::Newest));
    }
    #[test]
    fn when_nothing_of_yours_works_the_official_one_is_left() {
        assert_eq!(failed(4).next(false, true), Some(Try::Newest));
        assert_eq!(failed(5).next(false, true), Some(Try::Official));
        assert_eq!(failed(5).next(true, true), Some(Try::LastThatWorked));
        assert_eq!(failed(10).next(true, true), Some(Try::Official));
        assert_eq!(failed(15).next(true, true), None);
    }

    #[test]
    fn after_every_freeze_the_next_one_gets_its_turn() {
        let mut patience = Patience::default();
        for next in [Try::LastThatWorked, Try::Official, Try::Official] {
            patience.stopped_after(SHORT, End::Froze);
            assert_eq!(patience.next(true, true), Some(next));
        }
    }
}
