//! Civil date and time of an instant, read on a clock at UTC: the callers add the offset of
//! the local time first.

/// Date and time of the day of an instant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DateTime {
    pub year: i64,
    pub month: i64,
    pub day: i64,
    pub hour: i64,
    pub minute: i64,
    pub second: i64,
}

/// Milliseconds in a day.
pub(crate) const DAY_MILLIS: i64 = 86_400_000;

impl DateTime {
    /// Date and time of `millis` since 1970.
    pub(crate) fn of(millis: i64) -> Self {
        let seconds = millis.div_euclid(1000);
        let (days, time) = (seconds.div_euclid(86_400), seconds.rem_euclid(86_400));
        // civil date of a day number (Howard Hinnant's `civil_from_days`), in eras of 400 years
        let shifted = days + 719_468;
        let era = shifted.div_euclid(146_097);
        let day_of_era = shifted.rem_euclid(146_097);
        let year_of_era =
            (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        // months counted from March, so that February, with its leap day, comes last
        let march_month = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * march_month + 2) / 5 + 1;
        let month = if march_month < 10 {
            march_month + 3
        } else {
            march_month - 9
        };
        DateTime {
            year: year_of_era + era * 400 + i64::from(month <= 2),
            month,
            day,
            hour: time / 3600,
            minute: time % 3600 / 60,
            second: time % 60,
        }
    }
}
