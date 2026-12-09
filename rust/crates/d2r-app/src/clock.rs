//! Port to the clock of the system; the adapter lives in `d2r-infra`.

/// The current time, and the time zone of the machine (like a `java.time.Clock`, which
/// carries its zone): the dates shown to the user are in local time.
pub trait Clock {
    /// Milliseconds since 1970.
    fn now_millis(&self) -> i64;

    /// Offset of the local time from UTC, in seconds, at the instant `millis` (milliseconds
    /// since 1970): it changes with summer time.
    fn utc_offset_seconds(&self, millis: i64) -> i32;
}
