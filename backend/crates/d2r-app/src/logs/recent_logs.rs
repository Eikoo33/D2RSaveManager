//! The last entries of the logs (`GET /api/logs`): read from the current log file, then from
//! the rolled ones, from the most recent, until enough entries pass the filters.

use crate::logs::log_files::LogFiles;
use crate::logs::log_line::{ReadLine, categories, read_line};
use crate::logs::logs_dto::{LogEntry, RecentLogs};
use crate::page_size::PageSize;
use crate::settings::log_level::LogLevel;

/// Number of entries asked for: from 1 to 1000, 200 when none is asked for.
pub type LogLineCount = PageSize<1000, 200>;

/// The process whose logs are read, each one writing its own files.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum LogSource {
    /// The backend.
    #[default]
    Application,
    /// The overlay above the game.
    Overlay,
}

impl LogSource {
    /// The source whose key in the API is exactly `key` (`application` or `overlay`), none for
    /// any other text.
    pub fn from_key(key: &str) -> Option<LogSource> {
        match key {
            "application" => Some(LogSource::Application),
            "overlay" => Some(LogSource::Overlay),
            _ => None,
        }
    }
}

/// The entries asked for.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LogQuery {
    /// How many entries, at most.
    pub lines: LogLineCount,
    /// The lowest level kept (`Warn`: the warnings and the errors); none = every level.
    pub level: Option<LogLevel>,
    /// The only category kept, exactly; none = every category.
    pub category: Option<String>,
    /// The process whose logs are read.
    pub source: LogSource,
}

impl LogQuery {
    /// Whether `entry` passes the filters.
    fn keeps(&self, entry: &LogEntry) -> bool {
        self.level.is_none_or(|level| entry.level <= level)
            && self
                .category
                .as_ref()
                .is_none_or(|category| entry.category == *category)
    }
}

/// The last `query.lines` entries of `files` that pass the filters of `query`, from the oldest
/// to the most recent, and every category of the logs. An entry is a dated line and its
/// further lines; a further line at the start of a file, before any dated line, is left out.
/// The current file can be missing; the rolled ones are read up to the first missing number.
pub fn recent_logs(files: &impl LogFiles, query: &LogQuery) -> RecentLogs {
    let wanted = query.lines.get() as usize;
    // the most recent first
    let mut kept: Vec<LogEntry> = Vec::new();
    // the current file is missing for an instant, while its process renames it `.1`
    let rolled = (1..).map_while(|number| files.lines(number));
    for lines in files.lines(0).into_iter().chain(rolled) {
        let missing = wanted - kept.len();
        kept.extend(
            entries_of(&lines)
                .into_iter()
                .rev()
                .filter(|entry| query.keeps(entry))
                .take(missing),
        );
        if kept.len() == wanted {
            break;
        }
    }
    kept.reverse();
    RecentLogs {
        entries: kept,
        categories: categories(),
    }
}

/// The entries of the lines of a log file, in their order.
fn entries_of(lines: &[String]) -> Vec<LogEntry> {
    let mut entries: Vec<LogEntry> = Vec::new();
    for line in lines {
        match read_line(line) {
            ReadLine::Event(entry) => entries.push(entry),
            ReadLine::Further(further) => {
                if let Some(entry) = entries.last_mut() {
                    entry.details.push(further.to_owned());
                }
            }
        }
    }
    entries
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{LogLineCount, LogQuery, LogSource, recent_logs};
    use crate::logs::log_line::categories;
    use crate::logs::logs_dto::LogEntry;
    use crate::settings::log_level::LogLevel;
    use crate::testing::log_files::FakeLogFiles;

    /// The dated line of `second`, of `level` and `category`, its message `message`.
    fn dated(second: u8, level: &str, category: &str, message: &str) -> String {
        format!(
            "2026-12-18 13:20:{second:02}.000 {level:<5} {:<12} {message}",
            format!("[{category}]")
        )
    }

    /// The entry of [`dated`], with its further lines `details`.
    fn entry(
        second: u8,
        level: LogLevel,
        category: &str,
        message: &str,
        details: &[&str],
    ) -> LogEntry {
        LogEntry {
            time: format!("2026-12-18 13:20:{second:02}.000"),
            level,
            category: category.to_owned(),
            message: message.to_owned(),
            details: details.iter().map(|line| (*line).to_owned()).collect(),
        }
    }

    /// The messages of the entries of `files` asked by `query`.
    fn messages(files: &FakeLogFiles, query: &LogQuery) -> Vec<String> {
        recent_logs(files, query)
            .entries
            .into_iter()
            .map(|entry| entry.message)
            .collect()
    }

    /// `count` entries asked for, without filters.
    fn last(count: u32) -> LogQuery {
        LogQuery {
            lines: LogLineCount::new(count).expect("a count"),
            ..LogQuery::default()
        }
    }

    #[tag(unit)]
    #[test]
    fn a_source_is_read_from_its_exact_key() {
        assert_eq!(
            LogSource::from_key("application"),
            Some(LogSource::Application)
        );
        assert_eq!(LogSource::from_key("overlay"), Some(LogSource::Overlay));
        assert_eq!(LogSource::from_key("Overlay"), None);
        assert_eq!(LogSource::from_key(""), None);
        assert_eq!(LogSource::default(), LogSource::Application);
    }

    #[tag(unit)]
    #[test]
    fn the_entries_are_the_dated_lines_with_their_further_lines_oldest_first() {
        let files = FakeLogFiles(vec![vec![
            "    before any dated line".to_owned(),
            dated(1, "INFO", "scan", "Scan done"),
            dated(2, "WARN", "git", "git push failed (128):"),
            "    fatal: unable to access".to_owned(),
            "an older line".to_owned(),
            dated(3, "ERROR", "http", "Failed"),
        ]]);
        let logs = recent_logs(&files, &LogQuery::default());
        assert_eq!(
            logs.entries,
            [
                entry(1, LogLevel::Info, "scan", "Scan done", &[]),
                entry(
                    2,
                    LogLevel::Warn,
                    "git",
                    "git push failed (128):",
                    &["fatal: unable to access", "an older line"]
                ),
                entry(3, LogLevel::Error, "http", "Failed", &[]),
            ]
        );
        assert_eq!(logs.categories, categories());
    }

    #[tag(unit)]
    #[test]
    fn the_last_entries_asked_for_are_kept() {
        let files = FakeLogFiles(vec![
            (1..=5)
                .map(|second| dated(second, "INFO", "scan", &format!("m{second}")))
                .collect(),
        ]);
        assert_eq!(messages(&files, &last(2)), ["m4", "m5"]);
        assert_eq!(messages(&files, &last(5)), ["m1", "m2", "m3", "m4", "m5"]);
        assert_eq!(messages(&files, &last(6)), ["m1", "m2", "m3", "m4", "m5"]);
        assert_eq!(LogQuery::default().lines.get(), 200);
    }

    #[tag(unit)]
    #[test]
    fn the_rolled_files_are_read_from_the_most_recent_when_the_current_one_is_not_enough() {
        let files = FakeLogFiles(vec![
            vec![dated(5, "INFO", "scan", "current")],
            vec![
                dated(3, "INFO", "scan", "first rolled"),
                dated(4, "INFO", "scan", "rolled"),
            ],
            vec![
                dated(1, "INFO", "scan", "oldest"),
                dated(2, "INFO", "scan", "old"),
            ],
        ]);
        assert_eq!(messages(&files, &last(1)), ["current"]);
        assert_eq!(messages(&files, &last(2)), ["rolled", "current"]);
        assert_eq!(
            messages(&files, &last(4)),
            ["old", "first rolled", "rolled", "current"]
        );
        assert_eq!(
            messages(&files, &last(10)),
            ["oldest", "old", "first rolled", "rolled", "current"]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_rolled_files_are_read_up_to_the_first_missing_one_while_the_current_one_is_renamed() {
        struct Renamed;
        impl crate::logs::log_files::LogFiles for Renamed {
            fn lines(&self, number: usize) -> Option<Vec<String>> {
                let exists = [1, 2, 4].contains(&number);
                exists.then(|| vec![dated(1, "INFO", "scan", &format!("file {number}"))])
            }
        }
        let read = recent_logs(&Renamed, &LogQuery::default());
        let messages: Vec<String> = read.entries.into_iter().map(|e| e.message).collect();
        assert_eq!(messages, ["file 2", "file 1"]);
    }

    #[tag(unit)]
    #[test]
    fn a_rolled_file_is_not_read_once_the_entries_are_found() {
        // the second file would answer, but it is never asked for
        struct OneFile;
        impl crate::logs::log_files::LogFiles for OneFile {
            fn lines(&self, number: usize) -> Option<Vec<String>> {
                assert_eq!(number, 0, "only the current file is read");
                Some(vec![dated(1, "INFO", "scan", "current")])
            }
        }
        assert_eq!(recent_logs(&OneFile, &last(1)).entries.len(), 1);
    }

    #[tag(unit)]
    #[test]
    fn without_log_files_there_is_no_entry() {
        assert_eq!(
            recent_logs(&FakeLogFiles::default(), &LogQuery::default()).entries,
            []
        );
        let empty = FakeLogFiles(vec![Vec::new(), vec![dated(1, "INFO", "scan", "rolled")]]);
        assert_eq!(messages(&empty, &last(1)), ["rolled"]);
    }

    #[tag(unit)]
    #[test]
    fn the_level_keeps_the_entries_of_that_level_and_the_less_detailed_ones() {
        let files = FakeLogFiles(vec![vec![
            dated(1, "DEBUG", "http", "debug"),
            dated(2, "INFO", "scan", "info"),
            dated(3, "WARN", "git", "warn"),
            dated(4, "ERROR", "server", "error"),
        ]]);
        let at = |level| LogQuery {
            level: Some(level),
            ..LogQuery::default()
        };
        assert_eq!(messages(&files, &at(LogLevel::Error)), ["error"]);
        assert_eq!(messages(&files, &at(LogLevel::Warn)), ["warn", "error"]);
        assert_eq!(
            messages(&files, &at(LogLevel::Info)),
            ["info", "warn", "error"]
        );
        assert_eq!(
            messages(&files, &at(LogLevel::Debug)),
            ["debug", "info", "warn", "error"]
        );
        assert_eq!(
            messages(&files, &LogQuery::default()),
            ["debug", "info", "warn", "error"]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_category_keeps_the_entries_of_exactly_that_category() {
        let files = FakeLogFiles(vec![
            vec![
                dated(3, "INFO", "scan", "scan 2"),
                dated(4, "WARN", "git", "git"),
            ],
            vec![
                dated(1, "INFO", "scan", "scan 1"),
                dated(2, "INFO", "server", "server"),
            ],
        ]);
        let of = |category: &str, count| LogQuery {
            category: Some(category.to_owned()),
            ..last(count)
        };
        assert_eq!(messages(&files, &of("scan", 2)), ["scan 1", "scan 2"]);
        assert_eq!(messages(&files, &of("scan", 1)), ["scan 2"]);
        assert_eq!(messages(&files, &of("Scan", 10)), [""; 0]);
        assert_eq!(messages(&files, &of("unknown", 10)), [""; 0]);
        let both = LogQuery {
            level: Some(LogLevel::Warn),
            category: Some("scan".to_owned()),
            ..LogQuery::default()
        };
        assert_eq!(messages(&files, &both), [""; 0]);
    }
}
