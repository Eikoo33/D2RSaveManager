//! Logs of the backend: the events from `INFO` up, timed in local time, written to the console and to a
//! file rolled by size in the `logs` folder of the data folder.

use std::fmt;
use std::path::Path;
use std::sync::{Arc, Mutex};

use d2r_app::time::clock::Clock;
use d2r_infra::rolling_file::RollingFile;
use tracing::Dispatch;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::fmt::format::Writer;
use tracing_subscriber::fmt::time::FormatTime;
use tracing_subscriber::fmt::writer::BoxMakeWriter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::{Registry, fmt as format};

/// Name of the log file, `d2r-save-manager.log` (then `.1.log`… once rolled).
const NAME: &str = "d2r-save-manager";
/// Rolled log files kept, like the 5 of the Windows service.
const KEPT: usize = 5;

/// The clock that times the logs, in the local time zone.
pub type LogClock = Arc<dyn Clock + Send + Sync>;

/// The log file: in the `logs` folder of `data_dir`, rolled beyond `max_bytes`.
#[derive(Clone, Copy, Debug)]
pub struct LogFile<'a> {
    /// The data folder.
    pub data_dir: &'a Path,
    /// Size beyond which the file rolls.
    pub max_bytes: u64,
}

/// The subscriber of the logs, timed by `clock`, writing to `console` and, given a log file,
/// to it (if it cannot be opened, the logs go to the console alone, which says so).
pub fn dispatch(file: Option<LogFile<'_>>, console: BoxMakeWriter, clock: LogClock) -> Dispatch {
    let mut refused = None;
    let file = file.and_then(
        |LogFile {
             data_dir,
             max_bytes,
         }| {
            let folder = data_dir.join("logs");
            RollingFile::open(&folder, NAME, max_bytes, KEPT)
                .map_err(|error| refused = Some((folder, error)))
                .ok()
        },
    );
    let timer = LocalTimer(clock);
    // the file first: a line read on the console is already in the file
    let subscriber = Registry::default()
        .with(LevelFilter::INFO)
        .with(file.map(|file| {
            format::layer()
                .with_timer(timer.clone())
                .with_writer(Mutex::new(file))
        }))
        .with(format::layer().with_timer(timer).with_writer(console));
    let logs = Dispatch::new(subscriber);
    // reported on the console alone, the logs going on there
    if let Some((folder, error)) = refused {
        tracing::dispatcher::with_default(&logs, || {
            tracing::warn!("Cannot write the logs to {}: {error}", folder.display());
        });
    }
    logs
}

/// Times a line of the logs in local time, with its offset: `2026-12-09T22:01:35.823+01:00`.
#[derive(Clone)]
struct LocalTimer(LogClock);

impl FormatTime for LocalTimer {
    fn format_time(&self, w: &mut Writer<'_>) -> fmt::Result {
        let now = self.0.now();
        let offset = self.0.utc_offset_seconds(now);
        let local = self.0.local_date_time(now);
        let sign = if offset < 0 { '-' } else { '+' };
        let offset_minutes = offset.unsigned_abs() / 60;
        write!(
            w,
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}{sign}{:02}:{:02}",
            local.year,
            local.month,
            local.day,
            local.hour,
            local.minute,
            local.second,
            now.as_millis().rem_euclid(1000),
            offset_minutes / 60,
            offset_minutes % 60
        )
    }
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

    use super::{LogClock, LogFile, dispatch};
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
        })
    }

    /// The console of a test: a file of its folder `dir`, and the writer to it.
    fn console(dir: &Path) -> (PathBuf, BoxMakeWriter) {
        let path = dir.join("console.txt");
        let file = File::create(&path).unwrap();
        (path, BoxMakeWriter::new(Mutex::new(file)))
    }

    /// The lines of the file `path` without the time that starts them.
    fn untimed(path: &Path) -> Vec<String> {
        fs::read_to_string(path)
            .unwrap()
            .lines()
            .map(|line| line.split_once(' ').unwrap().1.trim_start().to_owned())
            .collect()
    }

    #[test]
    fn the_events_from_info_up_are_written_to_the_console_and_the_log_file_of_the_data_folder() {
        let dir = TempDir::new().expect("temporary folder");
        let (console, writer) = console(dir.path());
        let logs = dispatch(log_file(dir.path()), writer, clock(0));
        tracing::dispatcher::with_default(&logs, || {
            tracing::debug!("not kept");
            tracing::info!("Listening");
            tracing::warn!("Careful");
        });
        drop(logs);

        let expected = [
            "INFO d2r_server::logging::tests: Listening",
            "WARN d2r_server::logging::tests: Careful",
        ];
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
        let logs = dispatch(None, writer, clock(0));
        tracing::dispatcher::with_default(&logs, || tracing::error!("Invalid value"));
        drop(logs);

        assert_eq!(
            untimed(&console),
            ["ERROR d2r_server::logging::tests: Invalid value"]
        );
        assert!(!dir.path().join("logs").exists());
    }

    #[test]
    fn a_log_file_that_cannot_be_opened_is_reported_on_the_console() {
        let dir = TempDir::new().expect("temporary folder");
        let folder = dir.path().join("logs");
        fs::write(&folder, "a file").unwrap();
        let (console, writer) = console(dir.path());
        let logs = dispatch(log_file(dir.path()), writer, clock(0));
        tracing::dispatcher::with_default(&logs, || tracing::info!("Listening"));
        drop(logs);

        let lines = untimed(&console);
        assert_eq!(lines.len(), 2, "{lines:?}");
        let refusal = format!(
            "WARN d2r_server::logging: Cannot write the logs to {}: ",
            folder.display()
        );
        assert!(lines[0].starts_with(&refusal), "{lines:?}");
        assert_eq!(lines[1], "INFO d2r_server::logging::tests: Listening");
    }

    #[test]
    fn the_log_file_rolls_beyond_its_size() {
        let dir = TempDir::new().expect("temporary folder");
        let (_, writer) = console(dir.path());
        let file = LogFile {
            data_dir: dir.path(),
            max_bytes: 60,
        };
        let logs = dispatch(Some(file), writer, clock(0));
        tracing::dispatcher::with_default(&logs, || {
            tracing::info!("First");
            tracing::info!("Second");
        });
        drop(logs);

        let logs = dir.path().join("logs");
        assert_eq!(
            untimed(&logs.join("d2r-save-manager.1.log")),
            ["INFO d2r_server::logging::tests: First"]
        );
        assert_eq!(
            untimed(&logs.join("d2r-save-manager.log")),
            ["INFO d2r_server::logging::tests: Second"]
        );
    }

    #[test]
    fn the_lines_are_timed_in_local_time_with_the_offset_of_the_zone() {
        for (offset, time) in [
            (3600, "2026-12-09T22:01:35.823+01:00"),
            (0, "2026-12-09T21:01:35.823+00:00"),
            (-9000, "2026-12-09T18:31:35.823-02:30"),
        ] {
            let dir = TempDir::new().expect("temporary folder");
            let (console, writer) = console(dir.path());
            let logs = dispatch(None, writer, clock(offset));
            tracing::dispatcher::with_default(&logs, || tracing::info!("Listening"));
            drop(logs);

            let text = fs::read_to_string(&console).unwrap();
            assert!(text.starts_with(&format!("{time}  INFO ")), "{text}");
        }
    }
}
