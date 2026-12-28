//! Start of the overlay: its configuration, read like that of the backend, its logs, the lock of
//! its data folder, the search for WebView2, then its windows until they stop.

use std::ffi::OsString;
use std::io;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use d2r_infra::json_settings_store::JsonSettingsStore;
use d2r_infra::system_clock::SystemClock;
use d2r_server::config::Config;
use d2r_server::logging::{self, LogFile};
use d2r_server::overlay_link;
use d2r_server::single_instance::interface_url;
use tracing::Dispatch;
use tracing_subscriber::fmt::writer::BoxMakeWriter;

use crate::shell::Failure;

/// Name of the log file of the overlay, `d2r-overlay.log` (then `.1.log`… once rolled), beside
/// that of the backend: the two would rename a shared file under each other. A second overlay
/// still writes its few lines in this file, as it opens its logs before it finds the lock taken.
const LOG_NAME: &str = "d2r-overlay";

/// Folder of the data folder where WebView2 keeps its files (its cache, the local storage of the
/// pages). By default it would write beside the executable.
const WEBVIEW_DIR: &str = "webview2";

/// What the windows need to know.
#[derive(Debug, PartialEq)]
pub struct Launch {
    /// The address of the interface of the backend, `http://127.0.0.1:8080/`.
    pub interface_url: String,
    /// The folder where WebView2 keeps its files, in the data folder.
    pub webview_dir: PathBuf,
    /// The data folder, whose pipe carries the orders of the notification-area icon.
    pub data_dir: PathBuf,
}

/// The arguments of the program among those the system gives, whose first one is its name.
pub(crate) fn arguments(given: impl Iterator<Item = OsString>) -> Vec<String> {
    given
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect()
}

/// The environment variable `name`, none if it is missing or is not a text.
pub(crate) fn variable(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

/// Runs the overlay configured by the arguments `args` (without the name of the program) and
/// the environment variables read by `env`: the properties of the backend, so that both find the
/// same address and the same data folder. Its logs are given to `install_logs`, `engine` answers
/// the version of WebView2, and `show` runs the windows until they stop, then gives the code to end
/// with. Failure if the
/// configuration is invalid, if WebView2 is missing or if the windows cannot be created. A second
/// overlay on the same data folder ends at once, with success and without any window.
pub(crate) fn run(
    args: &[String],
    env: &dyn Fn(&str) -> Option<String>,
    install_logs: fn(Dispatch),
    engine: fn() -> wry::Result<String>,
    show: impl FnOnce(&Launch) -> Result<i32, Failure>,
) -> ExitCode {
    let home = std::env::home_dir().unwrap_or_default();
    // masked in the logs
    let user_profile = env("USERPROFILE");
    let install = |file: Option<LogFile<'_>>| {
        let console = BoxMakeWriter::new(io::stdout);
        let clock = Arc::new(SystemClock::local());
        install_logs(logging::dispatch(file, console, clock, user_profile.as_deref()).0);
    };
    let config = match Config::read(args, env, home) {
        Ok(config) => config,
        Err(error) => {
            // no data folder yet: the console alone
            install(None);
            tracing::error!("{error}");
            return ExitCode::FAILURE;
        }
    };
    let data_dir = JsonSettingsStore::new(config.settings_file).data_dir();
    install(Some(LogFile {
        name: LOG_NAME,
        data_dir: &data_dir,
        max_bytes: u64::from(config.log_max_size_mb) << 20,
        kept: config.log_max_files as usize,
    }));
    // held until the windows stop
    let _instance = match overlay_link::lock(&data_dir) {
        Ok(Some(instance)) => instance,
        Ok(None) => {
            tracing::info!("The overlay already runs on this data folder");
            return ExitCode::SUCCESS;
        }
        Err(error) => {
            tracing::error!("Cannot lock the data folder of the overlay: {error}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(error) = engine() {
        tracing::error!("WebView2 is missing, the overlay cannot start: {error}");
        return ExitCode::FAILURE;
    }
    let launch = Launch {
        interface_url: interface_url(&config.address, config.port),
        webview_dir: data_dir.join(WEBVIEW_DIR),
        data_dir,
    };
    match show(&launch) {
        Ok(code) => {
            tracing::info!("Overlay stopped");
            u8::try_from(code).map_or(ExitCode::FAILURE, ExitCode::from)
        }
        Err(error) => {
            tracing::error!("Cannot create the windows of the overlay: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::ffi::OsString;
    use std::fs;
    use std::path::Path;
    use std::process::ExitCode;

    use d2r_app::testing::log_capture::{Logged, captured};
    use d2r_server::overlay_link;
    use d2r_test_tag::tag;
    use tempfile::TempDir;
    use tracing::{Dispatch, Level};

    use super::{Launch, arguments, run, variable};
    use crate::shell::Failure;

    /// Logs a probe line through the logs given by the overlay (the subscriber of a test is not
    /// installed for the whole process).
    fn log_probe(logs: Dispatch) {
        tracing::dispatcher::with_default(&logs, || tracing::info!("Probe"));
    }

    fn installed() -> wry::Result<String> {
        Ok("159.0".to_owned())
    }

    fn missing() -> wry::Result<String> {
        Err(wry::Error::MessageSender)
    }

    /// The end of an overlay whose settings are in `data`, whose windows end with `shown`, with
    /// what they were given and what is logged.
    fn ended(
        data: &Path,
        args: &[&str],
        engine: fn() -> wry::Result<String>,
        shown: Result<i32, Failure>,
    ) -> (ExitCode, Option<Launch>, Vec<Logged>) {
        let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
        let settings = data.join("settings.json").to_string_lossy().into_owned();
        let env = |name: &str| (name == "D2R_SETTINGS_FILE").then(|| settings.clone());
        let given = Cell::new(None);
        let (code, logs) = captured(|| {
            run(&args, &env, log_probe, engine, |launch| {
                given.set(Some(Launch {
                    interface_url: launch.interface_url.clone(),
                    webview_dir: launch.webview_dir.clone(),
                    data_dir: launch.data_dir.clone(),
                }));
                shown
            })
        });
        (code, given.into_inner(), logs)
    }

    #[tag(unit)]
    #[test]
    fn the_arguments_are_those_after_the_name_of_the_program() {
        let given = ["d2r-overlay.exe", "--d2r.port=18192", "--d2r.address=::1"];
        assert_eq!(
            arguments(given.map(OsString::from).into_iter()),
            ["--d2r.port=18192", "--d2r.address=::1"]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_variable_is_read_in_the_environment_of_the_process() {
        // set by Cargo for its tests
        let folder = env!("CARGO_MANIFEST_DIR");
        assert_eq!(variable("CARGO_MANIFEST_DIR").as_deref(), Some(folder));
        assert_eq!(variable("D2R_OVERLAY_NO_SUCH_VARIABLE"), None);
    }

    #[tag(unit)]
    #[test]
    fn the_windows_get_the_address_of_the_backend_and_a_folder_of_the_data_folder() {
        let dir = TempDir::new().expect("temporary folder");
        for (args, interface_url) in [
            (&[][..], "http://127.0.0.1:8080/"),
            (
                &["--d2r.address=0.0.0.0", "--d2r.port=18192"],
                "http://127.0.0.1:18192/",
            ),
        ] {
            let (code, launch, logs) = ended(dir.path(), args, installed, Ok(0));
            assert_eq!(code, ExitCode::SUCCESS);
            assert_eq!(
                launch,
                Some(Launch {
                    interface_url: interface_url.to_owned(),
                    webview_dir: dir.path().join("webview2"),
                    data_dir: dir.path().to_path_buf(),
                })
            );
            assert_eq!(logs, [(Level::INFO, "Overlay stopped".to_owned())]);
        }
    }

    #[tag(unit)]
    #[test]
    fn the_overlay_writes_its_own_log_file_in_the_folder_of_the_logs() {
        let dir = TempDir::new().expect("temporary folder");
        let _ = ended(dir.path(), &[], installed, Ok(0));
        let logs = fs::read_to_string(dir.path().join("logs/d2r-overlay.log")).unwrap();
        assert!(logs.ends_with("INFO  [overlay]    Probe\n"), "{logs}");
        assert!(!dir.path().join("logs/d2r-save-manager.log").exists());
    }

    #[tag(unit)]
    #[test]
    fn the_log_file_is_rolled_at_the_size_of_the_property_in_megabytes() {
        for (size, rolled) in [(1 << 19, false), (1 << 20, true)] {
            let dir = TempDir::new().expect("temporary folder");
            let logs = dir.path().join("logs");
            fs::create_dir(&logs).unwrap();
            fs::write(logs.join("d2r-overlay.log"), "x".repeat(size)).unwrap();
            let _ = ended(dir.path(), &["--d2r.log.max-size-mb=1"], installed, Ok(0));
            assert_eq!(logs.join("d2r-overlay.1.log").exists(), rolled, "{size}");
        }
    }

    #[tag(unit)]
    #[test]
    fn without_webview2_the_overlay_stops_before_its_windows() {
        let dir = TempDir::new().expect("temporary folder");
        let (code, launch, logs) = ended(dir.path(), &[], missing, Ok(0));
        assert_eq!(code, ExitCode::FAILURE);
        assert_eq!(launch, None);
        assert_eq!(
            logs,
            [(
                Level::ERROR,
                "WebView2 is missing, the overlay cannot start: Failed to send the message"
                    .to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_overlay_ends_with_the_code_of_the_end_of_its_windows() {
        let dir = TempDir::new().expect("temporary folder");
        for (code, expected) in [
            (0, ExitCode::SUCCESS),
            (10, ExitCode::from(10)),
            // outside the codes that a program can give
            (256, ExitCode::FAILURE),
        ] {
            let (ended, _, logs) = ended(dir.path(), &[], installed, Ok(code));
            assert_eq!(ended, expected);
            assert_eq!(logs, [(Level::INFO, "Overlay stopped".to_owned())]);
        }
    }

    #[tag(unit)]
    #[test]
    fn windows_that_cannot_be_created_are_a_failure() {
        let dir = TempDir::new().expect("temporary folder");
        let (code, _, logs) = ended(dir.path(), &[], installed, Err("no window".into()));
        assert_eq!(code, ExitCode::FAILURE);
        assert_eq!(
            logs,
            [(
                Level::ERROR,
                "Cannot create the windows of the overlay: no window".to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_invalid_configuration_stops_the_overlay_without_a_log_file() {
        let dir = TempDir::new().expect("temporary folder");
        let (code, launch, logs) = ended(dir.path(), &["--d2r.port=no"], installed, Ok(0));
        assert_eq!(code, ExitCode::FAILURE);
        assert_eq!(launch, None);
        assert_eq!(
            logs,
            [(Level::ERROR, "Invalid value of d2r.port: 'no'".to_owned())]
        );
        assert!(!dir.path().join("logs").exists());
    }

    #[tag(unit)]
    #[test]
    fn a_second_overlay_on_the_same_data_folder_stops_without_any_window() {
        let dir = TempDir::new().expect("temporary folder");
        let first = overlay_link::lock(dir.path()).unwrap().unwrap();
        let (code, launch, logs) = ended(dir.path(), &[], installed, Ok(0));
        assert_eq!(code, ExitCode::SUCCESS);
        assert_eq!(launch, None);
        assert_eq!(
            logs,
            [(
                Level::INFO,
                "The overlay already runs on this data folder".to_owned()
            )]
        );

        drop(first);
        let (_, launch, _) = ended(dir.path(), &[], installed, Ok(0));
        assert!(launch.is_some());
    }

    #[tag(unit)]
    #[test]
    fn a_data_folder_that_cannot_be_locked_stops_the_overlay_before_its_windows() {
        let dir = TempDir::new().expect("temporary folder");
        // a folder where the lock file would be
        fs::create_dir(dir.path().join("d2r-overlay.lock")).unwrap();
        let (code, launch, logs) = ended(dir.path(), &[], installed, Ok(0));
        assert_eq!(code, ExitCode::FAILURE);
        assert_eq!(launch, None);
        assert_eq!(logs.len(), 1, "{logs:?}");
        assert_eq!(logs[0].0, Level::ERROR);
        let start = "Cannot lock the data folder of the overlay: ";
        assert!(logs[0].1.starts_with(start), "{logs:?}");
    }

    #[tag(unit)]
    #[test]
    fn the_overlay_is_seen_running_as_long_as_its_windows() {
        let dir = TempDir::new().expect("temporary folder");
        let settings = dir.path().join("settings.json");
        let args = [format!("--d2r.settings-file={}", settings.display())];
        let running = || overlay_link::running(dir.path()).unwrap();
        let seen = Cell::new(false);
        let _ = captured(|| {
            run(&args, &|_| None, log_probe, installed, |_| {
                seen.set(running());
                Ok(0)
            })
        });
        assert!(seen.get());
        assert!(!running());
    }
}
