//! A duration as a number of milliseconds, as the histories and the API write it: a serde
//! module for `#[serde(with = "crate::time::millis")]`, and the conversion itself.

use std::time::Duration;

use serde::{Deserialize, Deserializer, Serializer};

/// `duration` in whole milliseconds; the largest number if it does not fit.
pub fn of(duration: Duration) -> i64 {
    i64::try_from(duration.as_millis()).unwrap_or(i64::MAX)
}

/// Writes `duration` as its number of milliseconds.
pub fn serialize<S: Serializer>(duration: &Duration, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_i64(of(*duration))
}

/// Reads a number of milliseconds; a negative one (written when the clock went back during
/// a run) is read as zero.
pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Duration, D::Error> {
    let millis = i64::deserialize(deserializer)?;
    Ok(Duration::from_millis(millis.max(0).unsigned_abs()))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use d2r_test_tag::tag;
    use serde::{Deserialize, Serialize};

    /// A run with a duration, as a history keeps it.
    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Run {
        #[serde(with = "super")]
        duration: Duration,
    }

    #[tag(unit)]
    #[test]
    fn a_duration_is_counted_in_whole_milliseconds() {
        let durations = [
            Duration::ZERO,
            Duration::from_micros(1999),
            Duration::from_secs(60),
            Duration::MAX,
        ];
        assert_eq!(durations.map(super::of), [0, 1, 60_000, i64::MAX]);
    }

    #[tag(unit)]
    #[test]
    fn a_duration_is_written_in_json_as_its_milliseconds_and_read_back() {
        let run = Run {
            duration: Duration::from_millis(136),
        };
        let json = serde_json::to_string(&run).expect("json");
        assert_eq!(json, r#"{"duration":136}"#);
        assert_eq!(serde_json::from_str::<Run>(&json).expect("read"), run);
    }

    #[tag(unit)]
    #[test]
    fn a_negative_duration_is_read_as_zero() {
        let run = serde_json::from_str::<Run>(r#"{"duration":-25}"#).expect("read");
        assert_eq!(run.duration, Duration::ZERO);
    }

    #[tag(unit)]
    #[test]
    fn a_duration_that_is_not_a_number_is_refused() {
        assert!(serde_json::from_str::<Run>(r#"{"duration":"25"}"#).is_err());
    }
}
