//! Hand-written fakes of the program of the overlay, which no test ever starts for real, and of the
//! time.

use std::io;
use std::os::windows::process::ExitStatusExt;
use std::path::Path;
use std::process::ExitStatus;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::{OverlayControl, OverlayProgram, StartedOverlay, Time};

/// The program of the overlay: its starts recorded, its end decided by the test.
#[derive(Default)]
pub(crate) struct FakeProgram {
    /// The program is not installed.
    pub absent: bool,
    /// The program cannot be started.
    pub missing: bool,
    /// The arguments of each start.
    pub starts: Mutex<Vec<Vec<String>>>,
    /// The exit code of the overlay started last, none while it runs.
    pub ended: Arc<Mutex<Option<u32>>>,
    /// The number of ends by force.
    pub forced: Arc<AtomicUsize>,
}

impl FakeProgram {
    /// The number of starts.
    pub(crate) fn started(&self) -> usize {
        self.starts.lock().unwrap().len()
    }

    /// The number of ends by force.
    pub(crate) fn forced(&self) -> usize {
        self.forced.load(Ordering::SeqCst)
    }

    /// The overlay started last ends with `code`.
    pub(crate) fn end(&self, code: u32) {
        *self.ended.lock().unwrap() = Some(code);
    }
}

impl OverlayProgram for FakeProgram {
    fn installed(&self) -> bool {
        !self.absent
    }

    fn start(&self, args: &[String]) -> io::Result<Box<dyn StartedOverlay>> {
        if self.missing {
            return Err(io::Error::other("no such program"));
        }
        self.starts.lock().unwrap().push(args.to_vec());
        *self.ended.lock().unwrap() = None;
        Ok(Box::new(FakeStarted {
            ended: Arc::clone(&self.ended),
            forced: Arc::clone(&self.forced),
        }))
    }
}

/// The overlay started by [`FakeProgram`].
struct FakeStarted {
    ended: Arc<Mutex<Option<u32>>>,
    forced: Arc<AtomicUsize>,
}

impl StartedOverlay for FakeStarted {
    fn ended(&mut self) -> Option<ExitStatus> {
        self.ended.lock().unwrap().map(ExitStatus::from_raw)
    }

    /// The process ends later, when the test decides it: Windows takes a moment too.
    fn end_by_force(&mut self) {
        self.forced.fetch_add(1, Ordering::SeqCst);
    }
}

/// A time that only passes during the pauses, which never really wait.
pub(crate) struct FakeTime {
    start: Instant,
    passed: Mutex<Duration>,
    /// What happens at the end of each pause, given the time passed since the start.
    after_pause: Box<dyn Fn(Duration) + Send + Sync>,
}

impl FakeTime {
    pub(crate) fn new(after_pause: impl Fn(Duration) + Send + Sync + 'static) -> FakeTime {
        FakeTime {
            start: Instant::now(),
            passed: Mutex::default(),
            after_pause: Box::new(after_pause),
        }
    }

    /// The time passed since the start.
    pub(crate) fn passed(&self) -> Duration {
        *self.passed.lock().unwrap()
    }
}

impl Time for FakeTime {
    fn now(&self) -> Instant {
        self.start + self.passed()
    }

    /// A wait without end is a failure of the test, not a test that never ends.
    fn pause(&self, pause: Duration) {
        let passed = self.passed() + pause;
        *self.passed.lock().unwrap() = passed;
        assert!(passed < Duration::from_secs(60), "a wait without end");
        (self.after_pause)(passed);
    }
}

/// The control of the overlay `program` on the data folder `data_dir`, for a backend listening
/// on `listening`.
pub(crate) fn control(
    program: &Arc<FakeProgram>,
    listening: &str,
    data_dir: &Path,
) -> OverlayControl {
    OverlayControl::new(
        program.clone(),
        listening.parse().unwrap(),
        &data_dir.join("settings.json"),
        data_dir,
    )
}
