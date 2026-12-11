//! Hand-written writer of an export format for the tests: it keeps the tables it receives and
//! answers configured bytes, or a failure.

use std::sync::{Arc, Mutex, MutexGuard};

use crate::export::table::{ExportTable, ExportWriteError, TableWriter};

/// State shared by the clones of a writer.
struct State {
    answer: Result<Vec<u8>, ExportWriteError>,
    received: Vec<Vec<ExportTable>>,
}

/// Writer whose every write answers the same bytes, or the same failure; its clones share
/// what it received.
#[derive(Clone)]
pub struct FakeTableWriter(Arc<Mutex<State>>);

impl FakeTableWriter {
    fn answering(answer: Result<Vec<u8>, ExportWriteError>) -> Self {
        FakeTableWriter(Arc::new(Mutex::new(State {
            answer,
            received: Vec::new(),
        })))
    }

    /// A writer whose files are `bytes`.
    pub fn returning(bytes: &[u8]) -> Self {
        Self::answering(Ok(bytes.to_vec()))
    }

    /// A writer that fails for `reason`.
    pub fn failing(reason: &str) -> Self {
        Self::answering(Err(ExportWriteError {
            reason: reason.to_owned(),
        }))
    }

    /// The tables of each write, in order.
    pub fn received(&self) -> Vec<Vec<ExportTable>> {
        self.state().received.clone()
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().expect("state")
    }
}

impl TableWriter for FakeTableWriter {
    fn write(&self, tables: &[ExportTable]) -> Result<Vec<u8>, ExportWriteError> {
        let mut state = self.state();
        state.received.push(tables.to_vec());
        state.answer.clone()
    }
}
