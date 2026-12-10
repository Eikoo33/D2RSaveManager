//! Dates written in JSON like the Java server (Jackson): an `Instant` (dates of the histories)
//! and a `java.util.Date` (the `timestamp` of the errors that Spring handled itself), both in
//! UTC.

use d2r_app::time::local_time::DateTime;
use d2r_app::time::timestamp::Timestamp;

/// `at` like an `Instant` written by Jackson (`DateTimeFormatter.ISO_INSTANT`):
/// `2026-01-01T10:15:30Z`, the milliseconds only if there are some
/// (`2026-01-01T10:15:30.120Z`).
pub fn iso_instant(at: Timestamp) -> String {
    let millis = at.as_millis();
    let fraction = millis.rem_euclid(1000);
    let fraction = if fraction == 0 {
        String::new()
    } else {
        format!(".{fraction:03}")
    };
    format!("{}{fraction}Z", date_time(millis))
}

/// `at` like a `java.util.Date` written by Jackson (`StdDateFormat`, time zone UTC):
/// `2026-01-01T10:15:30.000+00:00`, the milliseconds always written.
pub fn java_date(at: Timestamp) -> String {
    let millis = at.as_millis();
    format!("{}.{:03}+00:00", date_time(millis), millis.rem_euclid(1000))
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

    /// 2026-01-01T00:00:00Z.
    const NEW_YEAR: i64 = 1_767_225_600_000;

    fn iso_instant(millis: i64) -> String {
        super::iso_instant(Timestamp::from_millis(millis))
    }

    fn java_date(millis: i64) -> String {
        super::java_date(Timestamp::from_millis(millis))
    }

    #[test]
    fn an_instant_without_milliseconds_has_no_fraction() {
        assert_eq!(iso_instant(NEW_YEAR), "2026-01-01T00:00:00Z");
    }

    #[test]
    fn an_instant_writes_its_milliseconds_on_three_digits() {
        let millis = NEW_YEAR + ((10 * 60 + 15) * 60 + 30) * 1000 + 120;
        assert_eq!(iso_instant(millis), "2026-01-01T10:15:30.120Z");
        assert_eq!(iso_instant(NEW_YEAR + 5), "2026-01-01T00:00:00.005Z");
    }

    #[test]
    fn a_date_always_writes_its_milliseconds_and_the_utc_offset() {
        assert_eq!(java_date(NEW_YEAR), "2026-01-01T00:00:00.000+00:00");
        let millis = NEW_YEAR - 1;
        assert_eq!(java_date(millis), "2025-12-31T23:59:59.999+00:00");
    }
}
