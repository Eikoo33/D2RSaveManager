//! Hand-written data folder for the tests: the files it holds, or the file that cannot be read,
//! a zip that writes the manifest and the paths of its files as text, so that a test reads
//! what was zipped, and for an import, a zip written as text, its entries separated by control characters, a manifest
//! written as text, the checks the test chose and the writes, kept; its dated collections and
//! its trophies are those of a fake store of the dated collections.

use std::io;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};

use d2r_core::game_mode::GameMode;

use crate::collection::dated_store::{DatedCollectionStore, LoadedDatedCollection};
use crate::collection::trophy::Trophy;
use crate::data::data_folder::{
    CheckedContent, DataFile, DataFileBytes, DataFolder, ExportedFiles, Manifest,
    UnreadableDataFile, ZipEntry,
};
use crate::testing::dated_collection_store::FakeDatedCollectionStore;
use crate::time::timestamp::Timestamp;

/// Before each entry of a fake zip.
const RECORD: char = '\u{1e}';

/// Between the name and the text of an entry of a fake zip.
const UNIT: char = '\u{1f}';

/// What runs after each write, given the file written and its bytes.
type WriteHook = Box<dyn Fn(&DataFile, &[u8]) + Send>;

/// What the fake data folder holds.
#[derive(Default)]
struct State {
    files: Vec<DataFileBytes>,
    unreadable: Option<UnreadableDataFile>,
    unreadable_logs: Vec<UnreadableDataFile>,
    /// The content a check finds in some bytes, `Other` for the bytes not listed.
    checks: Vec<(Vec<u8>, Result<CheckedContent, String>)>,
    /// The path whose write fails, and why.
    failing_write: Option<(String, String)>,
    written: Vec<(String, Vec<u8>)>,
    after_write: Option<WriteHook>,
    /// Where the trophies are read and written.
    dated: FakeDatedCollectionStore,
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

    /// The same folder, whose log of the overlay `log` cannot be read, for `reason`.
    pub fn unreadable_log(self, log: DataFile, reason: &str) -> Self {
        self.state().unreadable_logs.push(UnreadableDataFile {
            path: log.path(),
            reason: reason.to_owned(),
        });
        self
    }

    /// The same folder, whose check of `bytes` finds `checked`.
    pub fn checking(self, bytes: &[u8], checked: Result<CheckedContent, String>) -> Self {
        self.state().checks.push((bytes.to_vec(), checked));
        self
    }

    /// The same folder, whose write of the file at `path` fails, for `reason`.
    pub fn failing_write(self, path: &str, reason: &str) -> Self {
        self.state().failing_write = Some((path.to_owned(), reason.to_owned()));
        self
    }

    /// The same folder, running `hook` after each write that succeeded.
    pub fn after_write(self, hook: impl Fn(&DataFile, &[u8]) + Send + 'static) -> Self {
        self.state().after_write = Some(Box::new(hook));
        self
    }

    /// The same folder, whose trophies are those of `dated`.
    pub fn with_dated_store(self, dated: &FakeDatedCollectionStore) -> Self {
        self.state().dated = dated.clone();
        self
    }

    /// The paths written, with their bytes, in order.
    pub fn written(&self) -> Vec<(String, Vec<u8>)> {
        self.state().written.clone()
    }

    /// A zip of the entries `entries` (name, text), as [`DataFolder::unzip`] reads it back.
    pub fn zip_of(entries: &[(&str, &str)]) -> Vec<u8> {
        let entries = entries
            .iter()
            .map(|(name, text)| format!("{RECORD}{name}{UNIT}{text}"));
        format!("zip{}", entries.collect::<String>()).into_bytes()
    }

    /// The bytes of the manifest of `version` written at `exported_at`, as
    /// [`DataFolder::read_manifest`] reads them back.
    pub fn manifest_of(version: &str, exported_at: Timestamp) -> String {
        format!("manifest {version} {}", exported_at.as_millis())
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().expect("data folder")
    }
}

impl DataFolder for FakeDataFolder {
    fn exported_files(&self) -> Result<ExportedFiles, UnreadableDataFile> {
        let state = self.state();
        match &state.unreadable {
            Some(unreadable) => Err(unreadable.clone()),
            None => Ok(ExportedFiles {
                files: state.files.clone(),
                unreadable_logs: state.unreadable_logs.clone(),
            }),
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

    /// The entries of a zip of [`FakeDataFolder::zip_of`].
    fn unzip(&self, zip: &[u8]) -> Result<Vec<ZipEntry>, String> {
        let text = String::from_utf8_lossy(zip);
        let entries = text
            .strip_prefix("zip")
            .ok_or_else(|| "invalid Zip archive".to_owned())?;
        Ok(entries
            .split(RECORD)
            .skip(1)
            .map(|entry| {
                let (name, text) = entry.split_once(UNIT).expect("a name and a text");
                ZipEntry {
                    name: name.to_owned(),
                    bytes: text.as_bytes().to_vec(),
                }
            })
            .collect())
    }

    /// The manifest of [`FakeDataFolder::manifest_of`]; any other text is the reason of its
    /// refusal.
    fn read_manifest(&self, bytes: &[u8]) -> Result<Manifest, String> {
        let text = String::from_utf8_lossy(bytes);
        match text.split(' ').collect::<Vec<_>>()[..] {
            ["manifest", version, millis] => Ok(Manifest {
                application_version: version.to_owned(),
                exported_at: Timestamp::from_millis(millis.parse().expect("milliseconds")),
            }),
            _ => Err(text.into_owned()),
        }
    }

    fn check(&self, _: &DataFile, bytes: &[u8]) -> Result<CheckedContent, String> {
        let state = self.state();
        let checked = state.checks.iter().find(|(checked, _)| checked == bytes);
        checked.map_or(Ok(CheckedContent::Other), |(_, checked)| checked.clone())
    }

    fn exists(&self, file: &DataFile) -> bool {
        self.state().files.iter().any(|held| held.file == *file)
    }

    fn write(&self, file: &DataFile, bytes: &[u8]) -> io::Result<()> {
        let mut state = self.state();
        let path = file.path();
        if let Some((_, reason)) = state.failing_write.as_ref().filter(|(p, _)| *p == path) {
            return Err(io::Error::other(reason.clone()));
        }
        state.written.push((path, bytes.to_vec()));
        if let Some(hook) = &state.after_write {
            hook(file, bytes);
        }
        Ok(())
    }

    fn trophies(&self, mode: GameMode) -> Result<Vec<Trophy>, String> {
        self.state().dated.trophies(mode)
    }

    fn write_trophies(&self, mode: GameMode, trophies: &[Trophy]) -> io::Result<()> {
        self.state().dated.save_trophies(mode, trophies)
    }

    fn dated(&self, mode: GameMode) -> LoadedDatedCollection {
        self.state().dated.load_dated(mode)
    }

    fn set_aside_dated(&self, mode: GameMode, to: &Path) -> io::Result<bool> {
        let dated = self.state().dated.clone();
        dated.set_aside_dated(mode, to)
    }

    fn delete_dated(&self, mode: GameMode) -> io::Result<bool> {
        let dated = self.state().dated.clone();
        dated.delete_dated(mode)
    }
}
