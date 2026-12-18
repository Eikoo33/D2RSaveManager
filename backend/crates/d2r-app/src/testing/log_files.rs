//! Hand-written log files for the tests: their lines held in memory.

use crate::logs::log_files::LogFiles;

/// Log files held in memory: the lines of the current file, then of each rolled one, from the
/// most recent; none for a file beyond them.
#[derive(Clone, Default)]
pub struct FakeLogFiles(pub Vec<Vec<String>>);

impl FakeLogFiles {
    /// The files whose lines are `files`, the current one first.
    pub fn of(files: &[&[&str]]) -> Self {
        FakeLogFiles(
            files
                .iter()
                .map(|lines| lines.iter().map(|line| (*line).to_owned()).collect())
                .collect(),
        )
    }
}

impl LogFiles for FakeLogFiles {
    fn lines(&self, number: usize) -> Option<Vec<String>> {
        self.0.get(number).cloned()
    }
}
