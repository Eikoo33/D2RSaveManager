//! The overlay above the game, as the application drives it: its program started with the
//! properties of the backend, never twice on a data folder, and its end watched. Its orders go through
//! [`crate::overlay_link`]; what is done and what fails is logged here.

use std::io;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use process_wrap::std::{ChildWrapper, CommandWrap, JobObject, KillOnDrop};

use crate::overlay_link::{self, Delivery, TrayOrder};

/// File name of the program of the overlay, beside the executable of the application.
const PROGRAM: &str = "d2r-overlay.exe";

/// Port to the program of the overlay.
pub trait OverlayProgram: Send + Sync {
    /// Whether the program is installed.
    fn installed(&self) -> bool;

    /// Starts the overlay with the arguments `args`, without waiting for it.
    fn start(&self, args: &[String]) -> io::Result<Box<dyn StartedOverlay>>;
}

/// The process of an overlay started by the application.
pub trait StartedOverlay: Send {
    /// How the process ended, none while it runs.
    fn ended(&mut self) -> Option<ExitStatus>;

    /// Ends the process at once.
    fn end_by_force(&mut self);
}

/// The program of the overlay on the disk.
pub struct Executable(PathBuf);

impl Executable {
    /// The program of the overlay beside the executable `application`.
    pub fn beside(application: &Path) -> Executable {
        Executable(application.with_file_name(PROGRAM))
    }

    /// Starts the program through `in_job`, which puts it in a job that ends with the application.
    /// Without the job, it starts all the same: it then only stops by itself, once the backend no
    /// longer answers.
    fn start_through(&self, in_job: Spawn, args: &[String]) -> io::Result<Box<dyn StartedOverlay>> {
        let Executable(program) = self;
        let command = || {
            let mut command = Command::new(program);
            command
                .args(args)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            command
        };
        in_job(command())
            .or_else(|refused| {
                // a process that no job takes is ended before it runs: this one is the only one
                let child = command().spawn()?;
                tracing::warn!(
                    "The overlay will not end at once if the application is killed: {refused}"
                );
                Ok(Box::new(child) as Box<dyn ChildWrapper>)
            })
            .map(|child| Box::new(child) as Box<dyn StartedOverlay>)
            .map_err(|error: io::Error| io::Error::other(format!("{}: {error}", program.display())))
    }
}

/// Starts a command: [`spawn_in_job`], unless a test makes it fail.
type Spawn = fn(Command) -> io::Result<Box<dyn ChildWrapper>>;

impl OverlayProgram for Executable {
    fn installed(&self) -> bool {
        self.0.is_file()
    }

    /// Starts the program, which reads and writes nothing in the console of the application and
    /// ends with it; its error names it.
    fn start(&self, args: &[String]) -> io::Result<Box<dyn StartedOverlay>> {
        self.start_through(spawn_in_job, args)
    }
}

/// Starts `command` inside a Windows Job Object of its own, which Windows closes when the
/// application ends, however it ends: the process and those it started then end at once.
///
/// `into_inner` twice leaves the process alone, without the end by [`KillOnDrop`] nor the wait for
/// the whole job by [`JobObject`]. It keeps the job open until the end of the application: an
/// overlay that stops by itself leaves its `WebView2` processes the time to close.
fn spawn_in_job(command: Command) -> io::Result<Box<dyn ChildWrapper>> {
    let child = CommandWrap::from(command)
        .wrap(JobObject)
        .wrap(KillOnDrop)
        .spawn()?;
    Ok(child.into_inner().into_inner())
}

impl StartedOverlay for Box<dyn ChildWrapper> {
    /// A process that cannot be looked at is taken for running.
    fn ended(&mut self) -> Option<ExitStatus> {
        self.try_wait().ok().flatten()
    }

    /// The only refusal of Windows is for a process that has just ended.
    fn end_by_force(&mut self) {
        let _ = self.start_kill();
    }
}

/// Port to the time that passes.
pub(crate) trait Time: Send + Sync {
    /// Now.
    fn now(&self) -> Instant;

    /// Waits for `pause`.
    fn pause(&self, pause: Duration);
}

/// The time of the machine.
struct MachineTime;

impl Time for MachineTime {
    fn now(&self) -> Instant {
        Instant::now()
    }

    fn pause(&self, pause: Duration) {
        thread::sleep(pause);
    }
}

/// What starts the overlay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartedBy {
    /// The menu of the notification-area icon.
    Menu,
    /// The start of the game.
    Game,
}

impl StartedBy {
    /// How the overlay is started (English text for the logs).
    fn how(self) -> &'static str {
        match self {
            StartedBy::Menu => "from the menu of the notification-area icon",
            StartedBy::Game => "with the game",
        }
    }
}

/// What stops the overlay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoppedBy {
    /// The menu of the notification-area icon.
    Menu,
    /// The application, which quits from the same menu.
    Quit,
    /// The end of the game.
    GameClosed,
}

impl StoppedBy {
    /// Why the overlay is stopped (English text for the logs).
    fn why(self) -> &'static str {
        match self {
            StoppedBy::Menu => "menu of the notification-area icon",
            StoppedBy::Quit => "the application quits",
            StoppedBy::GameClosed => "the game closed",
        }
    }
}

/// An overlay started by the application.
struct Launched {
    process: Box<dyn StartedOverlay>,
    /// When the application asked it to stop: its end is expected from then on.
    stop_asked: Option<Instant>,
}

/// How long an overlay asked to stop may take to end, before it is ended by force.
const LONGEST_END: Duration = Duration::from_secs(5);

/// Pause between two looks at an overlay that closes, when the application waits for its end.
const END_PAUSE: Duration = Duration::from_millis(20);

/// The overlay of a data folder.
pub struct OverlayControl {
    program: Arc<dyn OverlayProgram>,
    args: Vec<String>,
    data_dir: PathBuf,
    launched: Mutex<Option<Launched>>,
    time: Arc<dyn Time>,
}

impl OverlayControl {
    /// The overlay `program` of the backend listening on `listening`, whose settings are in
    /// `settings_file` and whose data folder is `data_dir`.
    pub fn new(
        program: Arc<dyn OverlayProgram>,
        listening: SocketAddr,
        settings_file: &Path,
        data_dir: &Path,
    ) -> OverlayControl {
        OverlayControl {
            program,
            args: vec![
                format!("--d2r.address={}", listening.ip()),
                format!("--d2r.port={}", listening.port()),
                format!("--d2r.settings-file={}", settings_file.display()),
            ],
            data_dir: data_dir.to_path_buf(),
            launched: Mutex::default(),
            time: Arc::new(MachineTime),
        }
    }

    /// Whether the overlay runs, whoever started it. A lock that cannot be read is taken for free:
    /// the overlay itself says then why it cannot start.
    pub fn running(&self) -> bool {
        self.runs(&mut self.launched())
    }

    /// [`OverlayControl::running`], the process started by the application being `launched`.
    fn runs(&self, launched: &mut Option<Launched>) -> bool {
        // its process first: it only takes its lock a moment after its start
        alive(launched).is_some() || overlay_link::running(&self.data_dir).unwrap_or(false)
    }

    /// Starts the overlay, unless it already runs. Its start and its failure are logged.
    pub fn start(&self, by: StartedBy) {
        // held until the end: two starts at once give a single overlay
        let mut launched = self.launched();
        if self.runs(&mut launched) {
            tracing::info!("Overlay not started again: it already runs");
            return;
        }
        match self.program.start(&self.args) {
            Ok(process) => {
                *launched = Some(Launched {
                    process,
                    stop_asked: None,
                });
                tracing::info!("Overlay started {}", by.how());
            }
            Err(error) => tracing::warn!("Cannot start the overlay: {error}"),
        }
    }

    /// Stops the overlay, whoever started it. It waits at most 2 s for the overlay to take the
    /// order. An overlay started by the application that takes no order is ended by force. One
    /// already asked to stop is left to close: [`OverlayControl::watch`] sees that it does.
    pub fn stop(&self, by: StoppedBy) {
        let why = by.why();
        // before the order: the overlay may end as soon as it takes it
        if let Some(overlay) = alive(&mut self.launched()) {
            if overlay.stop_asked.is_some() {
                // it closes its windows, then its pipe: a second order would change nothing, or find
                // the pipe closed and end by force an overlay that already stops
                tracing::info!("Stop of the overlay already asked: {why}");
                return;
            }
            overlay.stop_asked = Some(self.time.now());
        }
        // without the lock on the process, which the icon also reads
        let delivery = overlay_link::send(&self.data_dir, TrayOrder::Stop);
        let mut launched = self.launched();
        match (delivery, alive(&mut launched)) {
            (Ok(Delivery::Received), _) => tracing::info!("Stop of the overlay asked: {why}"),
            // it does not listen yet, or no longer
            (_, Some(overlay)) => {
                overlay.process.end_by_force();
                *launched = None;
                tracing::warn!("Overlay ended by force, it took no order: {why}");
            }
            (Ok(Delivery::NotRunning), None) => {}
            (Err(error), None) => tracing::warn!("Cannot stop the overlay ({why}): {error}"),
        }
    }

    /// Stops the overlay because the application quits. If the application started it, waits for
    /// its end, and ends it by force if it takes too long: nothing could end it afterwards.
    pub fn stop_and_wait(&self) {
        self.stop(StoppedBy::Quit);
        let limit = self.time.now() + LONGEST_END;
        loop {
            let now = self.time.now();
            // the wait has its own limit, whatever still closes
            if limit.saturating_duration_since(now).is_zero() || !self.closing_at(now) {
                break;
            }
            self.time.pause(END_PAUSE);
        }
        // at the limit, an overlay whose own 5 s are over is ended by force
        self.watch();
    }

    /// Opens the settings of the overlay. It waits at most 2 s for the overlay to take the order.
    pub fn open_settings(&self) {
        match overlay_link::send(&self.data_dir, TrayOrder::OpenSettings) {
            Ok(Delivery::Received) => tracing::info!("Settings of the overlay asked"),
            Ok(Delivery::NotRunning) => {
                tracing::info!("Settings of the overlay not opened: it does not run");
            }
            Err(error) => tracing::warn!("Cannot open the settings of the overlay: {error}"),
        }
    }

    /// Looks at the process started by the application: an end that it did not ask is logged, once.
    /// An overlay that takes too long to end once asked to stop is ended by force.
    pub fn watch(&self) {
        self.closing_at(self.time.now());
    }

    /// [`OverlayControl::watch`] at the time `now`: whether the overlay started by the application
    /// still closes.
    fn closing_at(&self, now: Instant) -> bool {
        let mut launched = self.launched();
        let Some(overlay) = alive(&mut launched) else {
            return false;
        };
        let Some(asked) = overlay.stop_asked else {
            return false;
        };
        if now < asked + LONGEST_END {
            return true;
        }
        // then forgotten: Windows may take a moment to end the process
        overlay.process.end_by_force();
        *launched = None;
        tracing::warn!(
            "Overlay ended by force, it still ran {LONGEST_END:?} after its stop was asked"
        );
        false
    }

    /// The overlay started by the application, none once its end is seen.
    fn launched(&self) -> MutexGuard<'_, Option<Launched>> {
        self.launched.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The overlay started by the application, if it still runs. Its end is seen here, and logged when
/// the application did not ask for it.
fn alive(launched: &mut Option<Launched>) -> Option<&mut Launched> {
    if let Some(overlay) = launched
        && let Some(status) = overlay.process.ended()
    {
        if overlay.stop_asked.is_none() {
            if status.code() == Some(overlay_link::STOPPED_FROM_PANEL.into()) {
                tracing::info!("Overlay stopped: asked by the user from the panel");
            } else {
                tracing::warn!("The overlay stopped without being asked ({status})");
            }
        }
        *launched = None;
    }
    launched.as_mut()
}

#[cfg(test)]
pub(crate) mod fakes;

#[cfg(test)]
mod tests {
    use std::env;
    use std::fs;
    use std::io;
    use std::path::{Path, PathBuf};
    use std::process::{Command, ExitStatus, Stdio};
    use std::slice;
    use std::sync::{Arc, OnceLock};
    use std::thread;
    use std::time::{Duration, Instant};

    use d2r_app::testing::log_capture::{Logged, captured};
    use d2r_test_tag::tag;
    use process_wrap::std::ChildWrapper;
    use tempfile::TempDir;
    use tracing::Level;

    use super::fakes::{FakeProgram, FakeTime, control};
    use super::{
        Executable, MachineTime, OverlayControl, OverlayProgram, StartedBy, StartedOverlay,
        StoppedBy, Time, spawn_in_job,
    };
    use crate::overlay_link::{
        self,
        fakes::{order_sent_by, refusing_orders},
    };

    /// An event of the log.
    fn logged(level: Level, text: &str) -> Logged {
        (level, text.to_owned())
    }

    #[tag(unit)]
    #[test]
    fn the_overlay_starts_with_the_three_properties_of_the_backend() {
        let dir = TempDir::new().expect("temporary folder");
        let program = Arc::new(FakeProgram::default());
        let overlay = control(&program, "[::1]:18191", dir.path());

        let ((), logs) = captured(|| overlay.start(StartedBy::Menu));

        assert_eq!(
            *program.starts.lock().unwrap(),
            [[
                "--d2r.address=::1".to_owned(),
                "--d2r.port=18191".to_owned(),
                format!(
                    "--d2r.settings-file={}",
                    dir.path().join("settings.json").display()
                ),
            ]]
        );
        assert_eq!(
            logs,
            [logged(
                Level::INFO,
                "Overlay started from the menu of the notification-area icon"
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_overlay_already_started_is_not_started_again_until_it_ends() {
        let dir = TempDir::new().expect("temporary folder");
        let program = Arc::new(FakeProgram::default());
        let overlay = control(&program, "127.0.0.1:18191", dir.path());
        assert!(!overlay.running());
        overlay.start(StartedBy::Menu);
        assert!(overlay.running());

        // its lock is not taken yet: its process alone says that it runs
        let ((), logs) = captured(|| overlay.start(StartedBy::Menu));
        assert_eq!(program.started(), 1);
        assert_eq!(
            logs,
            [logged(
                Level::INFO,
                "Overlay not started again: it already runs"
            )]
        );

        program.end(0);
        assert!(!overlay.running());
        overlay.start(StartedBy::Menu);
        assert_eq!(program.started(), 2);
    }

    #[tag(unit)]
    #[test]
    fn an_overlay_started_by_hand_on_the_data_folder_is_seen_and_not_started_again() {
        let dir = TempDir::new().expect("temporary folder");
        let program = Arc::new(FakeProgram::default());
        let overlay = control(&program, "127.0.0.1:18191", dir.path());
        let by_hand = overlay_link::lock(dir.path()).unwrap();

        assert!(overlay.running());
        overlay.start(StartedBy::Menu);
        assert_eq!(program.started(), 0);

        drop(by_hand);
        assert!(!overlay.running());
    }

    #[tag(unit)]
    #[test]
    fn a_program_that_cannot_be_started_is_logged_and_the_application_goes_on() {
        let dir = TempDir::new().expect("temporary folder");
        let program = Arc::new(FakeProgram {
            missing: true,
            ..FakeProgram::default()
        });
        let overlay = control(&program, "127.0.0.1:18191", dir.path());

        let ((), logs) = captured(|| overlay.start(StartedBy::Menu));

        assert_eq!(
            logs,
            [logged(
                Level::WARN,
                "Cannot start the overlay: no such program"
            )]
        );
        assert!(!overlay.running());
    }

    #[tag(unit)]
    #[test]
    fn the_orders_of_the_menu_are_sent_to_the_overlay_and_logged() {
        let dir = TempDir::new().expect("temporary folder");
        let program = Arc::new(FakeProgram::default());
        let overlay = control(&program, "127.0.0.1:18191", dir.path());

        let (order, logs) =
            captured(|| order_sent_by(dir.path(), || overlay.stop(StoppedBy::Menu)));
        assert_eq!(order, "stop");
        assert_eq!(
            logs,
            [logged(
                Level::INFO,
                "Stop of the overlay asked: menu of the notification-area icon"
            )]
        );

        let (order, logs) = captured(|| order_sent_by(dir.path(), || overlay.open_settings()));
        assert_eq!(order, "open-settings");
        assert_eq!(logs, [logged(Level::INFO, "Settings of the overlay asked")]);
    }

    #[tag(unit)]
    #[test]
    fn without_an_overlay_nothing_is_stopped_and_the_settings_are_not_opened() {
        let dir = TempDir::new().expect("temporary folder");
        let program = Arc::new(FakeProgram::default());
        let overlay = control(&program, "127.0.0.1:18191", dir.path());

        assert_eq!(captured(|| overlay.stop(StoppedBy::Menu)).1, []);
        assert_eq!(
            captured(|| overlay.open_settings()).1,
            [logged(
                Level::INFO,
                "Settings of the overlay not opened: it does not run"
            )]
        );
        // the program is never started by an order
        assert_eq!(program.started(), 0);
    }

    #[tag(unit)]
    #[test]
    fn an_order_that_the_overlay_refuses_is_logged() {
        let dir = TempDir::new().expect("temporary folder");
        let program = Arc::new(FakeProgram::default());
        let overlay = control(&program, "127.0.0.1:18191", dir.path());

        let ((), logs) = captured(|| {
            refusing_orders(dir.path(), || {
                overlay.stop(StoppedBy::Menu);
                overlay.open_settings();
            });
        });

        assert_eq!(logs.len(), 2, "{logs:?}");
        for ((level, text), start) in logs.iter().zip([
            "Cannot stop the overlay (menu of the notification-area icon): ",
            "Cannot open the settings of the overlay: ",
        ]) {
            assert_eq!(*level, Level::WARN);
            let error = text.strip_prefix(start).expect(text);
            assert_ne!(error, "");
        }
    }

    #[tag(unit)]
    #[test]
    fn an_overlay_started_by_the_application_that_takes_no_order_is_ended_by_force() {
        let dir = TempDir::new().expect("temporary folder");
        let program = Arc::new(FakeProgram::default());
        let overlay = control(&program, "127.0.0.1:18191", dir.path());
        let forced = logged(
            Level::WARN,
            "Overlay ended by force, it took no order: menu of the notification-area icon",
        );

        // it does not run on the data folder yet: it still starts
        overlay.start(StartedBy::Menu);
        let ((), logs) = captured(|| overlay.stop(StoppedBy::Menu));
        assert_eq!(logs, slice::from_ref(&forced));
        assert!(!overlay.running());

        // it refuses the order
        overlay.start(StartedBy::Menu);
        let ((), logs) = captured(|| refusing_orders(dir.path(), || overlay.stop(StoppedBy::Menu)));
        assert_eq!(logs, [forced]);
        assert!(!overlay.running());
    }

    #[tag(unit)]
    #[test]
    fn an_end_that_nobody_asked_is_logged_once_with_its_exit_code_and_starts_nothing() {
        let dir = TempDir::new().expect("temporary folder");
        let program = Arc::new(FakeProgram::default());
        let overlay = control(&program, "127.0.0.1:18191", dir.path());
        for (code, shown) in [(0xc000_0005, "exit code: 0xc0000005"), (0, "exit code: 0")] {
            overlay.start(StartedBy::Menu);
            assert_eq!(captured(|| overlay.watch()).1, []);
            program.end(code);
            let ((), logs) = captured(|| {
                overlay.watch();
                overlay.watch();
            });
            let text = format!("The overlay stopped without being asked ({shown})");
            assert_eq!(logs, [logged(Level::WARN, &text)]);
        }
        assert_eq!(program.started(), 2);

        // an order that comes after the end does not hide it
        overlay.start(StartedBy::Menu);
        program.end(3);
        let ((), logs) = captured(|| overlay.stop(StoppedBy::GameClosed));
        let text = "The overlay stopped without being asked (exit code: 3)";
        assert_eq!(logs, [logged(Level::WARN, text)]);
    }

    #[tag(unit)]
    #[test]
    fn an_end_asked_by_the_user_from_the_panel_is_logged_once_without_a_warning() {
        let dir = TempDir::new().expect("temporary folder");
        let program = Arc::new(FakeProgram::default());
        let overlay = control(&program, "127.0.0.1:18191", dir.path());
        overlay.start(StartedBy::Game);
        program.end(overlay_link::STOPPED_FROM_PANEL.into());
        let ((), logs) = captured(|| {
            overlay.watch();
            overlay.watch();
        });
        let text = "Overlay stopped: asked by the user from the panel";
        assert_eq!(logs, [logged(Level::INFO, text)]);
        assert_eq!(program.started(), 1);

        // the application had asked for the stop: it has already said why
        overlay.start(StartedBy::Game);
        order_sent_by(dir.path(), || overlay.stop(StoppedBy::GameClosed));
        program.end(overlay_link::STOPPED_FROM_PANEL.into());
        assert_eq!(captured(|| overlay.watch()).1, []);
    }

    #[tag(unit)]
    #[test]
    fn an_end_asked_by_an_order_or_forced_is_not_a_crash() {
        let dir = TempDir::new().expect("temporary folder");
        let program = Arc::new(FakeProgram::default());
        let overlay = control(&program, "127.0.0.1:18191", dir.path());

        overlay.start(StartedBy::Game);
        order_sent_by(dir.path(), || overlay.stop(StoppedBy::GameClosed));
        program.end(0);
        assert_eq!(captured(|| overlay.watch()).1, []);

        overlay.start(StartedBy::Game);
        overlay.stop(StoppedBy::Quit);
        assert_eq!(captured(|| overlay.watch()).1, []);

        // the next overlay is watched again
        overlay.start(StartedBy::Menu);
        program.end(1);
        assert_eq!(captured(|| overlay.watch()).1.len(), 1);
    }

    #[tag(unit)]
    #[test]
    fn an_overlay_that_took_the_order_and_still_closes_is_not_ended_by_a_second_stop() {
        let dir = TempDir::new().expect("temporary folder");
        let program = Arc::new(FakeProgram::default());
        let overlay = control(&program, "127.0.0.1:18191", dir.path());
        overlay.start(StartedBy::Menu);
        order_sent_by(dir.path(), || overlay.stop(StoppedBy::Menu));

        // it took the order, but its process has not ended yet
        let ((), logs) = captured(|| overlay.stop(StoppedBy::Quit));

        assert_eq!(
            logs,
            [logged(
                Level::INFO,
                "Stop of the overlay already asked: the application quits"
            )]
        );
        assert!(overlay.running());
    }

    /// A control whose overlay has taken the order to stop, and when it was asked.
    fn closing(program: &Arc<FakeProgram>, dir: &TempDir) -> (OverlayControl, Instant) {
        let overlay = control(program, "127.0.0.1:18191", dir.path());
        overlay.start(StartedBy::Game);
        order_sent_by(dir.path(), || overlay.stop(StoppedBy::GameClosed));
        let asked = overlay.launched().as_ref().unwrap().stop_asked.unwrap();
        (overlay, asked)
    }

    const STILL_RAN: &str = "Overlay ended by force, it still ran 5s after its stop was asked";

    #[tag(unit)]
    #[test]
    fn an_overlay_that_took_the_order_but_does_not_end_is_ended_by_force_after_five_seconds() {
        let dir = TempDir::new().expect("temporary folder");
        let program = Arc::new(FakeProgram::default());
        let (overlay, asked) = closing(&program, &dir);
        let limit = asked + Duration::from_secs(5);

        let before = limit - Duration::from_nanos(1);
        assert_eq!(captured(|| overlay.closing_at(before)), (true, vec![]));
        assert_eq!(program.forced(), 0);

        // once, even if the process takes a moment to go
        let (_, logs) = captured(|| {
            assert!(!overlay.closing_at(limit));
            assert!(!overlay.closing_at(limit + Duration::from_secs(1)));
        });
        assert_eq!(logs, [logged(Level::WARN, STILL_RAN)]);
        assert_eq!(program.forced(), 1);
    }

    #[tag(unit)]
    #[test]
    fn a_second_stop_leaves_no_more_time_to_the_overlay() {
        let dir = TempDir::new().expect("temporary folder");
        let program = Arc::new(FakeProgram::default());
        let (overlay, asked) = closing(&program, &dir);
        thread::sleep(Duration::from_millis(1));
        overlay.stop(StoppedBy::Menu);
        overlay.closing_at(asked + Duration::from_secs(5));
        assert_eq!(program.forced(), 1);
    }

    #[tag(unit)]
    #[test]
    fn an_overlay_that_nobody_asked_to_stop_runs_as_long_as_it_wants() {
        let dir = TempDir::new().expect("temporary folder");
        let program = Arc::new(FakeProgram::default());
        let overlay = control(&program, "127.0.0.1:18191", dir.path());
        overlay.start(StartedBy::Game);
        assert!(!overlay.closing_at(Instant::now() + Duration::from_secs(3600)));
        assert_eq!(program.forced(), 0);
        assert!(overlay.running());
    }

    /// An overlay started by the application, on the data folder `dir` and in the time `time`.
    fn started_in(
        time: &Arc<FakeTime>,
        program: &Arc<FakeProgram>,
        dir: &TempDir,
    ) -> OverlayControl {
        let mut overlay = control(program, "127.0.0.1:18191", dir.path());
        overlay.time = time.clone();
        overlay.start(StartedBy::Menu);
        overlay
    }

    #[tag(unit)]
    #[test]
    fn the_application_that_quits_waits_for_the_end_of_the_overlay() {
        let dir = TempDir::new().expect("temporary folder");
        let program = Arc::new(FakeProgram::default());
        let ending = Arc::clone(&program);
        let time = Arc::new(FakeTime::new(move |passed| {
            if passed == Duration::from_millis(200) {
                ending.end(0);
            }
        }));
        let overlay = started_in(&time, &program, &dir);

        let order = order_sent_by(dir.path(), || overlay.stop_and_wait());

        assert_eq!(order, "stop");
        assert_eq!(time.passed(), Duration::from_millis(200));
        assert_eq!(program.forced(), 0);
    }

    #[tag(unit)]
    #[test]
    fn the_application_that_quits_ends_a_frozen_overlay_by_force() {
        let dir = TempDir::new().expect("temporary folder");
        let program = Arc::new(FakeProgram::default());
        let time = Arc::new(FakeTime::new(|_| {}));
        let overlay = started_in(&time, &program, &dir);

        let (_, logs) = captured(|| order_sent_by(dir.path(), || overlay.stop_and_wait()));

        assert_eq!(time.passed(), Duration::from_secs(5));
        assert_eq!(program.forced(), 1);
        assert_eq!(logs.last(), Some(&logged(Level::WARN, STILL_RAN)));
    }

    /// As if an overlay was started and asked to stop again at each look: none is ever late.
    #[tag(unit)]
    #[test]
    fn the_application_that_quits_waits_five_seconds_at_most_whatever_still_closes() {
        let dir = TempDir::new().expect("temporary folder");
        let program = Arc::new(FakeProgram::default());
        let closing = Arc::new(OnceLock::<Arc<OverlayControl>>::new());
        let asked_again = Arc::clone(&closing);
        let time = Arc::new(FakeTime::new(move |_| {
            let overlay = asked_again.get().unwrap();
            overlay.launched().as_mut().unwrap().stop_asked = Some(overlay.time.now());
        }));
        let overlay = Arc::new(started_in(&time, &program, &dir));
        assert!(closing.set(Arc::clone(&overlay)).is_ok());

        order_sent_by(dir.path(), || overlay.stop_and_wait());

        assert_eq!(time.passed(), Duration::from_secs(5));
    }

    #[tag(unit)]
    #[test]
    fn the_time_of_the_machine_passes_during_a_pause() {
        let pause = Duration::from_millis(20);
        let before = MachineTime.now();
        MachineTime.pause(pause);
        assert!(MachineTime.now() - before >= pause);
    }

    /// Nothing of the application holds its process: it is neither waited for nor ended.
    #[tag(unit)]
    #[test]
    fn the_application_that_quits_does_not_wait_for_an_overlay_started_without_it() {
        let dir = TempDir::new().expect("temporary folder");
        let program = Arc::new(FakeProgram::default());
        let overlay = control(&program, "127.0.0.1:18191", dir.path());
        let ((), logs) = captured(|| {
            order_sent_by(dir.path(), || {
                overlay.stop_and_wait();
                assert!(overlay.running());
            });
        });
        let asked = "Stop of the overlay asked: the application quits";
        assert_eq!(logs, [logged(Level::INFO, asked)]);
    }

    #[tag(integration)]
    #[test]
    fn a_program_started_can_be_ended_by_force() {
        // a program of Windows without any window, which lasts a minute
        let system = PathBuf::from(std::env::var("SystemRoot").unwrap()).join("System32");
        let ping = Executable(system.join("PING.EXE"));
        assert!(ping.installed());
        let args = ["-n", "60", "127.0.0.1"].map(str::to_owned);
        let mut started = ping.start(&args).unwrap();
        assert!(started.ended().is_none());
        started.end_by_force();
        assert!(ended(&mut *started).is_some());
    }

    #[tag(unit)]
    #[test]
    fn the_program_of_the_overlay_is_beside_the_executable_of_the_application() {
        let Executable(path) = Executable::beside(Path::new(r"C:\app\d2r-save-manager.exe"));
        assert_eq!(path, Path::new(r"C:\app\d2r-overlay.exe"));
    }

    /// The interpreter of commands of Windows: a program without any window, to be started in
    /// the place of the overlay.
    fn interpreter() -> Executable {
        Executable(PathBuf::from(std::env::var("ComSpec").unwrap()))
    }

    /// How `started` ends, none if it still runs after five seconds.
    fn ended(started: &mut dyn StartedOverlay) -> Option<ExitStatus> {
        (0..500).find_map(|_| {
            thread::sleep(Duration::from_millis(10));
            started.ended()
        })
    }

    #[tag(integration)]
    #[test]
    fn a_program_started_gets_its_arguments_and_gives_its_exit_code() {
        let args = ["/d", "/c", "exit", "3"].map(str::to_owned);
        let mut started = interpreter().start(&args).unwrap();
        assert_eq!(
            ended(&mut *started).and_then(|status| status.code()),
            Some(3)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_program_missing_on_the_disk_is_an_error_that_names_it() {
        let dir = TempDir::new().expect("temporary folder");
        let missing = Executable::beside(&dir.path().join("d2r-server.exe"));
        assert!(!missing.installed());
        let (started, logs) = captured(|| missing.start(&[]));
        // the job is not the reason: nothing is said of it
        assert_eq!(logs, []);
        let error = started.err().unwrap().to_string();
        let path = dir.path().join("d2r-overlay.exe").display().to_string();
        assert!(error.starts_with(&format!("{path}: ")), "{error}");
    }

    /// The variable that makes [`an_application_that_starts_a_program`] play its part, with the
    /// file that the program keeps open.
    const APPLICATION: &str = "D2R_TEST_APPLICATION_FILE";

    /// Not a test by itself: the process of an application, run by the tests below. It starts a
    /// program without any window, whose own child lasts a minute, then goes on until its input
    /// closes.
    #[tag(integration)]
    #[test]
    fn an_application_that_starts_a_program() {
        let Ok(file) = env::var(APPLICATION) else {
            return;
        };
        // both processes keep the file open: Windows only lets it go once both have ended
        let args = ["/d", "/c", "ping", "-n", "60", "127.0.0.1", ">", &file].map(str::to_owned);
        interpreter().start(&args).expect("program");
        io::stdin().read_line(&mut String::new()).expect("input");
    }

    /// Whether `done` is true within 20 seconds.
    fn within_twenty_seconds(mut done: impl FnMut() -> bool) -> bool {
        (0..2000).any(|_| {
            thread::sleep(Duration::from_millis(10));
            done()
        })
    }

    /// Whether the program started by an application, and its child, end with the process of this
    /// application, which `end` ends. The application is itself in a job, which stays open: a
    /// terminal or `cargo` can put it in one.
    fn ends_with_the_application(end: impl FnOnce(&mut dyn ChildWrapper)) -> bool {
        let dir = TempDir::new().expect("temporary folder");
        let file = dir.path().join("kept-open.txt");
        let test = "overlay_control::tests::an_application_that_starts_a_program__integration";
        let mut command = Command::new(env::current_exe().expect("test executable"));
        command
            .args(["--exact", test])
            .env(APPLICATION, &file)
            .stdin(Stdio::piped())
            .stdout(Stdio::null());
        let mut application = spawn_in_job(command).expect("application");
        // the child of the program writes there
        assert!(within_twenty_seconds(
            || fs::read(&file).is_ok_and(|text| !text.is_empty())
        ));
        assert!(fs::remove_file(&file).is_err(), "the program runs");
        end(&mut *application);
        application.wait().expect("end of the application");
        within_twenty_seconds(|| fs::remove_file(&file).is_ok())
    }

    #[tag(integration)]
    #[test]
    fn a_program_started_ends_with_the_application_that_is_killed() {
        assert!(ends_with_the_application(|application| {
            application.start_kill().expect("killed");
        }));
    }

    #[tag(integration)]
    #[test]
    fn a_program_started_ends_with_the_application_that_stops() {
        assert!(ends_with_the_application(|application| {
            drop(application.stdin().take());
        }));
    }

    #[tag(integration)]
    #[test]
    fn a_program_that_no_job_takes_starts_all_the_same_and_the_log_says_so() {
        let args = ["/d", "/c", "exit", "3"].map(str::to_owned);
        let refused = |_| Err(io::Error::other("access denied"));
        let (started, logs) = captured(|| interpreter().start_through(refused, &args));
        assert_eq!(
            ended(&mut *started.unwrap()).and_then(|status| status.code()),
            Some(3)
        );
        let text = "The overlay will not end at once if the application is killed: access denied";
        assert_eq!(logs, [logged(Level::WARN, text)]);
    }
}
