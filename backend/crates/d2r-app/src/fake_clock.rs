//! Hand-written clock for the tests: each reading advances the time by a fixed step.

use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use crate::time::clock::Clock;

/// Clock whose readings start at `start` and advance by `step`, in a time zone given by a
/// function (UTC by default). Its clones share its readings.
#[derive(Clone)]
pub struct FakeClock {
    next: Arc<AtomicI64>,
    step: i64,
    zone: fn(i64) -> i32,
}

impl FakeClock {
    /// First reading `start`, then one more `step` at each reading.
    pub fn new(start: i64, step: i64) -> Self {
        FakeClock {
            next: Arc::new(AtomicI64::new(start)),
            step,
            zone: |_| 0,
        }
    }

    /// Sets the next reading to `millis`.
    pub fn set(&self, millis: i64) {
        self.next.store(millis, Ordering::SeqCst);
    }

    /// The same clock in the time zone whose offset from UTC at an instant is `zone`.
    pub fn in_zone(self, zone: fn(i64) -> i32) -> Self {
        FakeClock { zone, ..self }
    }
}

impl Clock for FakeClock {
    fn now_millis(&self) -> i64 {
        self.next.fetch_add(self.step, Ordering::SeqCst)
    }

    fn utc_offset_seconds(&self, millis: i64) -> i32 {
        (self.zone)(millis)
    }
}
