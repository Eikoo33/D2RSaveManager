//! The entries of the logs, as `GET /api/logs` serves them.

use serde::{Serialize, Serializer};

use crate::settings::log_level::LogLevel;

/// An entry of the logs: a dated line and its further lines.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LogEntry {
    /// Local time of the event, as the line writes it: `2026-12-18 13:20:56.508`.
    pub time: String,
    /// Level of the event, written as its label (`ERROR`, `WARN`, `INFO` or `DEBUG`).
    #[serde(serialize_with = "label")]
    pub level: LogLevel,
    /// Category of the event: the part of the application that logged it (`scan`).
    pub category: String,
    /// First line of the message.
    pub message: String,
    /// Further lines of the message, without their indentation.
    pub details: Vec<String>,
}

/// The last entries of the logs and every category they can have.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RecentLogs {
    /// The entries kept, from the oldest to the most recent.
    pub entries: Vec<LogEntry>,
    /// Every category of the logs, sorted.
    pub categories: Vec<&'static str>,
}

/// `level` written as its label.
fn label<S: Serializer>(level: &LogLevel, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(level.label())
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{LogEntry, RecentLogs};
    use crate::settings::log_level::LogLevel;

    #[tag(unit)]
    #[test]
    fn the_last_entries_are_written_with_the_names_of_the_api_the_level_as_its_label() {
        let logs = RecentLogs {
            entries: vec![LogEntry {
                time: "2026-12-18 13:21:02.113".to_owned(),
                level: LogLevel::Warn,
                category: "git".to_owned(),
                message: "git push failed (128):".to_owned(),
                details: vec!["fatal: unable to access".to_owned()],
            }],
            categories: vec!["app", "git"],
        };
        assert_eq!(
            serde_json::to_string(&logs).expect("serializable"),
            r#"{"entries":[{"time":"2026-12-18 13:21:02.113","level":"WARN","category":"git","message":"git push failed (128):","details":["fatal: unable to access"]}],"categories":["app","git"]}"#
        );
    }
}
