//! `--quit`: a running backend listens on a named pipe of its data folder, and a connection
//! to it stops the backend like Quit in the menu of the icon.

use std::fs::{self, File};
use std::future::{self, Future};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread;
use std::time::{Duration, Instant};

use tokio::net::windows::named_pipe::ServerOptions;

use crate::single_instance;

/// The error of a pipe whose instances are all taken.
pub(crate) const ERROR_PIPE_BUSY: i32 = 231;

/// Start of the names of the pipes of the backends.
const PIPE_PREFIX: &str = r"\\.\pipe\d2r-save-manager-";

/// The name of the pipe of the backend running on `data_dir`, which must exist: the same for
/// every spelling of the folder, different for two folders.
pub fn pipe_name(data_dir: &Path) -> io::Result<String> {
    fs::canonicalize(data_dir).map(|canonical| name_of(&canonical))
}

/// The name of the pipe of the folder whose canonical path is `canonical`.
fn name_of(canonical: &Path) -> String {
    format!("{PIPE_PREFIX}{}", hash_of(canonical))
}

/// What tells the pipes of the folder whose canonical path is `canonical` from those of the
/// other folders, at the end of their names.
pub(crate) fn hash_of(canonical: &Path) -> String {
    // FNV-1a rather than the hasher of the standard library, whose result may change with
    // the compiler: an executable must find the pipe of a backend of another build
    let hash = canonical
        .as_os_str()
        .as_encoded_bytes()
        .iter()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
        });
    format!("{hash:016x}")
}

/// Completes when `--quit` connects to the pipe of `data_dir`, which the backend running on
/// it holds the lock of. A pipe that cannot be created is logged, and it never completes.
pub fn until_asked(data_dir: &Path) -> impl Future<Output = ()> + Send + use<> {
    let pipe = pipe_name(data_dir).and_then(|name| {
        // the first and only pipe of this name: no other process listens in its place
        ServerOptions::new().first_pipe_instance(true).create(name)
    });
    async move {
        match pipe {
            Ok(pipe) => {
                // a connection that fails was still made by `--quit`
                let _ = pipe.connect().await;
                tracing::info!("Stopping: asked by --quit");
            }
            Err(error) => {
                tracing::error!("Cannot listen for --quit: {error}");
                future::pending().await
            }
        }
    }
}

/// A backend that `--quit` stops.
pub trait RunningBackend {
    /// Whether it runs (it holds the lock of its data folder).
    fn running(&self) -> io::Result<bool>;
    /// Asks it to stop; false if it does not listen yet (its pipe does not exist).
    fn ask_to_quit(&self) -> io::Result<bool>;
}

/// The backend running on a data folder: seen through the lock of the folder, asked through
/// its pipe.
pub struct LockedFolder(pub PathBuf);

impl RunningBackend for LockedFolder {
    fn running(&self) -> io::Result<bool> {
        single_instance::held(&self.0)
    }

    fn ask_to_quit(&self) -> io::Result<bool> {
        connect(&pipe_name(&self.0)?)
    }
}

/// Connects to the pipe `name`, with the write access that only its owner (the same user)
/// and the administrators have: whether the stop is asked, false if the pipe does not exist.
fn connect(name: &str) -> io::Result<bool> {
    match File::options().write(true).open(name) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        // its only instance is taken by another `--quit`: the stop is already asked
        Err(error) if error.raw_os_error() == Some(ERROR_PIPE_BUSY) => Ok(true),
        Err(error) => Err(error),
    }
}

/// Stops `backend`: asks it to, then waits until it no longer runs, looking every `pause`
/// for at most `limit`. Success if it stopped or did not run, failure on time-out or error.
pub fn quit(backend: &dyn RunningBackend, limit: Duration, pause: Duration) -> ExitCode {
    let deadline = Instant::now() + limit;
    let mut asked = false;
    loop {
        match backend.running() {
            Ok(true) => {}
            Ok(false) => {
                if asked {
                    tracing::info!("The backend stopped");
                } else {
                    tracing::info!("No backend runs on this data folder");
                }
                return ExitCode::SUCCESS;
            }
            Err(error) => {
                tracing::error!("Cannot see whether the backend runs: {error}");
                return ExitCode::FAILURE;
            }
        }
        if !asked {
            match backend.ask_to_quit() {
                Ok(true) => {
                    asked = true;
                    tracing::info!("Asked the backend to stop");
                }
                // it holds the lock but does not listen yet: asked again at the next look
                Ok(false) => {}
                Err(error) => {
                    tracing::error!("Cannot ask the backend to stop: {error}");
                    return ExitCode::FAILURE;
                }
            }
        }
        if Instant::now() >= deadline {
            tracing::error!("The backend still runs after {limit:?}");
            return ExitCode::FAILURE;
        }
        thread::sleep(pause);
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::fs;
    use std::future::Future;
    use std::io;
    use std::path::Path;
    use std::process::ExitCode;
    use std::thread;
    use std::time::{Duration, Instant};

    use d2r_app::testing::log_capture::captured;
    use d2r_test_tag::tag;
    use tracing::Level;

    use super::{LockedFolder, RunningBackend, connect, name_of, pipe_name, quit, until_asked};
    use crate::single_instance::lock;
    use tempfile::TempDir;

    #[tag(unit)]
    #[test]
    fn the_name_of_the_pipe_is_a_hash_of_the_canonical_path_of_the_folder() {
        // FNV-1a (64 bits) of the bytes of the path: stable from one build to the next
        assert_eq!(
            name_of(Path::new(r"\\?\C:\Users\someone\.d2r-save-manager")),
            r"\\.\pipe\d2r-save-manager-4d24643da7fe41b5"
        );
    }

    #[tag(unit)]
    #[test]
    fn a_folder_has_one_pipe_whatever_its_spelling_and_two_folders_have_two() {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(dir.path().join("one")).unwrap();
        fs::create_dir_all(dir.path().join("two")).unwrap();
        let one = pipe_name(&dir.path().join("one")).unwrap();

        assert_eq!(pipe_name(&dir.path().join("two/../one")).unwrap(), one);
        assert_ne!(pipe_name(&dir.path().join("two")).unwrap(), one);
    }

    #[tag(unit)]
    #[test]
    fn a_missing_folder_has_no_pipe() {
        let dir = TempDir::new().expect("temporary folder");
        assert!(pipe_name(&dir.path().join("missing")).is_err());
    }

    /// A backend whose answers are set by the test.
    #[derive(Default)]
    struct FakeBackend {
        /// It does not run at all.
        stopped: bool,
        /// Asks that find no pipe before one finds it.
        pipe_missing: usize,
        /// Looks that still see it running once asked; none: it never stops.
        stops_after: Option<usize>,
        /// Whether it runs cannot be seen.
        unseen: bool,
        /// It cannot be asked.
        deaf: bool,
        /// Asks so far, whether they found the pipe or not.
        asks: Cell<usize>,
        /// Looks since it was asked.
        looks_once_asked: Cell<usize>,
    }

    impl FakeBackend {
        fn asked(&self) -> bool {
            self.asks.get() > self.pipe_missing
        }
    }

    impl RunningBackend for FakeBackend {
        fn running(&self) -> io::Result<bool> {
            if self.unseen {
                return Err(io::Error::other("no lock file"));
            }
            if self.asked() {
                self.looks_once_asked.set(self.looks_once_asked.get() + 1);
            }
            let stopped = self
                .stops_after
                .is_some_and(|looks| self.looks_once_asked.get() > looks);
            Ok(!self.stopped && !stopped)
        }

        fn ask_to_quit(&self) -> io::Result<bool> {
            if self.deaf {
                return Err(io::Error::other("no pipe"));
            }
            self.asks.set(self.asks.get() + 1);
            Ok(self.asked())
        }
    }

    const LIMIT: Duration = Duration::from_secs(10);
    const PAUSE: Duration = Duration::from_millis(1);

    #[tag(unit)]
    #[test]
    fn no_backend_running_is_a_success_without_asking() {
        let backend = FakeBackend {
            stopped: true,
            ..FakeBackend::default()
        };
        let (code, logs) = captured(|| quit(&backend, LIMIT, PAUSE));
        assert_eq!(code, ExitCode::SUCCESS);
        assert_eq!(backend.asks.get(), 0);
        assert_eq!(
            logs,
            [(
                Level::INFO,
                "No backend runs on this data folder".to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_backend_is_asked_once_its_pipe_exists_then_awaited_until_it_stops() {
        let backend = FakeBackend {
            pipe_missing: 2,
            stops_after: Some(3),
            ..FakeBackend::default()
        };
        let (code, logs) = captured(|| quit(&backend, LIMIT, PAUSE));
        assert_eq!(code, ExitCode::SUCCESS);
        // asked again until its pipe existed, then no more
        assert_eq!(backend.asks.get(), 3);
        assert_eq!(backend.looks_once_asked.get(), 4);
        assert_eq!(
            logs,
            [
                (Level::INFO, "Asked the backend to stop".to_owned()),
                (Level::INFO, "The backend stopped".to_owned()),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_backend_still_running_after_the_limit_is_a_failure() {
        let backend = FakeBackend::default();
        let limit = Duration::from_millis(50);
        let start = Instant::now();
        let (code, logs) = captured(|| quit(&backend, limit, PAUSE));
        assert_eq!(code, ExitCode::FAILURE);
        assert!(start.elapsed() >= limit);
        assert_eq!(backend.asks.get(), 1);
        assert_eq!(
            logs,
            [
                (Level::INFO, "Asked the backend to stop".to_owned()),
                (Level::ERROR, "The backend still runs after 50ms".to_owned()),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_backend_whose_pipe_never_exists_is_a_failure_after_the_limit() {
        let backend = FakeBackend {
            pipe_missing: usize::MAX,
            ..FakeBackend::default()
        };
        let (code, logs) = captured(|| quit(&backend, Duration::from_millis(20), PAUSE));
        assert_eq!(code, ExitCode::FAILURE);
        assert!(backend.asks.get() > 1);
        assert_eq!(
            logs,
            [(Level::ERROR, "The backend still runs after 20ms".to_owned())]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_backend_that_cannot_be_seen_is_a_failure() {
        let backend = FakeBackend {
            unseen: true,
            ..FakeBackend::default()
        };
        let (code, logs) = captured(|| quit(&backend, LIMIT, PAUSE));
        assert_eq!(code, ExitCode::FAILURE);
        assert_eq!(
            logs,
            [(
                Level::ERROR,
                "Cannot see whether the backend runs: no lock file".to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_backend_that_cannot_be_asked_is_a_failure() {
        let backend = FakeBackend {
            deaf: true,
            ..FakeBackend::default()
        };
        let (code, logs) = captured(|| quit(&backend, LIMIT, PAUSE));
        assert_eq!(code, ExitCode::FAILURE);
        assert_eq!(
            logs,
            [(
                Level::ERROR,
                "Cannot ask the backend to stop: no pipe".to_owned()
            )]
        );
    }

    /// Runs `future` on a runtime of the current thread, with the events it logged.
    fn on_runtime<T>(future: impl Future<Output = T>) -> (T, Vec<(Level, String)>) {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        captured(|| runtime.block_on(future))
    }

    #[tag(unit)]
    #[test]
    fn quit_connecting_to_the_pipe_of_the_folder_completes_the_wait_of_its_backend() {
        let dir = TempDir::new().expect("temporary folder");
        let folder = LockedFolder(dir.path().to_path_buf());

        let (answers, logs) = on_runtime(async {
            // no backend listens yet
            let before = folder.ask_to_quit().unwrap();
            let waiting = until_asked(dir.path());
            let asked = folder.ask_to_quit().unwrap();
            let completed = tokio::time::timeout(Duration::from_secs(5), waiting).await;
            (before, asked, completed.is_ok())
        });

        assert_eq!(answers, (false, true, true));
        assert_eq!(
            logs,
            [(Level::INFO, "Stopping: asked by --quit".to_owned())]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_wait_never_completes_if_the_pipe_cannot_be_created() {
        let dir = TempDir::new().expect("temporary folder");

        let (completed, logs) = on_runtime(async {
            let _first = until_asked(dir.path());
            // only one pipe per folder: a second backend could not take the place of the first
            let second = until_asked(dir.path());
            tokio::time::timeout(Duration::from_millis(50), second)
                .await
                .is_ok()
        });

        assert!(!completed);
        assert_eq!(logs.len(), 1, "{logs:?}");
        assert_eq!(logs[0].0, Level::ERROR);
        assert!(
            logs[0].1.starts_with("Cannot listen for --quit: "),
            "{logs:?}"
        );
    }

    #[tag(unit)]
    #[test]
    fn the_backend_of_a_folder_runs_while_it_holds_the_lock() {
        let dir = TempDir::new().expect("temporary folder");
        let folder = LockedFolder(dir.path().join("data"));
        assert!(!folder.running().unwrap());

        let held = lock(&folder.0).unwrap();
        assert!(folder.running().unwrap());

        drop(held);
        assert!(!folder.running().unwrap());
    }

    #[tag(unit)]
    #[test]
    fn a_pipe_that_cannot_be_opened_is_an_error() {
        // a name the system refuses
        let error = connect("\\\\.\\pipe\\nul\0").unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput, "{error}");
    }

    #[tag(unit)]
    #[test]
    fn a_second_quit_waits_for_the_stop_already_asked_by_the_first() {
        let dir = TempDir::new().expect("temporary folder");
        let folder = LockedFolder(dir.path().to_path_buf());
        let held = lock(dir.path()).unwrap().unwrap();

        let (code, logs) = on_runtime(async {
            let _waiting = until_asked(dir.path());
            // the first --quit took the only instance of the pipe, until the backend stops
            assert!(folder.ask_to_quit().unwrap());
            let stopping = thread::spawn(move || {
                thread::sleep(Duration::from_millis(100));
                drop(held);
            });
            let code = quit(&folder, LIMIT, PAUSE);
            stopping.join().unwrap();
            code
        });

        assert_eq!(code, ExitCode::SUCCESS);
        assert_eq!(
            logs,
            [
                (Level::INFO, "Asked the backend to stop".to_owned()),
                (Level::INFO, "The backend stopped".to_owned()),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_missing_folder_cannot_be_asked() {
        let dir = TempDir::new().expect("temporary folder");
        let folder = LockedFolder(dir.path().join("missing"));
        assert!(folder.ask_to_quit().is_err());
    }
}
