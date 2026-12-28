use std::time::Duration;

/// It has to work for this long. One that shows something and then breaks, again and again, isn't one to go back to.
pub const WORKED: Duration = Duration::from_secs(5);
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
        let there_are = there_are(one_worked, one_is_official);
        let after_freezes = (self.froze as usize).min(there_are.len() - 1);
        there_are.get(after_freezes.max((self.failed / TRIES) as usize)).copied()
    }

    /// None of them works, and after this one there's nothing left. Then it's time to do something else than the times before. A freeze
    /// takes long, so we don't wait for all of the tries: every one of them froze, and one of them did it again.
    pub fn is_last_try(&self, one_worked: bool, one_is_official: bool) -> bool {
        let there_are = there_are(one_worked, one_is_official).len() as u32;
        self.failed + 1 == there_are * TRIES || self.froze > there_are
    }

    /// It stopped, and it had worked for this long. Is it one to go back to?
    pub fn stopped_after(&mut self, worked_for: Duration, end: End) -> bool {
        let worked = worked_for >= if end == End::Froze { WORKED_UNTIL_IT_FROZE } else { WORKED };
        if worked || end == End::Asked {
            *self = Self::default();
        } else {
            self.failed += 1;
            self.froze += u32::from(end == End::Froze);
        }
        worked
    }
}

/// In the order that they get their turn.
fn there_are(one_worked: bool, one_is_official: bool) -> Vec<Try> {
    let last = one_worked.then_some(Try::LastThatWorked);
    [Some(Try::Newest), last, one_is_official.then_some(Try::Official)].into_iter().flatten().collect()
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

    #[test]
    fn only_the_very_last_try_is_the_last_one() {
        for (worked, official, tries) in [(false, false, 5), (true, false, 10), (false, true, 10), (true, true, 15)] {
            let last: Vec<u32> = (0..tries).filter(|times| failed(*times).is_last_try(worked, official)).collect();
            assert_eq!(last, [tries - 1]);
            assert_eq!(failed(tries).next(worked, official), None);
        }
    }

    #[test]
    fn when_all_of_them_freeze_the_last_try_comes_sooner() {
        let mut patience = Patience::default();
        let last = [0; 5].map(|_| {
            let last = patience.is_last_try(true, true);
            patience.stopped_after(SHORT, End::Froze);
            last
        });
        assert_eq!(last, [false, false, false, false, true]);
    }
}
