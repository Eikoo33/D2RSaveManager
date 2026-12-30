//! The format of a line of the logs, written by the logs of the backend (`logging` of
//! `d2r-server`) and read back by [`super::recent_logs`]: one source for both.
//!
//! ```text
//! 2026-12-18 13:20:56.508 INFO  [scan]       Scan (SCHEDULED): 89 characters, 2868 items in 58 ms
//! 2026-12-18 13:21:02.113 WARN  [git]        git push failed (128):
//!     fatal: unable to access '…'
//! ```
//!
//! An event is a dated line: its local time with milliseconds, its level and its category
//! aligned, then the first line of its message; each further line of the message follows,
//! indented by [`INDENT`].

use crate::logs::logs_dto::LogEntry;
use crate::settings::log_level::LogLevel;
use crate::time::local_time::DateTime;

/// The categories of the events, by the module that logs them: the first whose module is the
/// target of the event, or one of its parents, gives it; [`OTHER_CATEGORY`] for any other
/// target. An adapter of `d2r_infra` takes the category of the module of `d2r_app` whose port
/// it serves.
pub const CATEGORIES: [(&str, &str); 24] = [
    ("d2r_app::scan::scan_history", "history"),
    ("d2r_app::scan", "scan"),
    ("d2r_app::backup::git_sync", "git"),
    ("d2r_infra::git_process", "git"),
    ("d2r_app::backup::backup_history", "history"),
    ("d2r_app::backup", "backup"),
    ("d2r_infra::fs_backup_target", "backup"),
    ("d2r_infra::game_probe", "backup"),
    ("d2r_app::item_move", "move"),
    ("d2r_infra::json_move_buffer_store", "move"),
    ("d2r_app::settings", "settings"),
    ("d2r_infra::json_settings_store", "settings"),
    ("d2r_app::archive", "archive"),
    ("d2r_app::favourites", "favourites"),
    ("d2r_infra::json_favourites_store", "favourites"),
    ("d2r_app::history", "history"),
    ("d2r_infra::json_history_store", "history"),
    ("d2r_app::collection", "collection"),
    ("d2r_infra::json_collection_store", "collection"),
    ("d2r_app::data", "data"),
    ("d2r_infra::data_folder", "data"),
    ("d2r_http", "http"),
    ("d2r_server", "server"),
    ("d2r_overlay", "overlay"),
];

/// The category of the events of any target that [`CATEGORIES`] does not name.
pub const OTHER_CATEGORY: &str = "app";

/// Width of the category between its brackets, that of the longest one (`[favourites]`): the
/// messages start at the same column.
pub const CATEGORY_WIDTH: usize = 12;

/// Indentation of each further line of a message.
pub const INDENT: &str = "    ";

/// Width of the level, that of the longest one (`ERROR`).
const LEVEL_WIDTH: usize = 5;

/// The shape of the time that starts a line, `0` for a digit: `2026-12-18 13:20:56.508`.
const TIME_SHAPE: &str = "0000-00-00 00:00:00.000";

/// The short category of the events of `target`, the module that logs them (see
/// [`CATEGORIES`]).
pub fn category(target: &str) -> &'static str {
    CATEGORIES
        .iter()
        .find(|(module, _)| {
            target
                .strip_prefix(module)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
        })
        .map_or(OTHER_CATEGORY, |(_, category)| category)
}

/// Every category of the logs, [`OTHER_CATEGORY`] included, sorted, each once.
pub fn categories() -> Vec<&'static str> {
    let mut categories: Vec<&'static str> =
        CATEGORIES.iter().map(|(_, category)| *category).collect();
    categories.push(OTHER_CATEGORY);
    categories.sort_unstable();
    categories.dedup();
    categories
}

/// The text of an event of `level` (its label, `INFO`) logged by `target` at the local time
/// `local` and its `millisecond`: its dated line, then each further line of `message`
/// indented, each line ended by a line feed.
pub fn line(
    local: &DateTime,
    millisecond: i64,
    level: &str,
    target: &str,
    message: &str,
) -> String {
    let mut line = format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{millisecond:03} {level:<LEVEL_WIDTH$} {:<CATEGORY_WIDTH$} ",
        local.year,
        local.month,
        local.day,
        local.hour,
        local.minute,
        local.second,
        format!("[{}]", category(target)),
    );
    for (number, part) in message.lines().enumerate() {
        if number > 0 {
            line.push('\n');
            line.push_str(INDENT);
        }
        line.push_str(part);
    }
    line.push('\n');
    line
}

/// A line of a log file, as read back.
#[derive(Debug, PartialEq)]
pub enum ReadLine<'a> {
    /// A dated line: an event, without its further lines yet.
    Event(LogEntry),
    /// Any other line: a further line of the event before it, without its indentation (a line
    /// that does not follow the format, of an older version or cut, is kept whole).
    Further(&'a str),
}

/// The line `line` of a log file (without its line feed) read back.
pub fn read_line(line: &str) -> ReadLine<'_> {
    event(line).map_or_else(
        || ReadLine::Further(line.strip_prefix(INDENT).unwrap_or(line)),
        ReadLine::Event,
    )
}

/// The event of the dated line `line`, none if it is not one.
fn event(line: &str) -> Option<LogEntry> {
    let time = line.get(..TIME_SHAPE.len()).filter(|time| is_time(time))?;
    let rest = line[time.len()..].strip_prefix(' ')?;
    let level = LogLevel::from_label(rest.get(..LEVEL_WIDTH)?.trim_end())?;
    let (category, rest) = rest[LEVEL_WIDTH..].strip_prefix(" [")?.split_once(']')?;
    // the category padded to its width, then a space
    let padding = CATEGORY_WIDTH.saturating_sub(category.len() + 2) + 1;
    let message = rest
        .get(..padding)
        .filter(|spaces| spaces.bytes().all(|byte| byte == b' '))
        .map(|_| &rest[padding..])?;
    Some(LogEntry {
        time: time.to_owned(),
        level,
        category: category.to_owned(),
        message: message.to_owned(),
        details: Vec::new(),
    })
}

/// Whether `text`, of the length of [`TIME_SHAPE`] in bytes, has its shape (a character of
/// several bytes never does).
fn is_time(text: &str) -> bool {
    text.chars()
        .zip(TIME_SHAPE.chars())
        .all(|(c, shape)| match shape {
            '0' => c.is_ascii_digit(),
            _ => c == shape,
        })
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{CATEGORY_WIDTH, ReadLine, categories, category, line, read_line};
    use crate::logs::logs_dto::LogEntry;
    use crate::settings::log_level::LogLevel;
    use crate::time::local_time::DateTime;

    /// 2026-12-09 21:01:35 (local time).
    fn local() -> DateTime {
        DateTime::of(1_796_850_095_823)
    }

    /// The event of `level` and `category` at 2026-12-09 21:01:35.823, `message` without
    /// further lines.
    fn event(level: LogLevel, category: &str, message: &str) -> ReadLine<'static> {
        ReadLine::Event(LogEntry {
            time: "2026-12-09 21:01:35.823".to_owned(),
            level,
            category: category.to_owned(),
            message: message.to_owned(),
            details: Vec::new(),
        })
    }

    #[tag(unit)]
    #[test]
    fn the_category_is_the_part_of_the_application_that_logs() {
        for (target, expected) in [
            ("d2r_app::scan", "scan"),
            ("d2r_app::scan::library", "scan"),
            ("d2r_app::scan::scan_history", "history"),
            ("d2r_app::backup::backup_history", "history"),
            ("d2r_app::backup::git_sync", "git"),
            ("d2r_infra::git_process", "git"),
            ("d2r_app::backup", "backup"),
            ("d2r_app::backup::copies", "backup"),
            ("d2r_app::item_move::buffer", "move"),
            ("d2r_app::settings", "settings"),
            ("d2r_app::archive", "archive"),
            ("d2r_app::favourites::favourites_service", "favourites"),
            ("d2r_app::history::guarded", "history"),
            ("d2r_app::collection::collection_store", "collection"),
            ("d2r_http::api_error", "http"),
            ("d2r_http", "http"),
            ("d2r_server::startup", "server"),
            ("d2r_infra::json_favourites_store", "favourites"),
            ("d2r_infra::json_settings_store", "settings"),
            ("d2r_infra::json_history_store", "history"),
            ("d2r_infra::json_collection_store", "collection"),
            ("d2r_app::data::data_export", "data"),
            ("d2r_infra::data_folder", "data"),
            ("d2r_infra::json_move_buffer_store", "move"),
            ("d2r_infra::fs_backup_target", "backup"),
            ("d2r_infra::game_probe", "backup"),
            ("d2r_infra::fs_save_store", "app"),
            ("d2r_infra::versioned_json", "app"),
            ("d2r_infra::csv_zip_writer", "app"),
            ("d2r_app::scanner", "app"),
            ("d2r_overlay::shell", "overlay"),
            ("d2r_app::backup_more", "app"),
            ("tower_http::trace", "app"),
        ] {
            assert_eq!(category(target), expected, "{target}");
        }
    }

    #[tag(unit)]
    #[test]
    fn the_categories_are_every_one_of_the_table_and_app_sorted_once() {
        assert_eq!(
            categories(),
            [
                "app",
                "archive",
                "backup",
                "collection",
                "data",
                "favourites",
                "git",
                "history",
                "http",
                "move",
                "overlay",
                "scan",
                "server",
                "settings",
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_longest_category_fills_its_width() {
        let longest = categories().into_iter().map(str::len).max();
        assert_eq!(longest.map(|length| length + 2), Some(CATEGORY_WIDTH));
    }

    #[tag(unit)]
    #[test]
    fn a_line_has_the_time_the_level_and_the_category_aligned_then_the_message() {
        assert_eq!(
            line(&local(), 823, "INFO", "d2r_app::scan::library", "Scan done"),
            "2026-12-09 21:01:35.823 INFO  [scan]       Scan done\n"
        );
        assert_eq!(
            line(&local(), 5, "ERROR", "d2r_app::favourites", "Kept"),
            "2026-12-09 21:01:35.005 ERROR [favourites] Kept\n"
        );
        assert_eq!(
            line(&DateTime::of(0), 0, "WARN", "other", ""),
            "1970-01-01 00:00:00.000 WARN  [app]        \n"
        );
    }

    #[tag(unit)]
    #[test]
    fn each_further_line_of_a_message_is_indented() {
        assert_eq!(
            line(
                &local(),
                823,
                "WARN",
                "d2r_infra::git_process",
                "git push failed (128):\nfatal: unable to access\r\n\nCould not resolve host\n"
            ),
            "2026-12-09 21:01:35.823 WARN  [git]        git push failed (128):\n    fatal: \
             unable to access\n    \n    Could not resolve host\n"
        );
    }

    #[tag(unit)]
    #[test]
    fn a_dated_line_is_read_back_as_an_event() {
        assert_eq!(
            read_line("2026-12-09 21:01:35.823 INFO  [scan]       Scan done"),
            event(LogLevel::Info, "scan", "Scan done")
        );
        assert_eq!(
            read_line("2026-12-09 21:01:35.823 ERROR [favourites] Kept: [a]  b "),
            event(LogLevel::Error, "favourites", "Kept: [a]  b ")
        );
        assert_eq!(
            read_line("2026-12-09 21:01:35.823 DEBUG [app]         indented"),
            event(LogLevel::Debug, "app", " indented")
        );
        assert_eq!(
            read_line("2026-12-09 21:01:35.823 WARN  [app]        "),
            event(LogLevel::Warn, "app", "")
        );
        // a category longer than the width: a single space after it
        assert_eq!(
            read_line("2026-12-09 21:01:35.823 INFO  [a-long-category] Done"),
            event(LogLevel::Info, "a-long-category", "Done")
        );
    }

    #[tag(unit)]
    #[test]
    fn every_line_written_is_read_back_as_its_event_and_further_lines() {
        let written = line(
            &local(),
            823,
            "WARN",
            "d2r_server",
            "Failed:\n first\nsecond",
        );
        let read: Vec<ReadLine> = written.lines().map(read_line).collect();
        assert_eq!(
            read,
            [
                event(LogLevel::Warn, "server", "Failed:"),
                ReadLine::Further(" first"),
                ReadLine::Further("second"),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_line_that_does_not_follow_the_format_is_a_further_line_kept_whole() {
        for other in [
            "",
            "plain text",
            // the format of the versions before 1.6
            "2026-12-09T21:01:35.823+01:00  INFO d2r_server::startup: Listening",
            // cut
            "2026-12-09 21:01:35.823 INFO  [scan]",
            "2026-12-09 21:01:35.823 INFO  [scan]      ",
            "2026-12-09 21:01:35.823 INFO  [scan",
            "2026-12-09 21:01:35.823 INF",
            "2026-12-09 21:01:3",
            // a character out of the shape, everywhere in turn
            "2026x12-09 21:01:35.823 INFO  [scan]       Done",
            "2026-12-09T21:01:35.823 INFO  [scan]       Done",
            "2026-12-09 21-01:35.823 INFO  [scan]       Done",
            "2026-12-09 21:01:35,823 INFO  [scan]       Done",
            "2026-12-09 21:01:3a.823 INFO  [scan]       Done",
            "x026-12-09 21:01:35.823 INFO  [scan]       Done",
            "2026-12-09 21:01:35.823_INFO  [scan]       Done",
            "2026-12-09 21:01:35.823 TRACE [scan]       Done",
            "2026-12-09 21:01:35.823 info  [scan]       Done",
            "2026-12-09 21:01:35.823 INFO   [scan]      Done",
            "2026-12-09 21:01:35.823 INFO  scan         Done",
            "2026-12-09 21:01:35.823 INFO  [scan]      xDone",
            "2026-12-09 21:01:35.823 INFO  [scan]x      Done",
            "2026-12-09 21:01:35.823 INFO  [favourites]Done",
            // a character of several bytes where the level or the time is
            "2026-12-09 21:01:35.823 INFÉ [scan]       Done",
            "2026-12-09 21:01:35.82é INFO  [scan]       Done",
        ] {
            assert_eq!(read_line(other), ReadLine::Further(other), "{other:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn an_indented_line_is_a_further_line_without_its_indentation() {
        assert_eq!(
            read_line("    fatal: unable to access"),
            ReadLine::Further("fatal: unable to access")
        );
        assert_eq!(read_line("      two more"), ReadLine::Further("  two more"));
        assert_eq!(read_line("    "), ReadLine::Further(""));
        assert_eq!(read_line("   three"), ReadLine::Further("   three"));
    }
}
