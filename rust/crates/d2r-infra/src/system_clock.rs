//! The clock of the system (`Clock` port).

use std::time::{SystemTime, UNIX_EPOCH};

use d2r_app::clock::Clock;

/// The clock of the system.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_millis(&self) -> i64 {
        epoch_millis(SystemTime::now())
    }
}

/// `time` in milliseconds since 1970, rounded down like `FileTime.toMillis` in Java (also
/// before 1970).
pub(crate) fn epoch_millis(time: SystemTime) -> i64 {
    let nanos = match time.duration_since(UNIX_EPOCH) {
        Ok(after) => after.as_nanos() as i128,
        Err(before) => -(before.duration().as_nanos() as i128),
    };
    nanos.div_euclid(1_000_000) as i64
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    use d2r_app::clock::Clock;

    use super::{SystemClock, epoch_millis};

    #[test]
    fn a_time_is_counted_in_milliseconds_from_1970_rounded_down() {
        // to 100 ns, the resolution of the time of Windows
        let times = [
            UNIX_EPOCH,
            UNIX_EPOCH + Duration::from_nanos(1_767_225_600_123_999_999),
            UNIX_EPOCH - Duration::from_nanos(100),
            UNIX_EPOCH - Duration::from_nanos(1_500_000_100),
        ]
        .map(epoch_millis);
        assert_eq!(times, [0, 1_767_225_600_123, -1, -1501]);
    }

    #[test]
    fn the_system_clock_reads_the_time_of_the_system() {
        let before = epoch_millis(SystemTime::now());
        let now = SystemClock.now_millis();
        let after = epoch_millis(SystemTime::now());
        assert!((before..=after).contains(&now), "{before} {now} {after}");
    }
}
