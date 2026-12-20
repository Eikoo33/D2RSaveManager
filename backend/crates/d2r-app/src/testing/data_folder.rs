//! Hand-written data folder for the tests: the files it holds, or the file that cannot be read,
//! and a zip that writes the manifest and the paths of its files as text, so that a test reads
//! what was zipped.

use std::sync::{Arc, Mutex, MutexGuard};

use crate::data::data_folder::{DataFile, DataFileBytes, DataFolder, Manifest, UnreadableDataFile};

/// What the fake data folder holds.
#[derive(Default)]
struct State {
    files: Vec<DataFileBytes>,
    unreadable: Option<UnreadableDataFile>,
}

/// A data folder in memory; its clones share it.
#[derive(Clone, Default)]
pub struct FakeDataFolder(Arc<Mutex<State>>);

impl FakeDataFolder {
    /// The same folder, holding `file` with `bytes` after its other files.
    pub fn with_file(self, file: DataFile, bytes: &[u8]) -> Self {
        self.state().files.push(DataFileBytes {
            file,
            bytes: bytes.to_vec(),
        });
        self
    }

    /// The same folder, whose file at `path` cannot be read, for `reason`.
    pub fn unreadable(self, path: &str, reason: &str) -> Self {
        self.state().unreadable = Some(UnreadableDataFile {
            path: path.to_owned(),
            reason: reason.to_owned(),
        });
        self
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().expect("data folder")
    }
}

impl DataFolder for FakeDataFolder {
    fn exported_files(&self) -> Result<Vec<DataFileBytes>, UnreadableDataFile> {
        let state = self.state();
        match &state.unreadable {
            Some(unreadable) => Err(unreadable.clone()),
            None => Ok(state.files.clone()),
        }
    }

    /// `manifest <version> <date>` then the path of each file, one per line.
    fn zip(&self, manifest: &Manifest, files: &[DataFileBytes]) -> Vec<u8> {
        let mut lines = vec![format!(
            "manifest {} {}",
            manifest.application_version,
            manifest.exported_at.as_millis()
        )];
        lines.extend(files.iter().map(|file| file.file.path()));
        lines.join("\n").into_bytes()
    }
}
