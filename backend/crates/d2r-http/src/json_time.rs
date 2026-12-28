//! Dates written in JSON by the API: RFC 3339 in UTC, with three fraction digits
//! (`2026-01-01T10:15:30.120Z`), for the `timestamp` of the errors and the `startedAt` of the
//! histories.

use d2r_app::time::local_time::DateTime;
use d2r_app::time::timestamp::Timestamp;

/// `at` in RFC 3339, UTC, the milliseconds always written: `2026-01-01T10:15:30.000Z`.
pub(crate) fn rfc3339_millis(at: Timestamp) -> String {
    let millis = at.as_millis();
    format!("{}.{:03}Z", date_time(millis), millis.rem_euclid(1000))
}

/// `2026-01-01T10:15:30`: date and time of `millis`, to the second.
fn date_time(millis: i64) -> String {
    let t = DateTime::of(millis);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
        t.year, t.month, t.day, t.hour, t.minute, t.second
    )
}

#[cfg(test)]
mod tests {
    use d2r_app::time::timestamp::Timestamp;
    use d2r_test_tag::tag;

    /// 2026-01-01T00:00:00Z.
    const NEW_YEAR: i64 = 1_767_225_600_000;

    fn rfc3339_millis(millis: i64) -> String {
        super::rfc3339_millis(Timestamp::from_millis(millis))
    }

    #[tag(unit)]
    #[test]
    fn a_date_is_written_in_utc_with_its_milliseconds_on_three_digits() {
        assert_eq!(rfc3339_millis(NEW_YEAR), "2026-01-01T00:00:00.000Z");
        assert_eq!(rfc3339_millis(NEW_YEAR + 5), "2026-01-01T00:00:00.005Z");
        let millis = NEW_YEAR + ((10 * 60 + 15) * 60 + 30) * 1000 + 120;
        assert_eq!(rfc3339_millis(millis), "2026-01-01T10:15:30.120Z");
        assert_eq!(rfc3339_millis(NEW_YEAR - 1), "2025-12-31T23:59:59.999Z");
    }
}
