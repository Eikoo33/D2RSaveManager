//! The clock of the system and the time zone of the machine (`Clock` port).

use std::time::{SystemTime, UNIX_EPOCH};

use d2r_app::time::clock::Clock;
use d2r_app::time::timestamp::Timestamp;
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
    fn now(&self) -> Timestamp {
        timestamp_of(SystemTime::now())
    }

    fn utc_offset_seconds(&self, at: Timestamp) -> i32 {
        // the instant, brought back into the range of jiff (years -9999 to 9999)
        let millis = at.as_millis().clamp(
            jiff::Timestamp::MIN.as_millisecond(),
            jiff::Timestamp::MAX.as_millisecond(),
        );
        let instant =
            jiff::Timestamp::from_millisecond(millis).unwrap_or(jiff::Timestamp::UNIX_EPOCH);
        self.zone.to_offset(instant).seconds()
    }
}

/// `time` to the millisecond, rounded down (towards the past, also before 1970).
pub(crate) fn timestamp_of(time: SystemTime) -> Timestamp {
    let nanos = match time.duration_since(UNIX_EPOCH) {
        Ok(after) => after.as_nanos() as i128,
        Err(before) => -(before.duration().as_nanos() as i128),
    };
    // a `SystemTime` stays far within the milliseconds of an `i64`: the clamp never acts
    let millis = nanos
        .div_euclid(1_000_000)
        .clamp(i64::MIN.into(), i64::MAX.into());
    Timestamp::from_millis(i64::try_from(millis).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    use d2r_app::time::clock::Clock;
    use d2r_app::time::timestamp::Timestamp;
    use d2r_test_tag::tag;
    use jiff::tz::TimeZone;

    use super::{SystemClock, timestamp_of};

    #[tag(unit)]
    #[test]
    fn a_time_is_counted_in_milliseconds_from_1970_rounded_down() {
        // to 100 ns, the resolution of the time of Windows
        let times = [
            UNIX_EPOCH,
            UNIX_EPOCH + Duration::from_nanos(1_767_225_600_123_999_999),
            UNIX_EPOCH - Duration::from_nanos(100),
            UNIX_EPOCH - Duration::from_nanos(1_500_000_100),
        ]
        .map(|time| timestamp_of(time).as_millis());
        assert_eq!(times, [0, 1_767_225_600_123, -1, -1501]);
    }

    #[tag(unit)]
    #[test]
    fn the_system_clock_reads_the_time_of_the_system() {
        let before = timestamp_of(SystemTime::now());
        let now = SystemClock::local().now();
        let after = timestamp_of(SystemTime::now());
        assert!(
            (before..=after).contains(&now),
            "{before:?} {now:?} {after:?}"
        );
    }

    #[tag(unit)]
    #[test]
    fn the_offset_of_the_zone_follows_summer_time() {
        let paris = SystemClock::in_zone(TimeZone::get("Europe/Paris").expect("tz database"));
        let offsets = [
            1_774_745_999_999, // 2026-03-29 00:59:59.999 UTC, last instant of winter time
            1_774_746_000_000, // 2026-03-29 01:00:00 UTC, first instant of summer time
            1_792_889_999_999, // 2026-10-25 00:59:59.999 UTC, last instant of summer time
            1_792_890_000_000, // 2026-10-25 01:00:00 UTC, back to winter time
        ]
        .map(|millis| paris.utc_offset_seconds(Timestamp::from_millis(millis)));
        assert_eq!(offsets, [3600, 7200, 7200, 3600]);
    }

    #[tag(unit)]
    #[test]
    fn an_instant_out_of_the_range_of_the_tz_database_takes_the_offset_of_its_bound() {
        let paris = SystemClock::in_zone(TimeZone::get("Europe/Paris").expect("tz database"));
        // year 9999 in winter; year -9999, before 1911, in the mean time of Paris (+0:09:21)
        let offsets = [i64::MAX, i64::MIN]
            .map(|millis| paris.utc_offset_seconds(Timestamp::from_millis(millis)));
        assert_eq!(offsets, [3600, 561]);
    }

    #[tag(unit)]
    #[test]
    fn the_local_clock_is_in_the_time_zone_of_the_machine() {
        let machine = TimeZone::system();
        let offsets = [1_767_225_600_000, 1_782_907_200_000].map(|millis| {
            let instant = jiff::Timestamp::from_millisecond(millis).expect("instant");
            (
                SystemClock::local().utc_offset_seconds(Timestamp::from_millis(millis)),
                machine.to_offset(instant).seconds(),
            )
        });
        assert_eq!(
            offsets.map(|(local, _)| local),
            offsets.map(|(_, machine)| machine)
        );
    }
}
