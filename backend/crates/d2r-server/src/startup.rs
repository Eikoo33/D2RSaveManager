//! Life cycle of the backend: configuration, services, listening, start of the schedulers and of
//! their timers, serving until the shutdown, end of the work in progress.

use std::future::{Future, poll_fn};
use std::io;
use std::net::SocketAddr;
use std::path::Path;
use std::pin::{Pin, pin};
use std::process::ExitCode;
use std::sync::Arc;
use std::task::Poll;
use std::time::Duration;

use d2r_app::inbound::Job;
use d2r_http::ports::ApiState;
use d2r_http::router::router;
use d2r_infra::game_probe::ProcessProbe;
use d2r_infra::json_settings_store::JsonSettingsStore;
use d2r_infra::recycle_bin::RecycleBin;
use d2r_infra::system_clock::SystemClock;
use tokio::sync::Notify;
use tokio::task::JoinSet;
use tracing::Dispatch;
use tracing_subscriber::fmt::writer::BoxMakeWriter;

use crate::browser::{self, Browser, InExplorer};
use crate::config::Config;
use crate::game_follower::{GameFollower, follow};
use crate::logging::{self, LogClock, LogFile, install_globally};
use crate::notification_area;
use crate::overlay_control::{Executable, OverlayControl, OverlayProgram};
use crate::quit::{self, LockedFolder, until_asked};
use crate::server::{Server, app};
use crate::services::{Probe, Services, services};
use crate::single_instance::{self, interface_url};
use crate::stop_signal::until_console_stops;
use crate::timer::{repeat, run_start, startup_backup_failed, startup_scan_failed};
use crate::tray::{ShowTray, Tray};

/// Longest sleep of the timers of the schedulers: how late a new interval is seen at most. It is
/// also the pause between two looks at the game for the overlay.
const LONGEST_SLEEP: Duration = Duration::from_secs(1);

/// Longest wait of `--quit` for the backend to stop: the time the installer gives it before
/// killing it, enough to end a scan or a copy of the saves in progress.
const QUIT_LIMIT: Duration = Duration::from_secs(10);

/// Pause of `--quit` between two looks at the lock of the backend.
const QUIT_PAUSE: Duration = Duration::from_millis(100);

/// Runs the backend of an executable: configured by its arguments and its environment, the
/// real game, logs, browser, notification area and console, until it stops.
pub fn launch() -> ExitCode {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let application = std::env::current_exe().unwrap_or_default();
    run(
        &args,
        &|name| std::env::var(name).ok(),
        Arc::new(ProcessProbe::d2r()),
        install_globally,
        Session {
            browser: Arc::new(browser::DEFAULT),
            tray: Box::new(notification_area::show),
            overlay: Arc::new(Executable::beside(&application)),
        },
        until_console_stops,
    )
}

/// What the backend opens in the session of the user.
pub struct Session {
    /// The browser of the user.
    pub browser: Arc<dyn Browser + Send + Sync>,
    /// Shows the notification-area icon.
    pub tray: ShowTray,
    /// The program of the overlay above the game.
    pub overlay: Arc<dyn OverlayProgram>,
}

/// Runs the backend configured by the arguments `args` (without the name of the program) and
/// the environment variables read by `env`, the game looked for by `probe`, its logs given to
/// `install_logs` (to the console, and to the log file of the data folder once the
/// configuration is read), until the future
/// given by `shutdown` for the address listened on completes. Failure if the configuration
/// is invalid or if the address cannot be listened on.
/// A backend already running on the same data folder is not started again: its interface
/// is given to the browser of `session` instead. With `--open`, the interface of the backend
/// started is given to this browser once it listens.
pub fn run<F: Future + Send + 'static>(
    args: &[String],
    env: &dyn Fn(&str) -> Option<String>,
    probe: Probe,
    install_logs: fn(Dispatch),
    session: Session,
    shutdown: impl FnOnce(SocketAddr) -> F + Send + 'static,
) -> ExitCode {
    let shutdown: Shutdown = Box::new(move |listening| Box::pin(discard(shutdown(listening))));
    start(args, env, probe, install_logs, session, shutdown)
}

/// The shutdown of the server, given the address listened on.
type Shutdown = Box<dyn FnOnce(SocketAddr) -> Pin<Box<dyn Future<Output = ()> + Send>> + Send>;

/// [`run`], its shutdown boxed: what follows is not generic, so that its coverage is that of
/// a single function.
fn start(
    args: &[String],
    env: &dyn Fn(&str) -> Option<String>,
    probe: Probe,
    install_logs: fn(Dispatch),
    session: Session,
    shutdown: Shutdown,
) -> ExitCode {
    let home = std::env::home_dir().unwrap_or_default();
    // masked in the logs
    let user_profile = env("USERPROFILE");
    let user_profile = user_profile.as_deref();
    let config = match Config::read(args, env, home) {
        Ok(config) => config,
        Err(error) => {
            // no data folder yet: the console alone
            install_logs(logging::dispatch(None, console(), clock(), user_profile).0);
            tracing::error!("{error}");
            return ExitCode::FAILURE;
        }
    };
    let data_dir = JsonSettingsStore::new(config.settings_file.clone()).data_dir();
    if args.iter().any(|arg| arg == "--quit") {
        // the console alone: the log file belongs to the backend being stopped
        install_logs(logging::dispatch(None, console(), clock(), user_profile).0);
        return quit::quit(&LockedFolder(data_dir), QUIT_LIMIT, QUIT_PAUSE);
    }
    let file = LogFile {
        name: logging::NAME,
        data_dir: &data_dir,
        max_bytes: u64::from(config.log_max_size_mb) << 20,
        kept: config.log_max_files as usize,
    };
    let (logs, log_levels) = logging::dispatch(Some(file), console(), clock(), user_profile);
    install_logs(logs);
    // before the level of the settings applies: always written
    tracing::info!("Data folder: {}", data_dir.display());
    // held until the end, after the work in progress
    let _instance = match single_instance::lock(&data_dir) {
        Ok(Some(instance)) => instance,
        Ok(None) => {
            let url = interface_url(&config.address, config.port);
            tracing::info!("Already running on this data folder: opening {url}");
            session.browser.open(&url);
            return ExitCode::SUCCESS;
        }
        Err(error) => {
            let folder = data_dir.display();
            tracing::error!("Cannot lock the data folder {folder}: {error}");
            return ExitCode::FAILURE;
        }
    };
    let folders = Arc::new(InExplorer(session.browser.clone()));
    let trash = Arc::new(RecycleBin);
    let services = Arc::new(services(&config, probe, log_levels, folders, trash));
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("the runtime of the server");
    // dropping the runtime waits for the scan or the copy in progress
    let open = args.iter().any(|arg| arg == "--open");
    runtime.block_on(serve(&config, &data_dir, open, services, session, shutdown))
}

/// The console of the logs: the standard output.
fn console() -> BoxMakeWriter {
    BoxMakeWriter::new(io::stdout)
}

/// The clock of the logs: the system's, in the time zone of the machine.
fn clock() -> LogClock {
    Arc::new(SystemClock::local())
}

/// Listens following `config`, opens the interface in the browser of `session` if `open`, starts the
/// schedulers of `services` and their timers, shows the icon of `session` if the configuration
/// asks for it, then serves until the future given by `shutdown` completes, the icon asks to
/// quit or `--quit` connects to the pipe of `data_dir`.
async fn serve(
    config: &Config,
    data_dir: &Path,
    open: bool,
    services: Arc<Services>,
    session: Session,
    shutdown: Shutdown,
) -> ExitCode {
    let server = match Server::bind(&config.address, config.port).await {
        Ok(server) => server,
        Err(error) => {
            let (address, port) = (&config.address, config.port);
            tracing::error!("Cannot listen on {address}:{port}: {error}");
            return ExitCode::FAILURE;
        }
    };
    let listening = server.local_addr();
    tracing::info!("Listening on http://{listening}");
    if open {
        session.browser.open(&interface_url(
            &listening.ip().to_string(),
            listening.port(),
        ));
    }
    // the first scan and copy run once the server listens
    let mut tasks = JoinSet::new();
    let starting = Arc::clone(&services);
    tasks.spawn(run_start(
        move || starting.start_scans(),
        startup_scan_failed,
    ));
    let starting = Arc::clone(&services);
    tasks.spawn(run_start(
        move || starting.start_backups(),
        startup_backup_failed,
    ));
    for job in Job::ALL {
        tasks.spawn(repeat(Arc::clone(&services), job, LONGEST_SLEEP));
    }
    let quit = Arc::new(Notify::new());
    let icon = config.tray.then(|| {
        let asked = Arc::clone(&quit);
        // looked at once: a program installed later is seen at the next start
        let overlay = session.overlay.installed().then(|| {
            Arc::new(OverlayControl::new(
                session.overlay,
                listening,
                &config.settings_file,
                data_dir,
            ))
        });
        // with `d2r.tray` off nothing starts the overlay: not even a test while the user plays
        if let Some(overlay) = &overlay {
            let follower = GameFollower::new(services.clone(), Arc::clone(overlay));
            tasks.spawn(follow(Arc::new(follower), LONGEST_SLEEP));
        } else {
            tracing::info!("The overlay is not installed: the application runs without it");
        }
        (session.tray)(Tray::new(
            services.clone(),
            session.browser,
            overlay,
            listening,
            Box::new(move || asked.notify_one()),
        ))
    });
    let api = router(ApiState { app: services });
    let asked = first(quit.notified_owned(), until_asked(data_dir));
    let stop = first(shutdown(listening), asked);
    let served = server
        .serve(app(api, config.web_dir.as_deref()), stop)
        .await;
    drop(icon);
    // the timers stop; a scan or a copy in progress ends with the runtime
    tasks.abort_all();
    tracing::info!("Server stopped ({served:?})");
    ExitCode::from(u8::from(served.is_err()))
}

/// Completes as soon as `one` or `other` does.
async fn first(one: impl Future<Output = ()>, other: impl Future<Output = ()>) {
    let (mut one, mut other) = (pin!(one), pin!(other));
    poll_fn(|context| {
        if one.as_mut().poll(context).is_ready() || other.as_mut().poll(context).is_ready() {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    })
    .await;
}

/// `future`, its output discarded.
async fn discard(future: impl Future) {
    future.await;
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::fs;
    use std::future::{self, Future};
    use std::net::SocketAddr;
    use std::path::PathBuf;
    use std::process::ExitCode;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::{self, RecvTimeoutError};
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::{Duration, Instant};

    use d2r_app::game_process::GameProbe;
    use d2r_test_tag::tag;
    use tracing::Dispatch;

    use super::{Session, run};
    use crate::browser::Browser;
    use crate::config::Config;
    use crate::http_client::{Response, request};
    use crate::overlay_control::fakes::FakeProgram;
    use crate::tray::{ShowTray, TrayAction};
    use tempfile::TempDir;

    /// The game, running or not.
    struct Game(bool);

    impl GameProbe for Game {
        fn is_running(&self) -> bool {
            self.0
        }
    }

    /// The variables of a backend on the saves and the data of `dir`, listening on `port`.
    fn variables(dir: &TempDir, port: &str) -> HashMap<String, String> {
        fs::create_dir_all(dir.path().join("saves")).unwrap();
        HashMap::from([
            (
                "D2R_SAVES_DIR".to_owned(),
                dir.path().join("saves").display().to_string(),
            ),
            (
                "D2R_SETTINGS_FILE".to_owned(),
                dir.path()
                    .join("data")
                    .join("settings.json")
                    .display()
                    .to_string(),
            ),
            ("D2R_PORT".to_owned(), port.to_owned()),
            ("D2R_TRAY".to_owned(), "false".to_owned()),
        ])
    }

    /// Sets its flag once dropped: the icon is gone.
    struct Icon(Arc<AtomicBool>);

    impl Drop for Icon {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }

    /// An icon whose menu runs `action` once shown, and sets `gone` once dropped (never set
    /// if it is not shown).
    fn icon(action: TrayAction, gone: &Arc<AtomicBool>) -> ShowTray {
        let gone = Arc::clone(gone);
        Box::new(move |tray| {
            tray.run(action);
            Box::new(Icon(gone))
        })
    }

    /// Stack of the main thread of a Windows program, the one that starts the executable.
    const MAIN_STACK: usize = 1 << 20;

    /// Longest run of a backend in a test.
    const LIMIT: Duration = Duration::from_secs(15);

    /// Logs a probe line through the logs given by the backend (the subscriber of a test is
    /// not installed for the whole process).
    fn log_probe(logs: Dispatch) {
        tracing::dispatcher::with_default(&logs, || tracing::info!("Probe"));
    }

    /// The addresses given to the browser.
    type Opened = Arc<Mutex<Vec<String>>>;

    /// A browser that only notes the addresses it is given.
    struct Recording(Opened);

    impl Browser for Recording {
        fn open(&self, url: &str) {
            self.0.lock().unwrap().push(url.to_owned());
        }
    }

    /// A session whose browser adds to `opened` the addresses it is given, whose icon is shown by
    /// `show` and which has no program of the overlay.
    fn session(opened: Opened, show: ShowTray) -> Session {
        Session {
            browser: Arc::new(Recording(opened)),
            tray: show,
            overlay: Arc::new(FakeProgram::default()),
        }
    }

    /// Runs the backend with `variables` until `shutdown` completes, on a thread with the
    /// stack of the main thread of Windows. The port they give must be `port` (none if they
    /// are invalid), checked before: a test never listens on a port it did not choose.
    /// The browser never opens: the addresses it is given are checked to be none.
    fn run_with<F: Future + Send + 'static>(
        variables: HashMap<String, String>,
        port: Option<u16>,
        shutdown: impl FnOnce(SocketAddr) -> F + Send + 'static,
    ) -> ExitCode {
        let opened = Opened::default();
        let code = run_opening(variables, port, Arc::clone(&opened), shutdown);
        assert_eq!(*opened.lock().unwrap(), Vec::<String>::new());
        code
    }

    /// [`run_with`], the addresses given to the browser added to `opened`.
    fn run_opening<F: Future + Send + 'static>(
        variables: HashMap<String, String>,
        port: Option<u16>,
        opened: Opened,
        shutdown: impl FnOnce(SocketAddr) -> F + Send + 'static,
    ) -> ExitCode {
        let show = icon(TrayAction::Quit, &Arc::default());
        run_showing(variables, port, opened, show, shutdown)
    }

    /// [`run_opening`], the icon (if the variables ask for one) shown by `show`.
    fn run_showing<F: Future + Send + 'static>(
        variables: HashMap<String, String>,
        port: Option<u16>,
        opened: Opened,
        show: ShowTray,
        shutdown: impl FnOnce(SocketAddr) -> F + Send + 'static,
    ) -> ExitCode {
        run_args(&[], variables, port, opened, show, shutdown)
    }

    /// [`run_showing`], with the arguments `args`.
    fn run_args<F: Future + Send + 'static>(
        args: &[&str],
        variables: HashMap<String, String>,
        port: Option<u16>,
        opened: Opened,
        show: ShowTray,
        shutdown: impl FnOnce(SocketAddr) -> F + Send + 'static,
    ) -> ExitCode {
        let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
        let read = Config::read(&args, &|name| variables.get(name).cloned(), PathBuf::new());
        assert_eq!(read.ok().map(|config| config.port), port);
        let (done, ended) = mpsc::channel();
        let backend = thread::Builder::new()
            .stack_size(MAIN_STACK)
            .spawn(move || {
                let code = run(
                    &args,
                    &|name| variables.get(name).cloned(),
                    Arc::new(Game(false)),
                    log_probe,
                    session(opened, show),
                    shutdown,
                );
                let _ = done.send(());
                code
            })
            .unwrap();
        // a backend that does not stop fails the test instead of holding it
        assert_ne!(
            ended.recv_timeout(LIMIT),
            Err(RecvTimeoutError::Timeout),
            "the backend still runs after {LIMIT:?}"
        );
        backend.join().unwrap()
    }

    #[tag(integration)]
    #[test]
    fn the_backend_serves_the_api_and_starts_the_scans_until_its_shutdown() {
        let dir = TempDir::new().expect("temporary folder");
        let answer = Arc::new(Mutex::new(None));
        let kept = Arc::clone(&answer);

        let code = run_with(variables(&dir, "0"), Some(0), move |addr| async move {
            assert!(addr.ip().is_loopback());
            *kept.lock().unwrap() = Some(request(addr, "GET", "/api/status").await);
        });

        assert_eq!(code, ExitCode::SUCCESS);
        let Response { status, body } = answer.lock().unwrap().take().unwrap();
        assert_eq!(status, 200);
        assert!(body.contains(r#""savesDirExists":true"#), "{body}");
        assert!(body.contains(r#""itemCount":0"#), "{body}");
        // the scan of the start ended before the backend did
        assert!(dir.path().join("data/history/scans.json").is_file());
        // the logs given went to the log file of the data folder
        let logs = fs::read_to_string(dir.path().join("data/logs/d2r-save-manager.log")).unwrap();
        assert!(logs.ends_with("Probe\n"), "{logs}");
    }

    #[tag(integration)]
    #[test]
    fn the_log_file_rolls_beyond_the_size_configured_and_keeps_the_rolled_files_configured() {
        let dir = TempDir::new().expect("temporary folder");
        let logs = dir.path().join("data/logs");
        fs::create_dir_all(&logs).unwrap();
        let full = "x".repeat(1 << 20);
        fs::write(logs.join("d2r-save-manager.log"), &full).unwrap();
        fs::write(logs.join("d2r-save-manager.1.log"), "older").unwrap();
        let mut variables = variables(&dir, "0");
        variables.insert("D2R_LOG_MAX_SIZE_MB".to_owned(), "1".to_owned());
        variables.insert("D2R_LOG_MAX_FILES".to_owned(), "1".to_owned());

        let code = run_with(variables, Some(0), future::ready);

        assert_eq!(code, ExitCode::SUCCESS);
        // the full file rolled at the first line, the older one replaced
        let rolled = fs::read_to_string(logs.join("d2r-save-manager.1.log")).unwrap();
        assert!(rolled == full, "{} bytes", rolled.len());
        assert!(!logs.join("d2r-save-manager.2.log").exists());
        let file = fs::read_to_string(logs.join("d2r-save-manager.log")).unwrap();
        assert!(file.ends_with("Probe\n"), "{file}");
    }

    #[tag(integration)]
    #[test]
    fn the_folder_of_the_user_is_masked_in_the_logs() {
        let dir = TempDir::new().expect("temporary folder");
        let mut variables = variables(&dir, "0");
        let profile = dir.path().display().to_string();
        variables.insert("USERPROFILE".to_owned(), profile.to_uppercase());
        let args: Vec<String> = Vec::new();
        let backend = thread::Builder::new()
            .stack_size(MAIN_STACK)
            .spawn(move || {
                run(
                    &args,
                    &|name| variables.get(name).cloned(),
                    Arc::new(Game(false)),
                    install_on_thread,
                    session(Opened::default(), icon(TrayAction::Quit, &Arc::default())),
                    future::ready,
                )
            })
            .unwrap();
        assert_eq!(backend.join().unwrap(), ExitCode::SUCCESS);

        let logs = fs::read_to_string(dir.path().join("data/logs/d2r-save-manager.log")).unwrap();
        assert!(
            logs.contains(r"Saves folder: %USERPROFILE%\saves"),
            "{logs}"
        );
        // the data folder used, written at the start by the server
        assert!(
            logs.contains("INFO  [server]     Data folder: %USERPROFILE%\\data\n"),
            "{logs}"
        );
        assert!(!logs.contains(&profile), "{logs}");
    }

    /// Installs the logs given by the backend on its own thread, for the rest of the thread.
    fn install_on_thread(logs: Dispatch) {
        std::mem::forget(tracing::dispatcher::set_default(&logs));
    }

    #[tag(integration)]
    #[test]
    fn the_level_of_the_logs_of_the_settings_file_applies_once_it_is_read() {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(dir.path().join("data")).unwrap();
        fs::write(
            dir.path().join("data/settings.json"),
            r#"{ "logLevel" : "warn" }"#,
        )
        .unwrap();
        let variables = variables(&dir, "0");
        let args: Vec<String> = Vec::new();
        let backend = thread::Builder::new()
            .stack_size(MAIN_STACK)
            .spawn(move || {
                run(
                    &args,
                    &|name| variables.get(name).cloned(),
                    Arc::new(Game(false)),
                    install_on_thread,
                    session(Opened::default(), icon(TrayAction::Quit, &Arc::default())),
                    future::ready,
                )
            })
            .unwrap();
        assert_eq!(backend.join().unwrap(), ExitCode::SUCCESS);

        let logs = fs::read_to_string(dir.path().join("data/logs/d2r-save-manager.log")).unwrap();
        // the data folder and the folder of the saves are logged before the level of the
        // settings applies
        assert!(logs.contains("Data folder: "), "{logs}");
        assert!(logs.contains("Saves folder: "), "{logs}");
        assert!(!logs.contains("Listening on"), "{logs}");
        assert!(!logs.contains("Server stopped"), "{logs}");
    }

    #[tag(integration)]
    #[test]
    fn an_invalid_configuration_refuses_to_start() {
        let dir = TempDir::new().expect("temporary folder");
        // a backend started by mistake stops at once
        let code = run_with(variables(&dir, "eighty"), None, future::ready);
        assert_eq!(code, ExitCode::FAILURE);
        assert!(!dir.path().join("data").exists());
    }

    #[tag(integration)]
    #[test]
    fn a_port_already_used_refuses_to_start() {
        let dir = TempDir::new().expect("temporary folder");
        let used = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = used.local_addr().unwrap().port();
        let code = run_with(
            variables(&dir, &port.to_string()),
            Some(port),
            future::ready,
        );
        assert_eq!(code, ExitCode::FAILURE);
    }

    /// A shutdown at once, noting in `listened` that the backend listened.
    fn noting(
        listened: &Arc<AtomicBool>,
    ) -> impl FnOnce(SocketAddr) -> future::Ready<()> + Send + use<> {
        let listened = Arc::clone(listened);
        move |_| {
            listened.store(true, Ordering::SeqCst);
            future::ready(())
        }
    }

    #[tag(integration)]
    #[test]
    fn a_second_backend_on_the_same_data_opens_the_interface_of_the_first_and_ends() {
        let dir = TempDir::new().expect("temporary folder");
        // a port free when chosen, that the second backend would listen on
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let second = variables(&dir, &port.to_string());
        let opened = Opened::default();
        let listened = Arc::new(AtomicBool::new(false));
        let (kept_opened, shutdown) = (Arc::clone(&opened), noting(&listened));
        let answer = Arc::new(Mutex::new(None));
        let kept = Arc::clone(&answer);

        let first = run_with(variables(&dir, "0"), Some(0), move |_| async move {
            let code = tokio::task::spawn_blocking(move || {
                run_opening(second, Some(port), kept_opened, shutdown)
            })
            .await
            .unwrap();
            *kept.lock().unwrap() = Some(code);
        });

        assert_eq!(first, ExitCode::SUCCESS);
        assert_eq!(answer.lock().unwrap().take(), Some(ExitCode::SUCCESS));
        assert!(
            !listened.load(Ordering::SeqCst),
            "the second backend listened"
        );
        assert_eq!(
            *opened.lock().unwrap(),
            [format!("http://127.0.0.1:{port}/")]
        );
        // the first one ended: the data folder is free again
        let code = run_with(variables(&dir, "0"), Some(0), noting(&listened));
        assert_eq!(code, ExitCode::SUCCESS);
        assert!(
            listened.load(Ordering::SeqCst),
            "the third backend did not listen"
        );
    }

    #[tag(integration)]
    #[test]
    fn a_data_folder_that_cannot_be_locked_refuses_to_start() {
        let dir = TempDir::new().expect("temporary folder");
        // a folder where the lock file would be
        fs::create_dir_all(dir.path().join("data/d2r-save-manager.lock")).unwrap();
        let listened = Arc::new(AtomicBool::new(false));

        let code = run_with(variables(&dir, "0"), Some(0), noting(&listened));

        assert_eq!(code, ExitCode::FAILURE);
        assert!(!listened.load(Ordering::SeqCst), "the backend listened");
    }

    #[tag(integration)]
    #[test]
    fn the_icon_is_shown_while_the_backend_serves() {
        let dir = TempDir::new().expect("temporary folder");
        let mut variables = variables(&dir, "0");
        variables.remove("D2R_TRAY");
        let opened = Opened::default();
        let gone = Arc::new(AtomicBool::new(false));
        let seen = Arc::clone(&gone);
        let shown_while_serving = Arc::new(Mutex::new(None));
        let kept = Arc::clone(&shown_while_serving);

        let code = run_showing(
            variables,
            Some(0),
            Arc::clone(&opened),
            icon(TrayAction::Open, &gone),
            move |addr| async move {
                let status = request(addr, "GET", "/api/status").await.status;
                *kept.lock().unwrap() = Some((addr, status, !seen.load(Ordering::SeqCst)));
            },
        );

        assert_eq!(code, ExitCode::SUCCESS);
        let (addr, status, shown) = shown_while_serving.lock().unwrap().take().unwrap();
        assert_eq!(status, 200);
        assert!(shown, "the icon was gone while the backend served");
        assert!(gone.load(Ordering::SeqCst));
        // the menu opens the interface on the address listened on
        assert_eq!(*opened.lock().unwrap(), [format!("http://{addr}/")]);
    }

    /// The number of starts of the overlay by a backend with the variable `D2R_TRAY` at `tray`,
    /// the game running, once `enough` of them are seen or after a while.
    fn starts_of_the_overlay(tray: &str, enough: usize, program: FakeProgram) -> usize {
        let dir = TempDir::new().expect("temporary folder");
        let mut variables = variables(&dir, "0");
        variables.insert("D2R_TRAY".to_owned(), tray.to_owned());
        let program = Arc::new(program);
        let seen = Arc::clone(&program);
        let mut session = session(
            Opened::default(),
            icon(TrayAction::OpenLogs, &Arc::default()),
        );
        session.overlay = program.clone();
        let code = run(
            &[],
            &|name| variables.get(name).cloned(),
            Arc::new(Game(true)),
            log_probe,
            session,
            move |_| async move {
                for _ in 0..100 {
                    if seen.started() < enough {
                        tokio::time::sleep(Duration::from_millis(10)).await;
                    }
                }
            },
        );
        assert_eq!(code, ExitCode::SUCCESS);
        program.started()
    }

    #[tag(integration)]
    #[test]
    fn the_overlay_starts_with_the_game_but_never_without_the_icon() {
        assert_eq!(starts_of_the_overlay("true", 1, FakeProgram::default()), 1);
        // a backend of a test, or without a session
        assert_eq!(starts_of_the_overlay("false", 1, FakeProgram::default()), 0);
    }

    #[tag(integration)]
    #[test]
    fn an_overlay_that_is_not_installed_is_never_started() {
        let absent = FakeProgram {
            absent: true,
            ..FakeProgram::default()
        };
        assert_eq!(starts_of_the_overlay("true", 1, absent), 0);
    }

    #[tag(integration)]
    #[test]
    fn an_overlay_that_is_not_installed_is_said_once_at_the_start_and_left_out_of_the_menu() {
        for (absent, lines) in [(true, 1), (false, 0)] {
            let dir = TempDir::new().expect("temporary folder");
            let mut variables = variables(&dir, "0");
            variables.remove("D2R_TRAY");
            let shown = Arc::new(Mutex::new(None));
            let kept = Arc::clone(&shown);
            let show: ShowTray = Box::new(move |tray| {
                *kept.lock().unwrap() = Some(tray.texts().overlay.is_some());
                Box::new(())
            });
            let mut session = session(Opened::default(), show);
            session.overlay = Arc::new(FakeProgram {
                absent,
                ..FakeProgram::default()
            });
            let backend = thread::spawn(move || {
                run(
                    &[],
                    &|name| variables.get(name).cloned(),
                    Arc::new(Game(false)),
                    install_on_thread,
                    session,
                    future::ready,
                )
            });
            assert_eq!(backend.join().unwrap(), ExitCode::SUCCESS);

            assert_eq!(*shown.lock().unwrap(), Some(!absent));
            let logs = dir.path().join("data/logs/d2r-save-manager.log");
            let logs = fs::read_to_string(logs).unwrap();
            let said = "INFO  [server]     The overlay is not installed: \
                        the application runs without it\n";
            assert_eq!(logs.matches(said).count(), lines, "{logs}");
        }
    }

    #[tag(integration)]
    #[test]
    fn quit_from_the_icon_stops_the_backend_like_ctrl_c() {
        let dir = TempDir::new().expect("temporary folder");
        let mut variables = variables(&dir, "0");
        variables.remove("D2R_TRAY");
        let gone = Arc::new(AtomicBool::new(false));
        let show = icon(TrayAction::Quit, &gone);

        let start = Instant::now();

        // without the icon, this backend would only stop after its long wait
        let code = run_showing(variables, Some(0), Opened::default(), show, |_| {
            tokio::time::sleep(Duration::from_secs(60))
        });

        assert_eq!(code, ExitCode::SUCCESS);
        assert!(start.elapsed() < Duration::from_secs(10));
        assert!(gone.load(Ordering::SeqCst));
    }

    /// Runs `--quit` with `variables`, checked to never listen.
    fn quit_with(variables: HashMap<String, String>) -> ExitCode {
        let port = variables["D2R_PORT"].parse().ok();
        let show = icon(TrayAction::Open, &Arc::default());
        let listened = Arc::new(AtomicBool::new(false));
        let shutdown = noting(&listened);
        let code = run_args(
            &["--quit"],
            variables,
            port,
            Opened::default(),
            show,
            shutdown,
        );
        assert!(!listened.load(Ordering::SeqCst), "--quit listened");
        code
    }

    #[tag(integration)]
    #[test]
    fn quit_without_a_backend_running_succeeds_and_starts_nothing() {
        let dir = TempDir::new().expect("temporary folder");
        let code = quit_with(variables(&dir, "0"));
        assert_eq!(code, ExitCode::SUCCESS);
        // no lock, no log file, no settings: the data folder is not even created
        assert!(!dir.path().join("data").exists());
    }

    #[tag(integration)]
    #[test]
    fn quit_stops_the_backend_running_on_the_same_data_folder() {
        let dir = TempDir::new().expect("temporary folder");
        let quitting = variables(&dir, "0");
        let (sent, received) = mpsc::channel();
        let start = Instant::now();

        // without --quit, this backend would only stop after its long wait
        let code = run_with(variables(&dir, "0"), Some(0), move |_| {
            thread::spawn(move || sent.send(quit_with(quitting)));
            tokio::time::sleep(Duration::from_secs(60))
        });

        assert_eq!(code, ExitCode::SUCCESS);
        assert!(start.elapsed() < Duration::from_secs(10));
        // --quit saw it stop
        assert_eq!(received.recv_timeout(LIMIT), Ok(ExitCode::SUCCESS));
    }
    #[tag(integration)]
    #[test]
    fn open_shows_the_interface_once_the_backend_listens() {
        let dir = TempDir::new().expect("temporary folder");
        let opened = Opened::default();
        let seen = Arc::clone(&opened);
        let while_serving = Arc::new(Mutex::new(None));
        let kept = Arc::clone(&while_serving);
        let show = icon(TrayAction::Open, &Arc::default());

        let code = run_args(
            &["--open"],
            variables(&dir, "0"),
            Some(0),
            Arc::clone(&opened),
            show,
            move |addr| async move {
                // already opened while it serves, on the address it listens on
                *kept.lock().unwrap() = Some((addr, seen.lock().unwrap().clone()));
            },
        );

        assert_eq!(code, ExitCode::SUCCESS);
        let (addr, opened_while_serving) = while_serving.lock().unwrap().take().unwrap();
        assert_eq!(opened_while_serving, [format!("http://{addr}/")]);
        // once only
        assert_eq!(*opened.lock().unwrap(), [format!("http://{addr}/")]);
    }

    #[tag(integration)]
    #[test]
    fn open_on_a_second_launch_only_opens_the_interface_of_the_first_once() {
        let dir = TempDir::new().expect("temporary folder");
        // a port free when chosen, that the second backend would listen on
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let second = variables(&dir, &port.to_string());
        let opened = Opened::default();
        let listened = Arc::new(AtomicBool::new(false));
        let (kept_opened, shutdown) = (Arc::clone(&opened), noting(&listened));
        let answer = Arc::new(Mutex::new(None));
        let kept = Arc::clone(&answer);

        let first = run_with(variables(&dir, "0"), Some(0), move |_| async move {
            let code = tokio::task::spawn_blocking(move || {
                let show = icon(TrayAction::Open, &Arc::default());
                run_args(&["--open"], second, Some(port), kept_opened, show, shutdown)
            })
            .await
            .unwrap();
            *kept.lock().unwrap() = Some(code);
        });

        assert_eq!(first, ExitCode::SUCCESS);
        assert_eq!(answer.lock().unwrap().take(), Some(ExitCode::SUCCESS));
        assert!(
            !listened.load(Ordering::SeqCst),
            "the second backend listened"
        );
        // like without --open: the interface of the first one, once
        assert_eq!(
            *opened.lock().unwrap(),
            [format!("http://127.0.0.1:{port}/")]
        );
    }
}
