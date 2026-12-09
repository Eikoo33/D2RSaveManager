//! Port to the clock of the system; the adapter lives in `d2r-infra`.

/// The current time.
pub trait Clock {
    /// Milliseconds since 1970.
    fn now_millis(&self) -> i64;
}
