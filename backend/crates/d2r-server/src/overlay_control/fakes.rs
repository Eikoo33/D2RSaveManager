//! Hand-written fake of the program of the overlay: no test ever starts the real one.

use std::io;
use std::os::windows::process::ExitStatusExt;
use std::path::Path;
use std::process::ExitStatus;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use super::{OverlayControl, OverlayProgram, StartedOverlay};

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
