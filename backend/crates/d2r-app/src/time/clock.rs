//! Port to the clock of the system; the adapter lives in `d2r-infra`.

use crate::time::local_time::DateTime;
use crate::time::timestamp::Timestamp;

/// The current time, and the time zone of the machine (like a `java.time.Clock`, which
/// carries its zone): the dates shown to the user are in local time.
pub trait Clock {
    /// Now.
    fn now(&self) -> Timestamp;

    /// Offset of the local time from UTC, in seconds, at the instant `at`: it changes with
    /// summer time.
    fn utc_offset_seconds(&self, at: Timestamp) -> i32;

    /// Local date and time of the instant `at`, in the time zone of the clock.
    fn local_date_time(&self, at: Timestamp) -> DateTime {
        DateTime::of(at.as_millis() + i64::from(self.utc_offset_seconds(at)) * 1000)
    }
}

#[cfg(test)]
mod tests {
    use super::Clock;
    use crate::testing::clock::FakeClock;
    use crate::time::local_time::DateTime;
    use crate::time::timestamp::Timestamp;

    /// 2026-01-01T00:00:00Z.
    const NEW_YEAR: i64 = 1_767_225_600_000;

    #[test]
    fn the_local_date_time_adds_the_offset_of_the_instant() {
        // one hour ahead of UTC before the new year, two hours behind from it
        let clock =
            FakeClock::new(0, 0).in_zone(|millis| if millis < NEW_YEAR { 3600 } else { -7200 });
        let times = [NEW_YEAR - 1, NEW_YEAR + 500]
            .map(|millis| clock.local_date_time(Timestamp::from_millis(millis)));
        let at = |year, month, day, hour, minute, second| DateTime {
            year,
            month,
            day,
            hour,
            minute,
            second,
        };
        assert_eq!(
            times,
            [at(2026, 1, 1, 0, 59, 59), at(2025, 12, 31, 22, 0, 0)]
        );
    }
}
