use std::io;

use smithay::reexports::calloop::{self, EventIterator, EventSource, Poll, PostAction, Readiness, Token, TokenFactory};

/// Nothing we do takes this many seconds, also not on a slow computer.
const FROZEN: u32 = 10;

/// If we freeze, the system stops us, and `oblio-session` starts a compositor again. We ask for that whenever we wake up, and
/// take it back before we sleep. When we're frozen, we never get to that.
pub struct Freeze;

impl Freeze {
    pub(super) fn guard() -> Self {
        stop_us_in(FROZEN);
        Self
    }
}

/// 0 takes it back.
fn stop_us_in(seconds: u32) {
    // SAFETY: it only sets a timer in the system. There's one for the whole program, and only we use it.
    unsafe { libc::alarm(seconds) };
}

impl EventSource for Freeze {
    type Event = ();
    type Metadata = ();
    type Ret = ();
    type Error = io::Error;
    // Without this, the two at the end are never called.
    const NEEDS_EXTRA_LIFECYCLE_EVENTS: bool = true;

    // It never has any news itself.
    fn process_events<F>(&mut self, _: Readiness, _: Token, _: F) -> io::Result<PostAction>
    where
        F: FnMut((), &mut ()),
    {
        Ok(PostAction::Continue)
    }
    fn register(&mut self, _: &mut Poll, _: &mut TokenFactory) -> calloop::Result<()> {
        Ok(())
    }
    fn reregister(&mut self, _: &mut Poll, _: &mut TokenFactory) -> calloop::Result<()> {
        Ok(())
    }
    fn unregister(&mut self, _: &mut Poll) -> calloop::Result<()> {
        Ok(())
    }

    fn before_sleep(&mut self) -> calloop::Result<Option<(Readiness, Token)>> {
        stop_us_in(0);
        Ok(None)
    }
    fn before_handle_events(&mut self, _: EventIterator<'_>) {
        stop_us_in(FROZEN);
    }
}
