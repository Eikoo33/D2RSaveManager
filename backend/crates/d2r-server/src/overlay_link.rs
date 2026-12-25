//! What the notification-area icon and the overlay above the game share: the lock that says
//! whether the overlay of a data folder runs, and the named pipe that carries the orders of the
//! icon. The icon writes one order per connection ([`send`]). The overlay reads them.
//!
//! The overlay depends on this crate, never the reverse. Nothing is logged here: each side logs
//! what it does with the answers.

use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use crate::quit;
use crate::single_instance::{self, InstanceLock};

/// Name of the lock file of the overlay, in the data folder.
const LOCK_FILE: &str = "d2r-overlay.lock";

/// Start of the names of the pipes of the overlays.
const PIPE_PREFIX: &str = r"\\.\pipe\d2r-overlay-";

/// An order of the menu of the notification-area icon to the overlay. The list is closed: the
/// overlay refuses anything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayOrder {
    /// Opens the settings of the overlay.
    OpenSettings,
    /// Stops the overlay.
    Stop,
}

impl TrayOrder {
    /// All the orders.
    pub const ALL: [TrayOrder; 2] = [TrayOrder::OpenSettings, TrayOrder::Stop];

    /// The whole message that carries this order on the pipe.
    pub fn message(self) -> &'static str {
        match self {
            TrayOrder::OpenSettings => "open-settings",
            TrayOrder::Stop => "stop",
        }
    }

    /// The order that `message` carries, none if it is not exactly the message of an order.
    pub fn of_message(message: &[u8]) -> Option<TrayOrder> {
        TrayOrder::ALL
            .into_iter()
            .find(|order| order.message().as_bytes() == message)
    }
}

/// The lock that the overlay of `data_dir` holds for as long as it runs, or none if another
/// overlay already holds it. The folder is created if missing.
pub fn lock(data_dir: &Path) -> io::Result<Option<InstanceLock>> {
    single_instance::lock_file(data_dir, LOCK_FILE)
}

/// Whether an overlay runs on `data_dir`; nothing is started nor created.
pub fn running(data_dir: &Path) -> io::Result<bool> {
    single_instance::held_file(data_dir, LOCK_FILE)
}

/// The name of the pipe that the overlay of `data_dir` listens on, which must exist: the same for
/// every spelling of the folder, and never the pipe of `--quit`.
pub fn pipe_name(data_dir: &Path) -> io::Result<String> {
    let canonical = fs::canonicalize(data_dir)?;
    Ok(format!("{PIPE_PREFIX}{}", quit::hash_of(&canonical)))
}

/// What became of an order sent to the overlay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    /// The overlay listens, and the whole order is in its pipe.
    Received,
    /// No overlay runs on the data folder.
    NotRunning,
}

/// Longest wait for an overlay that runs but cannot take an order yet: it is starting, or it
/// reads another order.
const LIMIT: Duration = Duration::from_secs(2);

/// Pause between two tries.
const PAUSE: Duration = Duration::from_millis(10);

/// Sends `order` to the overlay of `data_dir`. It never starts the overlay. It waits at most
/// 2 s for an overlay that runs but does not listen, then fails.
pub fn send(data_dir: &Path, order: TrayOrder) -> io::Result<Delivery> {
    send_within(LIMIT, data_dir, order)
}

/// [`send`], with the longest wait `limit`.
fn send_within(limit: Duration, data_dir: &Path, order: TrayOrder) -> io::Result<Delivery> {
    let deadline = Instant::now() + limit;
    while running(data_dir)? {
        match write(&pipe_name(data_dir)?, order) {
            Ok(()) => return Ok(Delivery::Received),
            Err(error) if !not_yet(&error) || Instant::now() >= deadline => return Err(error),
            Err(_) => thread::sleep(PAUSE),
        }
    }
    Ok(Delivery::NotRunning)
}

/// Whether `error` only says that the overlay cannot take an order yet: its pipe does not exist,
/// or another order has just taken it.
fn not_yet(error: &io::Error) -> bool {
    error.kind() == ErrorKind::NotFound || error.raw_os_error() == Some(quit::ERROR_PIPE_BUSY)
}

/// Writes the message of `order` in the pipe `name`, with the write access that only its owner
/// (the same user) and the administrators have.
fn write(name: &str, order: TrayOrder) -> io::Result<()> {
    File::options()
        .write(true)
        .open(name)?
        .write_all(order.message().as_bytes())
}

#[cfg(test)]
mod tests {
    use std::future::Future;
    use std::io;
    use std::path::Path;
    use std::sync::mpsc;
    use std::thread;
    use std::time::{Duration, Instant};

    use d2r_app::testing::bounded_wait::received;
    use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};

    use super::{Delivery, LIMIT, TrayOrder, lock, pipe_name, running, send, send_within};
    use crate::quit::ERROR_PIPE_BUSY;
    use crate::{quit, single_instance};
    use tempfile::TempDir;

    #[test]
    fn the_overlay_of_a_folder_runs_while_it_holds_its_lock_whatever_the_backend() {
        let dir = TempDir::new().expect("temporary folder");
        let _backend = single_instance::lock(dir.path()).unwrap().unwrap();
        assert!(!running(dir.path()).unwrap());

        let overlay = lock(dir.path()).unwrap();
        assert!(overlay.is_some());
        assert!(running(dir.path()).unwrap());
        // a second overlay is refused
        assert!(lock(dir.path()).unwrap().is_none());

        drop(overlay);
        assert!(!running(dir.path()).unwrap());
    }

    #[test]
    fn the_pipe_of_the_overlay_has_the_hash_of_the_pipe_of_quit_under_its_own_prefix() {
        let dir = TempDir::new().expect("temporary folder");
        let of_quit = quit::pipe_name(dir.path()).unwrap();
        let hash = of_quit.strip_prefix(r"\\.\pipe\d2r-save-manager-").unwrap();

        assert_eq!(
            pipe_name(dir.path()).unwrap(),
            format!(r"\\.\pipe\d2r-overlay-{hash}")
        );
        assert!(pipe_name(&dir.path().join("missing")).is_err());
    }

    #[test]
    fn a_message_is_exactly_that_of_an_order_of_the_closed_list() {
        for (message, order) in [
            (&b"open-settings"[..], Some(TrayOrder::OpenSettings)),
            (b"stop", Some(TrayOrder::Stop)),
            (b"", None),
            (b"Stop", None),
            (b"stop\n", None),
            (b"stopstop", None),
            (b"st\xffp", None),
        ] {
            assert_eq!(TrayOrder::of_message(message), order, "{message:?}");
        }
        for order in TrayOrder::ALL {
            assert_eq!(
                TrayOrder::of_message(order.message().as_bytes()),
                Some(order)
            );
        }
    }

    #[test]
    fn an_order_without_an_overlay_is_not_delivered_and_creates_nothing() {
        let dir = TempDir::new().expect("temporary folder");
        let data_dir = dir.path().join("data");

        assert_eq!(
            send(&data_dir, TrayOrder::Stop).unwrap(),
            Delivery::NotRunning
        );
        assert!(!data_dir.exists());
    }

    /// Runs `future` on a runtime of the current thread.
    fn on_runtime<T>(future: impl Future<Output = T>) -> T {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(future)
    }

    /// The pipe that the overlay of `data_dir` listens on.
    fn listening(data_dir: &Path) -> NamedPipeServer {
        ServerOptions::new()
            .create(pipe_name(data_dir).unwrap())
            .unwrap()
    }

    /// What the next client of `pipe` writes, until it closes.
    async fn written(pipe: &NamedPipeServer) -> Vec<u8> {
        pipe.connect().await.unwrap();
        let mut message = vec![];
        loop {
            pipe.readable().await.unwrap();
            let mut part = [0; 64];
            match pipe.try_read(&mut part) {
                Ok(0) => return message,
                Ok(read) => message.extend_from_slice(&part[..read]),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
                Err(error) => {
                    assert_eq!(error.kind(), io::ErrorKind::BrokenPipe, "{error}");
                    return message;
                }
            }
        }
    }

    #[test]
    fn an_order_is_written_whole_in_the_pipe_of_the_overlay() {
        let dir = TempDir::new().expect("temporary folder");
        let _overlay = lock(dir.path()).unwrap().unwrap();
        for order in TrayOrder::ALL {
            let message = on_runtime(async {
                let pipe = listening(dir.path());
                assert_eq!(send(dir.path(), order).unwrap(), Delivery::Received);
                tokio::time::timeout(Duration::from_secs(5), written(&pipe))
                    .await
                    .expect("a client of the pipe")
            });
            assert_eq!(message, order.message().as_bytes());
        }
    }

    /// The answer of [`send_within`] for an order: one that never comes fails the test.
    fn answer_within(limit: Duration, data_dir: &Path) -> io::Result<Delivery> {
        let (answer, answers) = mpsc::channel();
        let data_dir = data_dir.to_path_buf();
        thread::spawn(move || answer.send(send_within(limit, &data_dir, TrayOrder::Stop)));
        received(&answers, "the answer")
    }

    #[test]
    fn an_order_waits_for_an_overlay_that_starts() {
        let dir = TempDir::new().expect("temporary folder");
        let _overlay = lock(dir.path()).unwrap().unwrap();
        let data_dir = dir.path().to_path_buf();
        let sent = thread::spawn(move || send(&data_dir, TrayOrder::Stop));
        thread::sleep(Duration::from_millis(100));

        let message = on_runtime(async {
            let pipe = listening(dir.path());
            tokio::time::timeout(Duration::from_secs(5), written(&pipe))
                .await
                .expect("a client of the pipe")
        });

        assert_eq!(sent.join().unwrap().unwrap(), Delivery::Received);
        assert_eq!(message, b"stop");
    }

    #[test]
    fn an_overlay_that_never_listens_or_stays_busy_is_a_failure_after_the_limit() {
        let dir = TempDir::new().expect("temporary folder");
        let _overlay = lock(dir.path()).unwrap().unwrap();
        let limit = Duration::from_millis(50);
        let refused = |reason: i32| {
            let start = Instant::now();
            let error = answer_within(limit, dir.path()).unwrap_err();
            assert_eq!(error.raw_os_error(), Some(reason), "{error}");
            assert!(start.elapsed() >= limit, "{error}");
        };

        const FILE_NOT_FOUND: i32 = 2;
        refused(FILE_NOT_FOUND);
        on_runtime(async {
            let _pipe = listening(dir.path());
            // the only instance of the pipe is taken by a first order that nobody reads
            assert_eq!(
                send(dir.path(), TrayOrder::Stop).unwrap(),
                Delivery::Received
            );
            refused(ERROR_PIPE_BUSY);
        });
    }

    #[test]
    fn a_pipe_that_refuses_to_be_written_is_a_failure_at_once() {
        let dir = TempDir::new().expect("temporary folder");
        let _overlay = lock(dir.path()).unwrap().unwrap();
        on_runtime(async {
            let _read_only = ServerOptions::new()
                .access_inbound(false)
                .create(pipe_name(dir.path()).unwrap())
                .unwrap();
            let start = Instant::now();
            let error = answer_within(LIMIT, dir.path()).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::PermissionDenied, "{error}");
            assert!(start.elapsed() < Duration::from_secs(1));
        });
    }

    #[test]
    fn an_overlay_that_stops_while_an_order_waits_no_longer_runs() {
        let dir = TempDir::new().expect("temporary folder");
        let overlay = lock(dir.path()).unwrap().unwrap();
        let stopping = thread::spawn(move || {
            thread::sleep(Duration::from_millis(100));
            drop(overlay);
        });

        assert_eq!(
            send(dir.path(), TrayOrder::Stop).unwrap(),
            Delivery::NotRunning
        );
        stopping.join().unwrap();
    }
}
