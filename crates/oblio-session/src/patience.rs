use std::time::Duration;

/// Longer than this, and it did work.
const WORKED: Duration = Duration::from_secs(5);
const TRIES: u32 = 5;

/// How often a program may stop right after it started. Without an end to it, a broken one would start forever.
#[derive(Default)]
pub struct Patience {
    failed: u32,
}

impl Patience {
    /// It stopped after this long. Do we try again?
    pub fn is_left_after(&mut self, ran: Duration) -> bool {
        self.failed = if ran >= WORKED { 0 } else { self.failed + 1 };
        self.failed < TRIES
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHORT: Duration = Duration::from_millis(10);

    #[test]
    fn a_program_that_never_works_is_given_up() {
        let mut patience = Patience::default();
        assert_eq!([(); 5].map(|()| patience.is_left_after(SHORT)), [true, true, true, true, false]);
    }

    #[test]
    fn one_that_worked_may_always_start_again() {
        let mut patience = Patience::default();
        for _ in 0..100 {
            assert!(patience.is_left_after(SHORT) && patience.is_left_after(SHORT) && patience.is_left_after(WORKED));
        }
    }
}
