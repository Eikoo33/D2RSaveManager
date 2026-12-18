//! Logs of the backend: the events from `INFO` up, written to the console and to a file rolled
//! by size in the `logs` folder of the data folder, one line per event:
//! `2026-12-18 13:20:56.508 INFO  [scan]       Scan (SCHEDULED): 89 characters…`, in local
//! time, the level and the category aligned, each further line of the message indented.

use std::fmt;
use std::path::Path;
use std::sync::{Arc, Mutex};

use d2r_app::scan::save_files::case_key;
use d2r_app::settings::log_level::{LogLevel, LogLevelSwitch};
use d2r_app::time::clock::Clock;
use d2r_infra::rolling_file::RollingFile;
use tracing::{Dispatch, Event, Subscriber};
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::fmt::format::Writer;
use tracing_subscriber::fmt::writer::BoxMakeWriter;
use tracing_subscriber::fmt::{FmtContext, FormatEvent, FormatFields};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::registry::LookupSpan;
use tracing_subscriber::{Registry, fmt as format, reload};

/// Name of the log file, `d2r-save-manager.log` (then `.1.log`… once rolled).
const NAME: &str = "d2r-save-manager";

/// The categories of the events, by the module that logs them: the first whose module is the
/// target of the event, or one of its parents, gives it; `app` for any other target. An
/// adapter of `d2r_infra` takes the category of the module of `d2r_app` whose port it serves.
const CATEGORIES: [(&str, &str); 17] = [
    ("d2r_app::scan", "scan"),
    ("d2r_app::backup::git_sync", "git"),
    ("d2r_infra::git_process", "git"),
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
    ("d2r_http", "http"),
    ("d2r_server", "server"),
];

/// Width of the category between its brackets, that of the longest one (`[favourites]`): the
/// messages start at the same column.
const CATEGORY_WIDTH: usize = 12;

/// Indentation of each further line of a message.
const INDENT: &str = "    ";

/// The clock that times the logs, in the local time zone.
pub type LogClock = Arc<dyn Clock + Send + Sync>;

/// The log file: in the `logs` folder of `data_dir`, rolled beyond `max_bytes`, `kept` rolled
/// files kept.
#[derive(Clone, Copy, Debug)]
pub struct LogFile<'a> {
    /// The data folder.
    pub data_dir: &'a Path,
    /// Size beyond which the file rolls.
    pub max_bytes: u64,
    /// Rolled files kept, the most recent ones.
    pub kept: usize,
}

/// Switch of the level of the logs of a subscriber given by [`dispatch`].
#[derive(Clone)]
pub struct LevelSwitch(reload::Handle<LevelFilter, Registry>);

impl LogLevelSwitch for LevelSwitch {
    fn set(&self, level: LogLevel) {
        let filter = match level {
            LogLevel::Error => LevelFilter::ERROR,
            LogLevel::Warn => LevelFilter::WARN,
            LogLevel::Info => LevelFilter::INFO,
            LogLevel::Debug => LevelFilter::DEBUG,
        };
        // the subscriber dropped: no logs left to filter
        let _ = self.0.reload(filter);
    }
}

/// The subscriber of the logs, timed by `clock`, writing to `console` and, given a log file,
/// to it (if it cannot be opened, the logs go to the console alone, which says so), from
/// `INFO` up until its switch says otherwise. The folder of the Windows user `user_profile`
/// (`USERPROFILE`), if not empty, is written [`USER_PROFILE`] in every line.
pub fn dispatch(
    file: Option<LogFile<'_>>,
    console: BoxMakeWriter,
    clock: LogClock,
    user_profile: Option<&str>,
) -> (Dispatch, LevelSwitch) {
    let mut refused = None;
    let file = file.and_then(
        |LogFile {
             data_dir,
             max_bytes,
             kept,
         }| {
            let folder = data_dir.join("logs");
            RollingFile::open(&folder, NAME, max_bytes, kept)
                .map_err(|error| refused = Some((folder, error)))
                .ok()
        },
    );
    let lines = Lines {
        clock,
        user_profile: user_profile
            .filter(|profile| !profile.is_empty())
            .map(str::to_owned),
    };
    let (level, switch) = reload::Layer::new(LevelFilter::INFO);
    // the file first: a line read on the console is already in the file
    let subscriber = Registry::default()
        .with(level)
        .with(file.map(|file| {
            format::layer()
                .event_format(lines.clone())
                .with_writer(Mutex::new(file))
        }))
        .with(format::layer().event_format(lines).with_writer(console));
    let logs = Dispatch::new(subscriber);
    // reported on the console alone, the logs going on there
    if let Some((folder, error)) = refused {
        tracing::dispatcher::with_default(&logs, || {
            tracing::warn!("Cannot write the logs to {}: {error}", folder.display());
        });
    }
    (logs, LevelSwitch(switch))
}

/// Writes the line of an event, timed by its clock in local time, the folder of the user
/// masked.
#[derive(Clone)]
struct Lines {
    clock: LogClock,
    /// The folder of the Windows user, not empty; none = nothing masked.
    user_profile: Option<String>,
}

impl<S, N> FormatEvent<S, N> for Lines
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
{
    fn format_event(
        &self,
        context: &FmtContext<'_, S, N>,
        mut writer: Writer<'_>,
        event: &Event<'_>,
    ) -> fmt::Result {
        let mut message = String::new();
        context.format_fields(Writer::new(&mut message), event)?;
        let metadata = event.metadata();
        writer.write_str(&self.line(metadata.level().as_str(), metadata.target(), &message))
    }
}

impl Lines {
    /// The line of an event of `level` logged by `target`: its time, its level and its
    /// category aligned, then its `message`, each further line of it indented.
    fn line(&self, level: &str, target: &str, message: &str) -> String {
        let now = self.clock.now();
        let local = self.clock.local_date_time(now);
        let mut line = format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03} {level:<5} {:<CATEGORY_WIDTH$} ",
            local.year,
            local.month,
            local.day,
            local.hour,
            local.minute,
            local.second,
            now.as_millis().rem_euclid(1000),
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
        match &self.user_profile {
            Some(profile) => masked(&line, profile),
            None => line,
        }
    }
}

/// The short category of the events of `target`, the module that logs them (see
/// [`CATEGORIES`]).
fn category(target: &str) -> &'static str {
    CATEGORIES
        .iter()
        .find(|(module, _)| {
            target
                .strip_prefix(module)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
        })
        .map_or("app", |(_, category)| category)
}

/// What the folder of the Windows user is written as in the logs.
pub const USER_PROFILE: &str = "%USERPROFILE%";

/// `line` with each occurrence of the folder `profile` (not empty), regardless of case (see
/// [`case_key`]), written [`USER_PROFILE`], where a path name ends after it: never at the start
/// of a longer name (see [`continues_a_name`]).
fn masked(line: &str, profile: &str) -> String {
    let mut masked = String::with_capacity(line.len());
    // bytes of `line` already in `masked`
    let mut copied = 0;
    for (index, _) in line.char_indices() {
        if index < copied {
            continue;
        }
        if let Some(length) = starting_with(&line[index..], profile)
            .filter(|length| !line[index + length..].starts_with(continues_a_name))
        {
            masked.push_str(&line[copied..index]);
            masked.push_str(USER_PROFILE);
            copied = index + length;
        }
    }
    masked.push_str(&line[copied..]);
    masked
}

/// Whether `c`, after the folder of the user, makes it the start of a longer name: a letter, a
/// digit, `_` or `-` (a separator, a space, a quote or a punctuation mark ends the name).
fn continues_a_name(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '-'
}

/// The length in bytes of the start of `text` that is `prefix` regardless of case, none if
/// `text` does not start with it.
fn starting_with(text: &str, prefix: &str) -> Option<usize> {
    let mut chars = text.chars();
    let mut length = 0;
    for expected in prefix.chars() {
        let c = chars
            .next()
            .filter(|c| case_key(*c) == case_key(expected))?;
        length += c.len_utf8();
    }
    Some(length)
}

/// Installs `logs` for the whole process: the logs of the executable.
pub fn install_globally(logs: Dispatch) {
    // a single installation per process, done by the executable
    let _ = tracing::dispatcher::set_global_default(logs);
}

#[cfg(test)]
mod tests {
    use std::fs::{self, File};
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};

    use d2r_app::time::clock::Clock;
    use d2r_app::time::timestamp::Timestamp;
    use tracing_subscriber::fmt::writer::BoxMakeWriter;

    use d2r_app::settings::log_level::{LogLevel, LogLevelSwitch};

    use super::{LogClock, LogFile, category, dispatch, masked};
    use tempfile::TempDir;

    /// A clock stopped at `millis`, `offset` seconds ahead of UTC.
    struct StoppedClock {
        millis: i64,
        offset: i32,
    }

    impl Clock for StoppedClock {
        fn now(&self) -> Timestamp {
            Timestamp::from_millis(self.millis)
        }

        fn utc_offset_seconds(&self, at: Timestamp) -> i32 {
            assert_eq!(at.as_millis(), self.millis);
            self.offset
        }
    }

    /// 2026-12-09T21:01:35.823Z, in a zone `offset` seconds ahead of UTC.
    fn clock(offset: i32) -> LogClock {
        Arc::new(StoppedClock {
            millis: 1_796_850_095_823,
            offset,
        })
    }

    /// The log file of the data folder `dir`, rolled beyond 10 MiB.
    fn log_file(dir: &Path) -> Option<LogFile<'_>> {
        Some(LogFile {
            data_dir: dir,
            max_bytes: 10 << 20,
            kept: 5,
        })
    }

    /// The console of a test: a file of its folder `dir`, and the writer to it.
    fn console(dir: &Path) -> (PathBuf, BoxMakeWriter) {
        let path = dir.join("console.txt");
        let file = File::create(&path).unwrap();
        (path, BoxMakeWriter::new(Mutex::new(file)))
    }

    /// Length of the time that starts a line, `2026-12-09 21:01:35.823 `.
    const TIME: usize = 24;

    /// The lines of the file `path`, without the time that starts each of them.
    fn untimed(path: &Path) -> Vec<String> {
        fs::read_to_string(path)
            .unwrap()
            .lines()
            .map(|line| line[TIME..].to_owned())
            .collect()
    }

    #[test]
    fn the_events_from_info_up_are_written_to_the_console_and_the_log_file_of_the_data_folder() {
        let dir = TempDir::new().expect("temporary folder");
        let (console, writer) = console(dir.path());
        let (logs, _) = dispatch(log_file(dir.path()), writer, clock(0), None);
        tracing::dispatcher::with_default(&logs, || {
            tracing::debug!("not kept");
            tracing::info!("Listening");
            tracing::warn!("Careful");
        });
        drop(logs);

        let expected = ["INFO  [server]     Listening", "WARN  [server]     Careful"];
        assert_eq!(
            untimed(&dir.path().join("logs/d2r-save-manager.log")),
            expected
        );
        assert_eq!(untimed(&console), expected);
    }

    #[test]
    fn without_a_data_folder_the_events_are_written_to_the_console_only() {
        let dir = TempDir::new().expect("temporary folder");
        let (console, writer) = console(dir.path());
        let (logs, _) = dispatch(None, writer, clock(0), None);
        tracing::dispatcher::with_default(&logs, || tracing::error!("Invalid value"));
        drop(logs);

        assert_eq!(untimed(&console), ["ERROR [server]     Invalid value"]);
        assert!(!dir.path().join("logs").exists());
    }

    #[test]
    fn a_log_file_that_cannot_be_opened_is_reported_on_the_console() {
        let dir = TempDir::new().expect("temporary folder");
        let folder = dir.path().join("logs");
        fs::write(&folder, "a file").unwrap();
        let (console, writer) = console(dir.path());
        let (logs, _) = dispatch(log_file(dir.path()), writer, clock(0), None);
        tracing::dispatcher::with_default(&logs, || tracing::info!("Listening"));
        drop(logs);

        let lines = untimed(&console);
        assert_eq!(lines.len(), 2, "{lines:?}");
        let refusal = format!(
            "WARN  [server]     Cannot write the logs to {}: ",
            folder.display()
        );
        assert!(lines[0].starts_with(&refusal), "{lines:?}");
        assert_eq!(lines[1], "INFO  [server]     Listening");
    }

    #[test]
    fn the_log_file_rolls_beyond_its_size_and_keeps_the_rolled_files_asked() {
        let dir = TempDir::new().expect("temporary folder");
        let (_, writer) = console(dir.path());
        let file = LogFile {
            data_dir: dir.path(),
            max_bytes: 60,
            kept: 1,
        };
        let (logs, _) = dispatch(Some(file), writer, clock(0), None);
        tracing::dispatcher::with_default(&logs, || {
            tracing::info!("First");
            tracing::info!("Second");
            tracing::info!("Third");
        });
        drop(logs);

        let logs = dir.path().join("logs");
        assert_eq!(
            untimed(&logs.join("d2r-save-manager.1.log")),
            ["INFO  [server]     Second"]
        );
        assert_eq!(
            untimed(&logs.join("d2r-save-manager.log")),
            ["INFO  [server]     Third"]
        );
        assert!(!logs.join("d2r-save-manager.2.log").exists());
    }

    #[test]
    fn the_lines_are_timed_in_local_time_with_milliseconds_and_without_the_offset() {
        for (offset, time) in [
            (3600, "2026-12-09 22:01:35.823 INFO "),
            (0, "2026-12-09 21:01:35.823 INFO "),
            (-9000, "2026-12-09 18:31:35.823 INFO "),
        ] {
            let dir = TempDir::new().expect("temporary folder");
            let (console, writer) = console(dir.path());
            let (logs, _) = dispatch(None, writer, clock(offset), None);
            tracing::dispatcher::with_default(&logs, || tracing::info!("Listening"));
            drop(logs);

            let text = fs::read_to_string(&console).unwrap();
            assert!(text.starts_with(time), "{text}");
        }
    }

    #[test]
    fn the_message_starts_at_the_same_column_whatever_the_level_and_the_category() {
        let dir = TempDir::new().expect("temporary folder");
        let (console, writer) = console(dir.path());
        let (logs, _) = dispatch(None, writer, clock(0), None);
        tracing::dispatcher::with_default(&logs, || {
            tracing::info!(target: "d2r_app::scan::library", "Scan done");
            tracing::warn!(target: "d2r_app::favourites::favourites_service", "Kept");
            tracing::error!(target: "d2r_infra::git_process", "Failed");
        });
        drop(logs);

        assert_eq!(
            untimed(&console),
            [
                "INFO  [scan]       Scan done",
                "WARN  [favourites] Kept",
                "ERROR [git]        Failed",
            ]
        );
    }

    #[test]
    fn each_further_line_of_a_message_is_indented_by_four_spaces() {
        let dir = TempDir::new().expect("temporary folder");
        let (console, writer) = console(dir.path());
        let (logs, _) = dispatch(None, writer, clock(0), None);
        tracing::dispatcher::with_default(&logs, || {
            tracing::warn!(
                target: "d2r_infra::git_process",
                "git push failed (128):\nfatal: unable to access\r\nCould not resolve host"
            );
        });
        drop(logs);

        let text = fs::read_to_string(&console).unwrap();
        assert_eq!(
            &text[TIME..],
            "WARN  [git]        git push failed (128):\n    fatal: unable to access\n    Could \
             not resolve host\n"
        );
    }

    #[test]
    fn the_level_of_the_logs_changes_at_once_with_its_switch() {
        let dir = TempDir::new().expect("temporary folder");
        let (console, writer) = console(dir.path());
        let (logs, switch) = dispatch(None, writer, clock(0), None);
        tracing::dispatcher::with_default(&logs, || {
            for (level, line) in [
                (LogLevel::Debug, "Debug"),
                (LogLevel::Info, "Info"),
                (LogLevel::Warn, "Warn"),
                (LogLevel::Error, "Error"),
            ] {
                switch.set(level);
                tracing::debug!("{line}: debug");
                tracing::info!("{line}: info");
                tracing::warn!("{line}: warn");
                tracing::error!("{line}: error");
            }
        });
        drop(logs);

        assert_eq!(
            untimed(&console),
            [
                "DEBUG [server]     Debug: debug",
                "INFO  [server]     Debug: info",
                "WARN  [server]     Debug: warn",
                "ERROR [server]     Debug: error",
                "INFO  [server]     Info: info",
                "WARN  [server]     Info: warn",
                "ERROR [server]     Info: error",
                "WARN  [server]     Warn: warn",
                "ERROR [server]     Warn: error",
                "ERROR [server]     Error: error",
            ]
        );
    }

    #[test]
    fn the_folder_of_the_user_is_masked_in_the_file_and_on_the_console_whatever_its_case() {
        let dir = TempDir::new().expect("temporary folder");
        let (console, writer) = console(dir.path());
        let profile = Some(r"C:\Users\Élodie");
        let (logs, _) = dispatch(log_file(dir.path()), writer, clock(0), profile);
        tracing::dispatcher::with_default(&logs, || {
            tracing::info!(r"Saves folder: c:\users\éLODIE\Saved Games");
        });
        drop(logs);

        let expected = [r"INFO  [server]     Saves folder: %USERPROFILE%\Saved Games"];
        assert_eq!(
            untimed(&dir.path().join("logs/d2r-save-manager.log")),
            expected
        );
        assert_eq!(untimed(&console), expected);
    }

    #[test]
    fn without_a_folder_of_the_user_nothing_is_masked() {
        for profile in [None, Some("")] {
            let dir = TempDir::new().expect("temporary folder");
            let (console, writer) = console(dir.path());
            let (logs, _) = dispatch(None, writer, clock(0), profile);
            tracing::dispatcher::with_default(&logs, || {
                tracing::info!(r"Saves folder: C:\Users\Me");
            });
            drop(logs);

            assert_eq!(
                untimed(&console),
                [r"INFO  [server]     Saves folder: C:\Users\Me"],
                "{profile:?}"
            );
        }
    }

    #[test]
    fn every_occurrence_of_the_folder_of_the_user_is_masked() {
        let profile = r"C:\Users\Me";
        assert_eq!(
            masked(r"Copy of C:\USERS\me\a to c:\users\ME\b", profile),
            r"Copy of %USERPROFILE%\a to %USERPROFILE%\b"
        );
        assert_eq!(masked(r"C:\Users\M", profile), r"C:\Users\M");
        // one after the other, or overlapping: from the left, each character masked once
        assert_eq!(masked("/a/a", "/a"), "%USERPROFILE%%USERPROFILE%");
        assert_eq!(masked("a.a.a", "a.a"), "%USERPROFILE%.a");
        assert_eq!(masked("", profile), "");
        // the case of a letter beyond ASCII, a character of several bytes before it
        assert_eq!(
            masked(r"é C:\USERS\ÉLODIE.", r"C:\Users\élodie"),
            "é %USERPROFILE%."
        );
    }

    #[test]
    fn the_folder_of_the_user_is_masked_only_where_a_path_name_ends() {
        let profile = r"C:\Users\Me";
        for (line, expected) in [
            (r"C:\Users\Me\Saved", r"%USERPROFILE%\Saved"),
            ("C:\\Users\\Me/Saved", "%USERPROFILE%/Saved"),
            (r"C:\Users\Me", "%USERPROFILE%"),
            ("C:\\Users\\Me\n", "%USERPROFILE%\n"),
            ("C:\\Users\\Me\r\n", "%USERPROFILE%\r\n"),
            (r"C:\Users\Me is", "%USERPROFILE% is"),
            (r#""C:\Users\Me""#, r#""%USERPROFILE%""#),
            (r"'C:\Users\Me'", "'%USERPROFILE%'"),
            (
                r"(C:\Users\Me), C:\Users\Me; C:\Users\Me: C:\Users\Me.",
                "(%USERPROFILE%), %USERPROFILE%; %USERPROFILE%: %USERPROFILE%.",
            ),
            (r"C:\Users\Me2\Saved", r"C:\Users\Me2\Saved"),
            (r"C:\Users\Meg", r"C:\Users\Meg"),
            (r"C:\Users\Meé", r"C:\Users\Meé"),
            (r"C:\Users\Me_old", r"C:\Users\Me_old"),
            (r"C:\Users\Me-old", r"C:\Users\Me-old"),
            (
                r"C:\Users\Me2 C:\Users\Me\a",
                r"C:\Users\Me2 %USERPROFILE%\a",
            ),
        ] {
            assert_eq!(masked(line, profile), expected, "{line}");
        }
    }

    #[test]
    fn the_category_is_the_part_of_the_application_that_logs() {
        for (target, expected) in [
            ("d2r_app::scan", "scan"),
            ("d2r_app::scan::library", "scan"),
            ("d2r_app::backup::git_sync", "git"),
            ("d2r_infra::git_process", "git"),
            ("d2r_app::backup", "backup"),
            ("d2r_app::backup::copies", "backup"),
            ("d2r_app::item_move::buffer", "move"),
            ("d2r_app::settings", "settings"),
            ("d2r_app::archive", "archive"),
            ("d2r_app::favourites::favourites_service", "favourites"),
            ("d2r_app::history::guarded", "history"),
            ("d2r_http::api_error", "http"),
            ("d2r_http", "http"),
            ("d2r_server::startup", "server"),
            ("d2r_infra::json_favourites_store", "favourites"),
            ("d2r_infra::json_settings_store", "settings"),
            ("d2r_infra::json_history_store", "history"),
            ("d2r_infra::json_move_buffer_store", "move"),
            ("d2r_infra::fs_backup_target", "backup"),
            ("d2r_infra::game_probe", "backup"),
            ("d2r_infra::fs_save_store", "app"),
            ("d2r_infra::versioned_json", "app"),
            ("d2r_infra::csv_zip_writer", "app"),
            ("d2r_app::scanner", "app"),
            ("d2r_app::backup_more", "app"),
            ("tower_http::trace", "app"),
        ] {
            assert_eq!(category(target), expected, "{target}");
        }
    }
}
