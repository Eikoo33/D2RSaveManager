//! The clock of the system and the time zone of the machine (`Clock` port).

use std::time::{SystemTime, UNIX_EPOCH};

use d2r_app::time::clock::Clock;
use jiff::Timestamp;
use jiff::tz::TimeZone;

/// The clock of the system, in a time zone.
#[derive(Clone, Debug)]
pub struct SystemClock {
    zone: TimeZone,
}

impl SystemClock {
    /// The clock of the system in the time zone of the machine.
    pub fn local() -> Self {
        SystemClock {
            zone: TimeZone::system(),
        }
    }

    /// The clock of the system in `zone`.
    #[cfg(test)]
    fn in_zone(zone: TimeZone) -> Self {
        SystemClock { zone }
    }
}

impl Clock for SystemClock {
    fn now_millis(&self) -> i64 {
        epoch_millis(SystemTime::now())
    }

    fn utc_offset_seconds(&self, millis: i64) -> i32 {
        // the instant, brought back into the range of jiff (years -9999 to 9999)
        let millis = millis.clamp(
            Timestamp::MIN.as_millisecond(),
            Timestamp::MAX.as_millisecond(),
        );
        let instant = Timestamp::from_millisecond(millis).unwrap_or(Timestamp::UNIX_EPOCH);
        self.zone.to_offset(instant).seconds()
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

    use d2r_app::time::clock::Clock;
    use jiff::Timestamp;
    use jiff::tz::TimeZone;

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
        let now = SystemClock::local().now_millis();
        let after = epoch_millis(SystemTime::now());
        assert!((before..=after).contains(&now), "{before} {now} {after}");
    }

    #[test]
    fn the_offset_of_the_zone_follows_summer_time() {
        let paris = SystemClock::in_zone(TimeZone::get("Europe/Paris").expect("tz database"));
        let offsets = [
            1_774_745_999_999, // 2026-03-29 00:59:59.999 UTC, last instant of winter time
            1_774_746_000_000, // 2026-03-29 01:00:00 UTC, first instant of summer time
            1_792_889_999_999, // 2026-10-25 00:59:59.999 UTC, last instant of summer time
            1_792_890_000_000, // 2026-10-25 01:00:00 UTC, back to winter time
        ]
        .map(|millis| paris.utc_offset_seconds(millis));
        assert_eq!(offsets, [3600, 7200, 7200, 3600]);
    }

    #[test]
    fn an_instant_out_of_the_range_of_the_tz_database_takes_the_offset_of_its_bound() {
        let paris = SystemClock::in_zone(TimeZone::get("Europe/Paris").expect("tz database"));
        // year 9999 in winter; year -9999, before 1911, in the mean time of Paris (+0:09:21)
        let offsets = [i64::MAX, i64::MIN].map(|millis| paris.utc_offset_seconds(millis));
        assert_eq!(offsets, [3600, 561]);
    }

    #[test]
    fn the_local_clock_is_in_the_time_zone_of_the_machine() {
        let machine = TimeZone::system();
        let offsets = [1_767_225_600_000, 1_782_907_200_000].map(|millis| {
            let instant = Timestamp::from_millisecond(millis).expect("instant");
            (
                SystemClock::local().utc_offset_seconds(millis),
                machine.to_offset(instant).seconds(),
            )
        });
        assert_eq!(
            offsets.map(|(local, _)| local),
            offsets.map(|(_, machine)| machine)
        );
    }
}
