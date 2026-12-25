//! The overlay above the game, as the application drives it: its program started with the
//! properties of the backend, never twice on a data folder. Its orders go through
//! [`crate::overlay_link`]; what is done and what fails is logged here.

use std::io;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::overlay_link;

/// File name of the program of the overlay, beside the executable of the application.
const PROGRAM: &str = "d2r-overlay.exe";

/// Port to the program of the overlay.
pub trait OverlayProgram: Send + Sync {
    /// Starts the overlay with the arguments `args`, without waiting for it.
    fn start(&self, args: &[String]) -> io::Result<Box<dyn StartedOverlay>>;
}

/// The process of an overlay started by the application.
pub trait StartedOverlay: Send {
    /// How the process ended, none while it runs.
    fn ended(&mut self) -> Option<ExitStatus>;
}

/// The program of the overlay on the disk.
pub struct Executable(PathBuf);

impl Executable {
    /// The program of the overlay beside the executable `application`.
    pub fn beside(application: &Path) -> Executable {
        Executable(application.with_file_name(PROGRAM))
    }
}

impl OverlayProgram for Executable {
    /// Starts the program, which reads and writes nothing in the console of the application; its
    /// error names it.
    fn start(&self, args: &[String]) -> io::Result<Box<dyn StartedOverlay>> {
        let Executable(program) = self;
        Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map(|child| Box::new(child) as Box<dyn StartedOverlay>)
            .map_err(|error| io::Error::other(format!("{}: {error}", program.display())))
    }
}

impl StartedOverlay for Child {
    /// A process that cannot be looked at is taken for running.
    fn ended(&mut self) -> Option<ExitStatus> {
        self.try_wait().ok().flatten()
    }
}

/// What starts the overlay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartedBy {
    /// The menu of the notification-area icon.
    Menu,
}

impl StartedBy {
    /// How the overlay is started (English text for the logs).
    fn how(self) -> &'static str {
        match self {
            StartedBy::Menu => "from the menu of the notification-area icon",
        }
    }
}

/// The overlay of a data folder.
pub struct OverlayControl {
    program: Arc<dyn OverlayProgram>,
    args: Vec<String>,
    data_dir: PathBuf,
    launched: Mutex<Option<Box<dyn StartedOverlay>>>,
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
        }
    }

    /// Whether the overlay runs, whoever started it. A lock that cannot be read is taken for free:
    /// the overlay itself says then why it cannot start.
    pub fn running(&self) -> bool {
        self.runs(&mut self.launched())
    }

    /// [`OverlayControl::running`], the process started by the application being `launched`.
    fn runs(&self, launched: &mut Option<Box<dyn StartedOverlay>>) -> bool {
        // its process first: it only takes its lock a moment after its start
        launched
            .as_mut()
            .is_some_and(|process| process.ended().is_none())
            || overlay_link::running(&self.data_dir).unwrap_or(false)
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
                *launched = Some(process);
                tracing::info!("Overlay started {}", by.how());
            }
            Err(error) => tracing::warn!("Cannot start the overlay: {error}"),
        }
    }

    /// The process started by the application, none before its first start.
    fn launched(&self) -> MutexGuard<'_, Option<Box<dyn StartedOverlay>>> {
        self.launched.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
pub(crate) mod fakes;

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::thread;
    use std::time::Duration;

    use d2r_app::testing::log_capture::{Logged, captured};
    use tempfile::TempDir;
    use tracing::Level;

    use super::fakes::{FakeProgram, control};
    use super::{Executable, OverlayProgram, StartedBy};
    use crate::overlay_link;

    /// An event of the log.
    fn logged(level: Level, text: &str) -> Logged {
        (level, text.to_owned())
    }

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

    #[test]
    fn a_program_started_gets_its_arguments_and_gives_its_exit_code() {
        let args = ["/d", "/c", "exit", "3"].map(str::to_owned);
        let mut started = interpreter().start(&args).unwrap();
        let ended = (0..500).find_map(|_| {
            thread::sleep(Duration::from_millis(10));
            started.ended()
        });
        assert_eq!(ended.and_then(|status| status.code()), Some(3));
    }

    #[test]
    fn a_program_missing_on_the_disk_is_an_error_that_names_it() {
        let dir = TempDir::new().expect("temporary folder");
        let missing = Executable::beside(&dir.path().join("d2r-server.exe"));
        let error = missing.start(&[]).err().unwrap().to_string();
        let path = dir.path().join("d2r-overlay.exe").display().to_string();
        assert!(error.starts_with(&format!("{path}: ")), "{error}");
    }
}
