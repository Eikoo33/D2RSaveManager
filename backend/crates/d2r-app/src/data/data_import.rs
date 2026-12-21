//! The import of a zip of an export of the data: its check, whole, before anything is written;
//! its inspection, compared with the data folder; then the write of its files, each replacing
//! the one of the data folder, except the trophies of a game mode, added to those in place.
//! The import never deletes a file, and makes no copy of the files it replaces: a file the
//! zip does not hold is kept, the dated collection of a mode included. The locks and the reload of what the application keeps in memory are the
//! facade's (see [`crate::facade`]).

use std::collections::HashSet;

use d2r_core::collection_catalogue::Catalogue;
use d2r_core::game_mode::GameMode;
use d2r_core::save_files::base_name;
use thiserror::Error;

use crate::backup::recorded_backups::ExclusiveWork;
use crate::collection::collection_store::{CollectionStore, LoadedCollection};
use crate::collection::mode_collection::Collection;
use crate::collection::trophy::Trophy;
use crate::data::data_folder::{CheckedContent, DataFile, DataFolder, Manifest};
use crate::models::collection::CollectionState;
use crate::models::data::{
    CurrentCollection, DataImportInspection, DataImportResult, HistoryKind, ImportedCollection,
    ImportedFavouriteList, ImportedHistory,
};

/// The name of the manifest at the root of the zip of an export.
const MANIFEST: &str = "manifest.json";

/// Why an import is refused or failed. Its `Display` is an English text for the logs.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum DataImportError {
    /// The zip is not an export of the data: not a zip, no manifest, a manifest of another
    /// format or version, or an entry that is no file of the data folder.
    #[error("not an export of the data: {reason}")]
    NotAnExport {
        /// Why.
        reason: String,
    },
    /// A file of the zip is refused by the reader of its kind.
    #[error("the file {path} cannot be read: {reason}")]
    UnreadableFile {
        /// Its path in the zip.
        path: String,
        /// Why its reader refuses it.
        reason: String,
    },
    /// A file could not be written; the files before it were.
    #[error("the file {path} cannot be written: {reason}")]
    WriteFailed {
        /// Its path in the data folder.
        path: String,
        /// Why.
        reason: String,
        /// The paths of the files written before it, in order.
        written: Vec<String>,
    },
    /// Another import is running.
    #[error("another import of the data is running")]
    ImportRunning,
    /// A backup of the saves is running.
    #[error("a backup is running")]
    BackupRunning,
    /// A backup is being deleted.
    #[error("a backup deletion is running")]
    BackupDeletionRunning,
    /// A copy of a collection is being restored.
    #[error("a restore of the collection is running")]
    CollectionRestoreRunning,
}

/// A file of a zip, checked by the reader of its kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckedFile {
    /// The file of the data folder it replaces.
    pub file: DataFile,
    /// Its bytes, written as they are.
    pub bytes: Vec<u8>,
    /// What it holds.
    pub content: CheckedContent,
}

/// A zip of an export, checked whole: its manifest and its files, in its order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckedImport {
    /// Its manifest.
    pub manifest: Manifest,
    /// Its files, in the order of the zip.
    pub files: Vec<CheckedFile>,
}

impl CheckedImport {
    /// Whether the zip holds `file`.
    pub fn holds(&self, file: &DataFile) -> bool {
        self.files.iter().any(|checked| checked.file == *file)
    }

    /// The game modes whose collection the zip holds.
    pub fn collection_modes(&self) -> impl Iterator<Item = GameMode> + '_ {
        self.collections().map(|(mode, _)| mode)
    }

    /// The game modes whose dated collection the zip holds.
    pub fn dated_modes(&self) -> impl Iterator<Item = GameMode> + '_ {
        self.files.iter().filter_map(|checked| match checked.file {
            DataFile::DatedCollection(mode) => Some(mode),
            _ => None,
        })
    }

    /// The collections of the zip, each with its game mode, in its order.
    fn collections(&self) -> impl Iterator<Item = (GameMode, &Collection)> {
        self.files
            .iter()
            .filter_map(|checked| match (&checked.file, &checked.content) {
                (DataFile::Collection(mode), CheckedContent::Collection(collection)) => {
                    Some((*mode, collection))
                }
                _ => None,
            })
    }

    /// Number of files of the zip that `kind` keeps.
    fn count(&self, kind: impl Fn(&DataFile) -> bool) -> usize {
        self.files
            .iter()
            .filter(|checked| kind(&checked.file))
            .count()
    }
}

/// The import of the data, over the data folder and the store of the collections.
pub struct DataImport<'a> {
    /// The data folder.
    pub folder: &'a dyn DataFolder,
    /// The collections of the data folder, read to compare and to log what is replaced.
    pub collections: &'a dyn CollectionStore,
}

impl DataImport<'_> {
    /// The zip `zip` checked whole, nothing written: the zip, its manifest, the path of each
    /// entry and each file by the reader of its kind. A refusal is logged.
    pub fn check(&self, zip: &[u8]) -> Result<CheckedImport, DataImportError> {
        self.checked(zip).map_err(refused)
    }

    /// See [`DataImport::check`], without the log.
    fn checked(&self, zip: &[u8]) -> Result<CheckedImport, DataImportError> {
        let not_an_export = |reason: String| DataImportError::NotAnExport { reason };
        let mut entries = self.folder.unzip(zip).map_err(not_an_export)?.into_iter();
        let manifest = entries
            .next()
            .filter(|entry| entry.name == MANIFEST)
            .ok_or_else(|| not_an_export(format!("the zip holds no {MANIFEST}")))?;
        let manifest = self
            .folder
            .read_manifest(&manifest.bytes)
            .map_err(not_an_export)?;
        let mut paths = HashSet::from([MANIFEST.to_owned()]);
        let mut files = Vec::new();
        for entry in entries {
            if !paths.insert(entry.name.clone()) {
                return Err(not_an_export(format!("{} is twice in the zip", entry.name)));
            }
            let file = DataFile::parse(&entry.name).ok_or_else(|| {
                not_an_export(format!("{} is no file of the data folder", entry.name))
            })?;
            let content = self.folder.check(&file, &entry.bytes).map_err(|reason| {
                DataImportError::UnreadableFile {
                    path: entry.name.clone(),
                    reason,
                }
            })?;
            files.push(CheckedFile {
                file,
                bytes: entry.bytes,
                content,
            });
        }
        Ok(CheckedImport { manifest, files })
    }

    /// What the zip `zip` holds, compared with the data folder; nothing is written. Logged.
    pub fn inspect(&self, zip: &[u8]) -> Result<DataImportInspection, DataImportError> {
        let import = self.check(zip)?;
        let favourite_lists = import
            .files
            .iter()
            .filter_map(|checked| match &checked.file {
                DataFile::FavouriteList { mode, file } => Some(ImportedFavouriteList {
                    mode: *mode,
                    name: base_name(file).to_owned(),
                    exists: self.folder.exists(&checked.file),
                }),
                _ => None,
            });
        let histories = import.files.iter().filter_map(|checked| {
            let history = match checked.file {
                DataFile::ScanHistory => HistoryKind::Scans,
                DataFile::BackupHistory => HistoryKind::Backups,
                _ => return None,
            };
            let exists = self.folder.exists(&checked.file);
            Some(ImportedHistory { history, exists })
        });
        let inspection = DataImportInspection {
            exported_at: import.manifest.exported_at,
            application_version: import.manifest.application_version.clone(),
            settings: import.holds(&DataFile::Settings),
            collections: import
                .collections()
                .map(|(mode, collection)| ImportedCollection {
                    mode,
                    started_at: collection.started_at(),
                    found: found(collection, mode),
                    current: self.current(mode),
                })
                .collect(),
            favourite_lists: favourite_lists.collect(),
            histories: histories.collect(),
        };
        tracing::info!(
            "Data import inspected: {} files, exported by version {}",
            import.files.len(),
            import.manifest.application_version
        );
        Ok(inspection)
    }

    /// The collection of `mode` in the data folder.
    fn current(&self, mode: GameMode) -> CurrentCollection {
        match self.collections.load(mode) {
            LoadedCollection::Started(collection) => CurrentCollection {
                state: CollectionState::Started,
                started_at: Some(collection.started_at()),
                found: Some(found(&collection, mode)),
            },
            LoadedCollection::NotStarted => CurrentCollection {
                state: CollectionState::NotStarted,
                started_at: None,
                found: None,
            },
            LoadedCollection::Unreadable { .. } => CurrentCollection {
                state: CollectionState::Unreadable,
                started_at: None,
                found: None,
            },
        }
    }

    /// Writes the files of `import`, in its order, each replacing the one of the data folder,
    /// except the trophies: those of the zip are added to those in place (see
    /// `added_trophies`). Stops at the first file that cannot be written, and before any
    /// write when trophies in place cannot be read. Logged, with each collection replaced and
    /// its finds before and after, each dated collection replaced and each mode whose
    /// trophies are merged.
    pub fn write(&self, import: &CheckedImport) -> Result<DataImportResult, DataImportError> {
        let stopped = |path: String, reason: String, written: Vec<String>| {
            tracing::error!(
                "The data import stopped: the file {path} cannot be written: {reason}; files \
                 written before: {}",
                written.join(", ")
            );
            DataImportError::WriteFailed {
                path,
                reason,
                written,
            }
        };
        // read before anything is written
        let replaced: Vec<_> = import
            .collections()
            .map(|(mode, after)| (mode, self.current(mode), found(after, mode)))
            .collect();
        let mut merged = Vec::new();
        for checked in &import.files {
            if let (DataFile::Trophies(mode), CheckedContent::Trophies(imported)) =
                (&checked.file, &checked.content)
            {
                let kept = self.folder.trophies(*mode).map_err(|reason| {
                    let reason = format!("the trophies in place cannot be read: {reason}");
                    stopped(checked.file.path(), reason, Vec::new())
                })?;
                merged.push((*mode, kept.len(), added_trophies(kept, imported)));
            }
        }
        let mut written = Vec::new();
        for checked in &import.files {
            let path = checked.file.path();
            let trophies = merged
                .iter()
                .find(|(mode, ..)| checked.file == DataFile::Trophies(*mode));
            let done = match trophies {
                Some((mode, _, trophies)) => self.folder.write_trophies(*mode, trophies),
                None => self.folder.write(&checked.file, &checked.bytes),
            };
            if let Err(error) = done {
                return Err(stopped(path, error.to_string(), written));
            }
            written.push(path);
        }
        for (mode, before, after) in &replaced {
            tracing::info!(
                "Collection of {mode} replaced by the import: {} before, {after} finds after",
                finds_before(before)
            );
        }
        for checked in &import.files {
            if let DataFile::DatedCollection(mode) = checked.file {
                tracing::info!("Dated collection of {mode} replaced by the import");
            }
        }
        for (mode, before, after) in &merged {
            tracing::info!(
                "Trophies of {mode} merged by the import: {before} before, {} after",
                after.len()
            );
        }
        let result = DataImportResult {
            settings: import.holds(&DataFile::Settings),
            collections: replaced.len(),
            favourite_lists: import.count(|file| matches!(file, DataFile::FavouriteList { .. })),
            histories: import
                .count(|file| matches!(file, DataFile::ScanHistory | DataFile::BackupHistory)),
        };
        tracing::info!(
            "Data imported: {} files (settings: {}, collections: {}, favourite lists: {}, \
             histories: {})",
            written.len(),
            if result.settings { "yes" } else { "no" },
            result.collections,
            result.favourite_lists,
            result.histories
        );
        Ok(result)
    }
}

/// The trophies `kept` in place, with those of `imported` added, sorted by start date: a
/// trophy of `imported` whose start date is that of a trophy kept is not added, so that none
/// is doubled and none kept is lost.
fn added_trophies(mut kept: Vec<Trophy>, imported: &[Trophy]) -> Vec<Trophy> {
    for trophy in imported {
        if !kept
            .iter()
            .any(|held| held.started_at() == trophy.started_at())
        {
            kept.push(trophy.clone());
        }
    }
    kept.sort_by_key(Trophy::started_at);
    kept
}

/// Number of finds of `collection` among the entries of the catalogue of `mode`, as the
/// Collection tab counts them.
fn found(collection: &Collection, mode: GameMode) -> usize {
    let catalogue = Catalogue::game(mode.game_kind);
    collection
        .finds()
        .filter(|(key, _)| catalogue.entry(key).is_some())
        .count()
}

/// The finds of the collection `before` an import, for the logs.
fn finds_before(before: &CurrentCollection) -> String {
    match (before.state, before.found) {
        (CollectionState::Started, Some(found)) => format!("{found} finds"),
        (CollectionState::Unreadable, _) => "unreadable".to_owned(),
        _ => "not started".to_owned(),
    }
}

/// `error`, logged as a refusal of the import.
pub fn refused(error: DataImportError) -> DataImportError {
    tracing::info!("The data import is refused: {error}");
    error
}

/// The refusal of the writes of an import while a backup (`None`) or a work (`running`) runs,
/// logged with what runs. Another import is refused before (`ImportRunning`).
pub fn refused_while_running(running: Option<ExclusiveWork>) -> DataImportError {
    refused(match running {
        Some(ExclusiveWork::CollectionRestore) => DataImportError::CollectionRestoreRunning,
        Some(ExclusiveWork::BackupDeletion) => DataImportError::BackupDeletionRunning,
        _ => DataImportError::BackupRunning,
    })
}

#[cfg(test)]
mod tests {
    use d2r_core::game_mode::GameKind::{Expansion, Warlock};
    use d2r_core::game_mode::GameMode;
    use tracing::Level;

    use super::{
        CheckedFile, CheckedImport, DataImport, DataImportError, refused, refused_while_running,
    };
    use crate::backup::recorded_backups::ExclusiveWork;
    use crate::collection::dated_store::DatedCollectionStore;
    use crate::collection::mode_collection::{Collection, Recording, Sighting};
    use crate::collection::trophy::Trophy;
    use crate::data::data_folder::{CheckedContent, DataFile, Manifest};
    use crate::models::collection::CollectionState;
    use crate::models::data::{
        CurrentCollection, DataImportInspection, DataImportResult, HistoryKind, ImportedCollection,
        ImportedFavouriteList, ImportedHistory,
    };
    use crate::testing::collection_store::FakeCollectionStore;
    use crate::testing::data_folder::FakeDataFolder;
    use crate::testing::dated_collection_store::FakeDatedCollectionStore;
    use crate::testing::log_capture::captured;
    use crate::time::timestamp::Timestamp;

    const WARLOCK: GameMode = GameMode::new(Warlock, false);
    const WARLOCK_HC: GameMode = GameMode::new(Warlock, true);
    const EXPANSION: GameMode = GameMode::new(Expansion, false);

    /// 2026-12-20T09:05:07Z.
    const EXPORTED_AT: i64 = 1_797_757_507_000;

    fn at(millis: i64) -> Timestamp {
        Timestamp::from_millis(millis)
    }

    fn manifest() -> String {
        FakeDataFolder::manifest_of("1.6.0", at(EXPORTED_AT))
    }

    /// A collection started at `started`, holding the entries `keys` of the catalogue (or
    /// not).
    fn collection(started: i64, keys: &[&str]) -> Collection {
        let mut collection = Collection::start(at(started));
        for key in keys {
            collection.record(Sighting::scan(*key, at(started)), Recording::AfterStart);
        }
        collection
    }

    fn list(mode: GameMode, file: &str) -> DataFile {
        DataFile::FavouriteList {
            mode,
            file: file.to_owned(),
        }
    }

    /// A zip holding the manifest then `entries`.
    fn zip(entries: &[(&str, &str)]) -> Vec<u8> {
        let manifest = manifest();
        let mut all = vec![("manifest.json", manifest.as_str())];
        all.extend_from_slice(entries);
        FakeDataFolder::zip_of(&all)
    }

    #[test]
    fn a_zip_is_compared_with_the_data_folder_and_nothing_is_written() {
        let folder = FakeDataFolder::default()
            .with_file(list(WARLOCK, "Runes.json"), b"old")
            .with_file(DataFile::ScanHistory, b"old")
            .checking(
                b"warlock",
                Ok(CheckedContent::Collection(collection(
                    1_000,
                    &["rune:r30", "unique:122", "no:such-entry"],
                ))),
            )
            .checking(
                b"expansion",
                Ok(CheckedContent::Collection(collection(2_000, &[]))),
            )
            .checking(
                b"hardcore",
                Ok(CheckedContent::Collection(collection(3_000, &["rune:r01"]))),
            );
        let collections = FakeCollectionStore::default()
            .with_collection(WARLOCK, collection(500, &["rune:r30", "no:such-entry"]))
            .unreadable(WARLOCK_HC, "invalid JSON");
        let import = DataImport {
            folder: &folder,
            collections: &collections,
        };
        let zip = zip(&[
            ("settings.json", "{}"),
            ("collection/rotw.json", "warlock"),
            ("collection/expansion.json", "expansion"),
            ("collection/rotw-hardcore.json", "hardcore"),
            ("favourites/rotw/Runes.json", "{}"),
            ("favourites/expansion/Gloves.json", "{}"),
            ("history/scans.json", "{}"),
            ("history/backups.json", "{}"),
        ]);

        let (inspection, logs) = captured(|| import.inspect(&zip));

        let current = |state, started_at: Option<i64>, found| CurrentCollection {
            state,
            started_at: started_at.map(at),
            found,
        };
        assert_eq!(
            inspection,
            Ok(DataImportInspection {
                exported_at: at(EXPORTED_AT),
                application_version: "1.6.0".to_owned(),
                settings: true,
                collections: vec![
                    ImportedCollection {
                        mode: WARLOCK,
                        started_at: at(1_000),
                        found: 2,
                        current: current(CollectionState::Started, Some(500), Some(1)),
                    },
                    ImportedCollection {
                        mode: EXPANSION,
                        started_at: at(2_000),
                        found: 0,
                        current: current(CollectionState::NotStarted, None, None),
                    },
                    ImportedCollection {
                        mode: WARLOCK_HC,
                        started_at: at(3_000),
                        found: 1,
                        current: current(CollectionState::Unreadable, None, None),
                    },
                ],
                favourite_lists: vec![
                    ImportedFavouriteList {
                        mode: WARLOCK,
                        name: "Runes".to_owned(),
                        exists: true,
                    },
                    ImportedFavouriteList {
                        mode: EXPANSION,
                        name: "Gloves".to_owned(),
                        exists: false,
                    },
                ],
                histories: vec![
                    ImportedHistory {
                        history: HistoryKind::Scans,
                        exists: true,
                    },
                    ImportedHistory {
                        history: HistoryKind::Backups,
                        exists: false,
                    },
                ],
            })
        );
        assert_eq!(
            logs,
            [(
                Level::INFO,
                "Data import inspected: 8 files, exported by version 1.6.0".to_owned()
            )]
        );
        assert_eq!(folder.written(), []);
    }

    #[test]
    fn a_zip_without_settings_says_so() {
        let folder = FakeDataFolder::default();
        let collections = FakeCollectionStore::default();
        let import = DataImport {
            folder: &folder,
            collections: &collections,
        };
        let inspection = import.inspect(&zip(&[])).expect("an export");
        assert!(!inspection.settings);
        assert_eq!(
            (
                inspection.collections,
                inspection.favourite_lists,
                inspection.histories
            ),
            (Vec::new(), Vec::new(), Vec::new())
        );
    }

    /// The refusal of the check of `zip`, and the logs.
    fn refusal(folder: &FakeDataFolder, zip: &[u8]) -> (DataImportError, Vec<(Level, String)>) {
        let collections = FakeCollectionStore::default();
        let import = DataImport {
            folder,
            collections: &collections,
        };
        let (checked, logs) = captured(|| import.check(zip));
        (checked.expect_err("refused"), logs)
    }

    #[test]
    fn what_is_not_an_export_is_refused_with_the_reason_and_logged() {
        let folder = FakeDataFolder::default();
        let not_an_export = |reason: &str| DataImportError::NotAnExport {
            reason: reason.to_owned(),
        };
        for (zip, reason) in [
            (b"not a zip".to_vec(), "invalid Zip archive"),
            (
                FakeDataFolder::zip_of(&[("settings.json", "{}")]),
                "the zip holds no manifest.json",
            ),
            (
                FakeDataFolder::zip_of(&[("manifest.json", "unsupported version 2")]),
                "unsupported version 2",
            ),
            (
                zip(&[("move-buffer-rotw.json", "{}")]),
                "move-buffer-rotw.json is no file of the data folder",
            ),
            (
                zip(&[("collection/", "")]),
                "collection/ is no file of the data folder",
            ),
            (
                zip(&[("favourites/rotw/../settings.json", "{}")]),
                "favourites/rotw/../settings.json is no file of the data folder",
            ),
            (
                zip(&[("settings.json", "{}"), ("settings.json", "{}")]),
                "settings.json is twice in the zip",
            ),
            (
                zip(&[("manifest.json", "")]),
                "manifest.json is twice in the zip",
            ),
        ] {
            let (error, logs) = refusal(&folder, &zip);
            assert_eq!(error, not_an_export(reason));
            assert_eq!(
                logs,
                [(
                    Level::INFO,
                    format!("The data import is refused: not an export of the data: {reason}")
                )]
            );
        }
        assert_eq!(folder.written(), []);
    }

    #[test]
    fn a_file_its_reader_refuses_refuses_the_whole_zip_with_its_path() {
        let folder = FakeDataFolder::default()
            .checking(b"version 2", Err("unsupported version 2".to_owned()));
        let (error, logs) = refusal(
            &folder,
            &zip(&[("settings.json", "{}"), ("history/scans.json", "version 2")]),
        );
        assert_eq!(
            error,
            DataImportError::UnreadableFile {
                path: "history/scans.json".to_owned(),
                reason: "unsupported version 2".to_owned(),
            }
        );
        assert_eq!(
            logs,
            [(
                Level::INFO,
                "The data import is refused: the file history/scans.json cannot be read: \
                 unsupported version 2"
                    .to_owned()
            )]
        );
        assert_eq!(folder.written(), []);
    }

    #[test]
    fn the_inspection_of_a_refused_zip_is_refused() {
        let folder = FakeDataFolder::default();
        let collections = FakeCollectionStore::default();
        let import = DataImport {
            folder: &folder,
            collections: &collections,
        };
        assert_eq!(
            import.inspect(b"not a zip"),
            Err(DataImportError::NotAnExport {
                reason: "invalid Zip archive".to_owned()
            })
        );
    }

    #[test]
    fn a_checked_zip_holds_its_files_in_order() {
        let folder = FakeDataFolder::default();
        let collections = FakeCollectionStore::default();
        let import = DataImport {
            folder: &folder,
            collections: &collections,
        };
        let checked = import
            .check(&zip(&[
                ("history/backups.json", "b"),
                ("settings.json", "s"),
            ]))
            .expect("an export");
        assert_eq!(
            checked,
            CheckedImport {
                manifest: Manifest {
                    application_version: "1.6.0".to_owned(),
                    exported_at: at(EXPORTED_AT),
                },
                files: vec![
                    CheckedFile {
                        file: DataFile::BackupHistory,
                        bytes: b"b".to_vec(),
                        content: CheckedContent::Other,
                    },
                    CheckedFile {
                        file: DataFile::Settings,
                        bytes: b"s".to_vec(),
                        content: CheckedContent::Other,
                    },
                ],
            }
        );
        assert!(checked.holds(&DataFile::Settings));
        assert!(!checked.holds(&DataFile::ScanHistory));
    }

    /// A checked import of `files`, each with its content.
    fn checked(files: Vec<(DataFile, &str, CheckedContent)>) -> CheckedImport {
        CheckedImport {
            manifest: Manifest {
                application_version: "1.6.0".to_owned(),
                exported_at: at(EXPORTED_AT),
            },
            files: files
                .into_iter()
                .map(|(file, bytes, content)| CheckedFile {
                    file,
                    bytes: bytes.as_bytes().to_vec(),
                    content,
                })
                .collect(),
        }
    }

    #[test]
    fn each_file_is_written_in_the_order_of_the_zip_and_the_import_is_logged() {
        let folder = FakeDataFolder::default();
        let collections = FakeCollectionStore::default()
            .with_collection(WARLOCK, collection(500, &["rune:r30"]))
            .unreadable(WARLOCK_HC, "invalid JSON");
        let import = DataImport {
            folder: &folder,
            collections: &collections,
        };
        let started = |keys: &[&str]| CheckedContent::Collection(collection(1_000, keys));
        let checked = checked(vec![
            (DataFile::Settings, "settings", CheckedContent::Other),
            (
                DataFile::Collection(WARLOCK),
                "warlock",
                started(&["rune:r30", "rune:r01"]),
            ),
            (DataFile::Collection(EXPANSION), "expansion", started(&[])),
            (
                DataFile::Collection(WARLOCK_HC),
                "hardcore",
                started(&["unique:122"]),
            ),
            (list(WARLOCK, "Runes.json"), "runes", CheckedContent::Other),
            (DataFile::ScanHistory, "scans", CheckedContent::Other),
            (DataFile::BackupHistory, "backups", CheckedContent::Other),
        ]);
        assert_eq!(
            checked.collection_modes().collect::<Vec<_>>(),
            [WARLOCK, EXPANSION, WARLOCK_HC]
        );

        let (result, logs) = captured(|| import.write(&checked));

        assert_eq!(
            result,
            Ok(DataImportResult {
                settings: true,
                collections: 3,
                favourite_lists: 1,
                histories: 2,
            })
        );
        let written = |path: &str, bytes: &str| (path.to_owned(), bytes.as_bytes().to_vec());
        assert_eq!(
            folder.written(),
            [
                written("settings.json", "settings"),
                written("collection/rotw.json", "warlock"),
                written("collection/expansion.json", "expansion"),
                written("collection/rotw-hardcore.json", "hardcore"),
                written("favourites/rotw/Runes.json", "runes"),
                written("history/scans.json", "scans"),
                written("history/backups.json", "backups"),
            ]
        );
        let info = |text: &str| (Level::INFO, text.to_owned());
        assert_eq!(
            logs,
            [
                info(
                    "Collection of Reign of the Warlock, softcore replaced by the import: 1 finds \
                     before, 2 finds after"
                ),
                info(
                    "Collection of Expansion, softcore replaced by the import: not started \
                     before, 0 finds after"
                ),
                info(
                    "Collection of Reign of the Warlock, hardcore replaced by the import: \
                     unreadable before, 1 finds after"
                ),
                info(
                    "Data imported: 7 files (settings: yes, collections: 3, favourite lists: 1, \
                     histories: 2)"
                ),
            ]
        );
    }

    #[test]
    fn an_import_without_settings_counts_none() {
        let folder = FakeDataFolder::default();
        let collections = FakeCollectionStore::default();
        let import = DataImport {
            folder: &folder,
            collections: &collections,
        };
        let checked = checked(vec![(
            list(EXPANSION, "Gloves.json"),
            "gloves",
            CheckedContent::Other,
        )]);
        let (result, logs) = captured(|| import.write(&checked));
        assert_eq!(
            result,
            Ok(DataImportResult {
                settings: false,
                collections: 0,
                favourite_lists: 1,
                histories: 0,
            })
        );
        assert_eq!(
            logs,
            [(
                Level::INFO,
                "Data imported: 1 files (settings: no, collections: 0, favourite lists: 1, \
                 histories: 0)"
                    .to_owned()
            )]
        );
    }

    #[test]
    fn a_write_that_fails_stops_the_import_and_says_which_files_were_written() {
        let folder = FakeDataFolder::default().failing_write("history/scans.json", "disk full");
        let collections = FakeCollectionStore::default();
        let import = DataImport {
            folder: &folder,
            collections: &collections,
        };
        let checked = checked(vec![
            (DataFile::Settings, "settings", CheckedContent::Other),
            (list(WARLOCK, "Runes.json"), "runes", CheckedContent::Other),
            (DataFile::ScanHistory, "scans", CheckedContent::Other),
            (DataFile::BackupHistory, "backups", CheckedContent::Other),
        ]);

        let (result, logs) = captured(|| import.write(&checked));

        assert_eq!(
            result,
            Err(DataImportError::WriteFailed {
                path: "history/scans.json".to_owned(),
                reason: "disk full".to_owned(),
                written: vec![
                    "settings.json".to_owned(),
                    "favourites/rotw/Runes.json".to_owned()
                ],
            })
        );
        assert_eq!(
            logs,
            [(
                Level::ERROR,
                "The data import stopped: the file history/scans.json cannot be written: disk \
                 full; files written before: settings.json, favourites/rotw/Runes.json"
                    .to_owned()
            )]
        );
        assert_eq!(folder.written().len(), 2);
    }

    /// A trophy started at `start`, holding the entries `keys`.
    fn trophy(start: i64, keys: &[&str]) -> Trophy {
        let finds = collection(start, keys)
            .finds()
            .map(|(key, find)| (key.to_owned(), *find))
            .collect();
        Trophy::restore(at(start), at(start + 1), finds)
    }

    #[test]
    fn the_trophies_of_a_zip_are_added_to_those_in_place_and_none_is_lost() {
        let dated = FakeDatedCollectionStore::default()
            .with_trophy(WARLOCK, trophy(0, &["set:7"]))
            .with_trophy(WARLOCK, trophy(5, &[]));
        let folder = FakeDataFolder::default().with_dated_store(&dated);
        let collections = FakeCollectionStore::default();
        let import = DataImport {
            folder: &folder,
            collections: &collections,
        };
        let checked = checked(vec![
            (
                DataFile::DatedCollection(WARLOCK),
                "dated",
                CheckedContent::Other,
            ),
            (
                DataFile::Trophies(WARLOCK),
                "trophies",
                // the trophy started at 0 is the one in place, with other finds
                CheckedContent::Trophies(vec![trophy(0, &[]), trophy(9, &["set:8"])]),
            ),
            (
                DataFile::Trophies(EXPANSION),
                "trophies",
                CheckedContent::Trophies(vec![trophy(2, &[])]),
            ),
        ]);

        let (result, logs) = captured(|| import.write(&checked));

        assert_eq!(
            result,
            Ok(DataImportResult {
                settings: false,
                collections: 0,
                favourite_lists: 0,
                histories: 0,
            })
        );
        // the dated collection replaces the one in place, as it is
        assert_eq!(
            folder.written(),
            [("collection/rotw-dated.json".to_owned(), b"dated".to_vec())]
        );
        assert_eq!(
            dated.trophies(WARLOCK),
            Ok(vec![
                trophy(0, &["set:7"]),
                trophy(5, &[]),
                trophy(9, &["set:8"])
            ])
        );
        assert_eq!(dated.trophies(EXPANSION), Ok(vec![trophy(2, &[])]));
        let info = |text: &str| (Level::INFO, text.to_owned());
        assert_eq!(
            logs,
            [
                info("Dated collection of Reign of the Warlock, softcore replaced by the import"),
                info(
                    "Trophies of Reign of the Warlock, softcore merged by the import: 2 before, \
                     3 after"
                ),
                info("Trophies of Expansion, softcore merged by the import: 0 before, 1 after"),
                info(
                    "Data imported: 3 files (settings: no, collections: 0, favourite lists: 0, \
                     histories: 0)"
                ),
            ]
        );
    }

    #[test]
    fn trophies_in_place_that_cannot_be_read_stop_the_import_before_any_write() {
        let dated = FakeDatedCollectionStore::default().unreadable_trophies(WARLOCK, "bad json");
        let folder = FakeDataFolder::default().with_dated_store(&dated);
        let collections = FakeCollectionStore::default();
        let import = DataImport {
            folder: &folder,
            collections: &collections,
        };
        let checked = checked(vec![
            (DataFile::Settings, "settings", CheckedContent::Other),
            (
                DataFile::Trophies(WARLOCK),
                "trophies",
                CheckedContent::Trophies(vec![trophy(0, &[])]),
            ),
        ]);

        let (result, logs) = captured(|| import.write(&checked));

        assert_eq!(
            result,
            Err(DataImportError::WriteFailed {
                path: "collection/rotw-trophies.json".to_owned(),
                reason: "the trophies in place cannot be read: bad json".to_owned(),
                written: vec![],
            })
        );
        assert_eq!(
            logs,
            [(
                Level::ERROR,
                "The data import stopped: the file collection/rotw-trophies.json cannot be \
                 written: the trophies in place cannot be read: bad json; files written before: "
                    .to_owned()
            )]
        );
        assert_eq!(folder.written(), []);
        assert_eq!(dated.trophies(WARLOCK), Err("bad json".to_owned()));
    }

    #[test]
    fn trophies_that_cannot_be_written_stop_the_import() {
        let dated = FakeDatedCollectionStore::default().unwritable();
        let folder = FakeDataFolder::default().with_dated_store(&dated);
        let collections = FakeCollectionStore::default();
        let import = DataImport {
            folder: &folder,
            collections: &collections,
        };
        let checked = checked(vec![
            (DataFile::Settings, "settings", CheckedContent::Other),
            (
                DataFile::Trophies(WARLOCK),
                "trophies",
                CheckedContent::Trophies(vec![trophy(0, &[])]),
            ),
            (DataFile::ScanHistory, "scans", CheckedContent::Other),
        ]);

        let (result, logs) = captured(|| import.write(&checked));

        assert_eq!(
            result,
            Err(DataImportError::WriteFailed {
                path: "collection/rotw-trophies.json".to_owned(),
                reason: "disk full".to_owned(),
                written: vec!["settings.json".to_owned()],
            })
        );
        assert_eq!(logs.len(), 1, "{logs:?}");
        assert_eq!(folder.written().len(), 1);
    }

    #[test]
    fn a_refusal_by_a_rule_is_logged_and_returned() {
        let (error, logs) = captured(|| refused(DataImportError::BackupRunning));
        assert_eq!(error, DataImportError::BackupRunning);
        assert_eq!(
            logs,
            [(
                Level::INFO,
                "The data import is refused: a backup is running".to_owned()
            )]
        );
        assert_eq!(
            DataImportError::ImportRunning.to_string(),
            "another import of the data is running"
        );
    }

    #[test]
    fn an_import_asked_while_a_backup_or_a_work_runs_is_refused_with_what_runs_and_logged() {
        let cases = [
            (None, DataImportError::BackupRunning, "a backup is running"),
            (
                Some(ExclusiveWork::BackupDeletion),
                DataImportError::BackupDeletionRunning,
                "a backup deletion is running",
            ),
            (
                Some(ExclusiveWork::CollectionRestore),
                DataImportError::CollectionRestoreRunning,
                "a restore of the collection is running",
            ),
        ];
        for (running, expected, why) in cases {
            let (error, logs) = captured(|| refused_while_running(running));
            assert_eq!(error, expected);
            assert_eq!(
                logs,
                [(Level::INFO, format!("The data import is refused: {why}"))]
            );
        }
    }
}
