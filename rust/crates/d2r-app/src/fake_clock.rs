//! Hand-written clock for the tests: each reading advances the time by a fixed step.

use std::sync::atomic::{AtomicI64, Ordering};

use crate::clock::Clock;

/// Clock whose readings start at `start` and advance by `step`.
pub struct FakeClock {
    next: AtomicI64,
    step: i64,
}

impl FakeClock {
    /// First reading `start`, then one more `step` at each reading.
    pub fn new(start: i64, step: i64) -> Self {
        FakeClock {
            next: AtomicI64::new(start),
            step,
        }
    }
}

impl Clock for FakeClock {
    fn now_millis(&self) -> i64 {
        self.next.fetch_add(self.step, Ordering::SeqCst)
    }
}
