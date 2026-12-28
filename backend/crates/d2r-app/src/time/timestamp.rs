//! An instant, to the millisecond, as the clock reads it and as the histories keep it.

use std::ops::Add;
use std::time::Duration;

use serde::{Deserialize, Serialize};

/// An instant, in milliseconds since 1970 (UTC), before 1970 included. Written in JSON as
/// that number of milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Timestamp(i64);

impl Timestamp {
    /// The instant `millis` milliseconds after 1970 (before, if negative).
    pub const fn from_millis(millis: i64) -> Self {
        Timestamp(millis)
    }

    /// Milliseconds since 1970.
    pub const fn as_millis(self) -> i64 {
        self.0
    }

    /// Time from `earlier` to this instant; zero if `earlier` is later (the clock went back).
    pub fn saturating_duration_since(self, earlier: Timestamp) -> Duration {
        Duration::from_millis(self.0.saturating_sub(earlier.0).max(0).unsigned_abs())
    }
}

impl Add<Duration> for Timestamp {
    type Output = Timestamp;

    /// The instant `duration` later, to the millisecond; the last instant if it is beyond.
    fn add(self, duration: Duration) -> Timestamp {
        Timestamp(self.0.saturating_add(super::millis::of(duration)))
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use d2r_test_tag::tag;

    use super::Timestamp;

    #[tag(unit)]
    #[test]
    fn an_instant_is_a_number_of_milliseconds_since_1970() {
        let instants = [0, 1_767_225_600_123, -1501].map(Timestamp::from_millis);
        assert_eq!(
            instants.map(Timestamp::as_millis),
            [0, 1_767_225_600_123, -1501]
        );
        assert!(Timestamp::from_millis(-1) < Timestamp::from_millis(0));
    }

    #[tag(unit)]
    #[test]
    fn a_duration_later_is_counted_in_milliseconds() {
        let at = Timestamp::from_millis(-1000);
        assert_eq!(
            at + Duration::from_millis(1500),
            Timestamp::from_millis(500)
        );
        assert_eq!(at + Duration::from_secs(60), Timestamp::from_millis(59_000));
    }

    #[tag(unit)]
    #[test]
    fn a_duration_beyond_the_last_instant_stops_there() {
        let late = Timestamp::from_millis(i64::MAX - 1);
        assert_eq!(
            late + Duration::from_millis(2),
            Timestamp::from_millis(i64::MAX)
        );
        assert_eq!(
            Timestamp::from_millis(0) + Duration::MAX,
            Timestamp::from_millis(i64::MAX)
        );
    }

    #[tag(unit)]
    #[test]
    fn the_time_since_an_earlier_instant_is_their_difference() {
        let (start, end) = (Timestamp::from_millis(-100), Timestamp::from_millis(150));
        assert_eq!(
            end.saturating_duration_since(start),
            Duration::from_millis(250)
        );
        assert_eq!(end.saturating_duration_since(end), Duration::ZERO);
    }

    #[tag(unit)]
    #[test]
    fn the_time_since_a_later_instant_is_zero() {
        let (start, end) = (Timestamp::from_millis(150), Timestamp::from_millis(100));
        assert_eq!(end.saturating_duration_since(start), Duration::ZERO);
        let extremes = (
            Timestamp::from_millis(i64::MIN),
            Timestamp::from_millis(i64::MAX),
        );
        assert_eq!(
            extremes.1.saturating_duration_since(extremes.0),
            Duration::from_millis(i64::MAX as u64)
        );
    }

    #[tag(unit)]
    #[test]
    fn an_instant_is_written_in_json_as_its_milliseconds_and_read_back() {
        let at = Timestamp::from_millis(-1501);
        let json = serde_json::to_string(&at).expect("json");
        assert_eq!(json, "-1501");
        assert_eq!(serde_json::from_str::<Timestamp>(&json).expect("read"), at);
    }
}
