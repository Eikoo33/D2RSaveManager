//! The import of a zip of an export of the data: its check, whole, before anything is written;
//! its inspection, compared with the data folder; then the write of its files, each replacing
//! the one of the data folder, except:
//!
//! - the trophies of a game mode, added to those in place;
//! - the dated collection of a game mode, put back, kept or replaced as
//!   [`crate::collection::dated_restore::decide`] says: when another one is in progress, the
//!   user chooses, one choice for the whole zip. The one replaced is set aside first;
//! - the dated collection in progress of a game mode, ended when a trophy of the zip has its
//!   start date: it was already won, so it is set aside, then deleted unless the one of the zip
//!   is written in its place.
//!
//! The logs of the overlay that the zip holds are left out: they are neither checked nor written.
//!
//! The import deletes no other file, and makes no other copy of the files it replaces: a file
//! the zip does not hold is kept. The locks and the
//! reload of what the application keeps in memory are the facade's (see [`crate::facade`]).

use std::collections::HashSet;
use std::path::Path;

use d2r_core::collection_catalogue::Catalogue;
use d2r_core::game_mode::GameMode;
use d2r_core::save_files::base_name;
use thiserror::Error;

use crate::collection::backup_copies::set_aside_in_free_file;
use crate::collection::collection_dto::{CollectionState, DatedOutcome};
use crate::collection::collection_store::{CollectionStore, LoadedCollection};
use crate::collection::dated_collection::DatedCollection;
use crate::collection::dated_restore::{
    ChoiceRequired, DatedChoice, DatedDecision, decide, log_dated_outcome, merged_trophies,
};
use crate::collection::dated_store::LoadedDatedCollection;
use crate::collection::mode_collection::Collection;
use crate::collection::trophy::Trophy;
use crate::data::data_dto::{
    CurrentCollection, DataImportInspection, DataImportResult, DatedImported, HistoryKind,
    ImportedCollection, ImportedDatedCollection, ImportedFavouriteList, ImportedHistory,
    ImportedTrophies, TrophiesImported,
};
use crate::data::data_folder::{CheckedContent, DataFile, DataFolder, Manifest};
use crate::exclusive_work::ExclusiveWork;
use crate::time::clock::Clock;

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
        /// The game modes whose dated collection in progress, ended by a trophy of the zip,
        /// was deleted before it.
        deleted_dated: Vec<GameMode>,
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
    /// The zip holds another dated collection than the one in progress of each of `modes`,
    /// and the user did not choose which one is kept: nothing is written.
    #[error(
        "the zip holds another dated collection than the one in progress for {}: a choice is \
         required",
        modes.iter().map(ToString::to_string).collect::<Vec<_>>().join("; ")
    )]
    DatedChoiceRequired {
        /// The game modes in conflict, in the order of the zip.
        modes: Vec<GameMode>,
    },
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
    /// Its files, in the order of the zip, without the logs of the overlay.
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

    /// The dated collections of the zip, each with its game mode, in its order.
    fn dated_collections(&self) -> impl Iterator<Item = (GameMode, &DatedCollection)> {
        self.of_kind(DataFile::DatedCollection, CheckedContent::dated_collection)
    }

    /// The game modes whose dated collection or trophies the zip holds: those of its dated
    /// collections, in its order, then those of its trophies alone.
    fn dated_modes(&self) -> Vec<GameMode> {
        let mut modes: Vec<GameMode> = self.dated_collections().map(|(mode, _)| mode).collect();
        for (mode, _) in self.trophies() {
            if !modes.contains(&mode) {
                modes.push(mode);
            }
        }
        modes
    }

    /// The dated collection of `mode` that the zip holds, absent when it holds none.
    fn dated_of(&self, mode: GameMode) -> LoadedDatedCollection {
        self.dated_collections()
            .find(|(of, _)| *of == mode)
            .map_or(LoadedDatedCollection::Absent, |(_, dated)| {
                LoadedDatedCollection::Kept(dated.clone())
            })
    }

    /// The trophies of `mode` that the zip holds, none when it holds no trophies of `mode`.
    fn trophies_of(&self, mode: GameMode) -> &[Trophy] {
        self.trophies()
            .find_map(|(of, trophies)| (of == mode).then_some(trophies))
            .unwrap_or_default()
    }

    /// The trophies of the zip, each with its game mode, in its order.
    fn trophies(&self) -> impl Iterator<Item = (GameMode, &[Trophy])> {
        self.of_kind(DataFile::Trophies, CheckedContent::trophies)
    }

    /// The collections of the zip, each with its game mode, in its order.
    fn collections(&self) -> impl Iterator<Item = (GameMode, &Collection)> {
        self.of_kind(DataFile::Collection, CheckedContent::collection)
    }

    /// The contents of one kind of the zip, each with its game mode, in its order: those whose
    /// content `content` reads and whose file `kind` names for its game mode.
    fn of_kind<'a, T: ?Sized + 'a>(
        &'a self,
        kind: fn(GameMode) -> DataFile,
        content: fn(&CheckedContent) -> Option<&T>,
    ) -> impl Iterator<Item = (GameMode, &'a T)> {
        self.files.iter().filter_map(move |checked| {
            let read = content(&checked.content)?;
            let mode = checked.file.collection_mode()?;
            (checked.file == kind(mode)).then_some((mode, read))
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
    /// The clock that dates the file a dated collection replaced is set aside in.
    pub clock: &'a dyn Clock,
    /// The data folder, where a dated collection replaced is set aside.
    pub data_dir: &'a Path,
}

/// What an import does with the trophies and the dated collections of the modes of its zip,
/// decided before any write.
struct DatedPlan {
    /// The trophies of each mode whose trophies the zip holds: the number the zip adds, and
    /// those written.
    trophies: Vec<(GameMode, usize, Vec<Trophy>)>,
    /// What becomes of the dated collections of each mode whose dated collection or trophies
    /// the zip holds, when something does, with the file the one in progress is set aside in.
    dated: Vec<(GameMode, DatedDecision, Option<String>)>,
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
            // the overlay may be writing the log of this machine: the one of the zip is only there
            // to be read by the user
            if matches!(file, DataFile::OverlayLog(_)) {
                continue;
            }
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
            dated_collections: import
                .dated_modes()
                .into_iter()
                .filter_map(|mode| self.compared(&import, mode))
                .collect(),
            trophies: import
                .trophies()
                .map(|(mode, brought)| {
                    let kept = self.folder.trophies(mode).unwrap_or_default();
                    ImportedTrophies {
                        mode,
                        trophies: brought.len(),
                        trophies_added: merged_counting(kept, brought).1,
                    }
                })
                .collect(),
        };
        tracing::info!(
            "Data import inspected: {} files, exported by version {}",
            import.files.len(),
            import.manifest.application_version
        );
        Ok(inspection)
    }

    /// The dated collection of `mode` in the zip of `import`, compared with the one in
    /// progress; none when the zip holds no dated collection of `mode` and none of its
    /// trophies ends the one in progress. Trophies in place that cannot be read count as none:
    /// the import is refused.
    fn compared(&self, import: &CheckedImport, mode: GameMode) -> Option<ImportedDatedCollection> {
        let current = self.folder.dated(mode);
        let kept = self.folder.trophies(mode).unwrap_or_default();
        let trophies = merged_trophies(kept, import.trophies_of(mode));
        let brought = import.dated_of(mode);
        let decided = decide(
            &brought,
            &current,
            &trophies,
            import.trophies_of(mode),
            None,
        );
        let started_at = match &brought {
            LoadedDatedCollection::Kept(dated) => Some(dated.started_at()),
            LoadedDatedCollection::Absent | LoadedDatedCollection::Unreadable { .. } => None,
        };
        let current_won_as_trophy = decided.is_ok_and(|decision| decision.won_as_trophy);
        if started_at.is_none() && !current_won_as_trophy {
            return None;
        }
        Some(ImportedDatedCollection {
            mode,
            started_at,
            current_started_at: match &current {
                LoadedDatedCollection::Kept(current) => Some(current.started_at()),
                LoadedDatedCollection::Absent | LoadedDatedCollection::Unreadable { .. } => None,
            },
            current_unreadable: matches!(current, LoadedDatedCollection::Unreadable { .. }),
            already_trophy: decided
                .is_ok_and(|decision| decision.outcome == DatedOutcome::AlreadyTrophy),
            current_won_as_trophy,
            choice_required: decided == Err(ChoiceRequired),
        })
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
    /// except:
    ///
    /// - the trophies: those of the zip are added to those in place ([`merged_trophies`]);
    /// - the dated collections: each is written only when [`decide`] puts it back, after the one
    ///   in progress is set aside when it replaces it. `choice` is the user's, for every mode
    ///   in conflict;
    /// - a dated collection in progress that a trophy of the zip has won is set aside, then
    ///   deleted once every file is written, unless the one of the zip is written in its place.
    ///
    /// Refused before any write when a mode is in conflict without a choice. Stops before any
    /// write when trophies in place cannot be read or a dated collection cannot be set aside,
    /// then at the first file that cannot be written. Logged, with each collection replaced
    /// and its finds before and after, what became of each dated collection and each mode whose
    /// trophies are merged.
    pub fn write(
        &self,
        import: &CheckedImport,
        choice: Option<DatedChoice>,
    ) -> Result<DataImportResult, DataImportError> {
        // read before anything is written
        let replaced: Vec<_> = import
            .collections()
            .map(|(mode, after)| (mode, self.current(mode), found(after, mode)))
            .collect();
        let plan = self.plan(import, choice)?;
        let mut written = Vec::new();
        for checked in &import.files {
            let path = checked.file.path();
            let trophies = plan
                .trophies
                .iter()
                .find(|(mode, ..)| checked.file == DataFile::Trophies(*mode));
            let done = match (trophies, &checked.file) {
                (Some((mode, _, trophies)), _) => self.folder.write_trophies(*mode, trophies),
                (None, DataFile::DatedCollection(mode)) if !plan.puts_back(*mode) => continue,
                (None, _) => self.folder.write(&checked.file, &checked.bytes),
            };
            if let Err(error) = done {
                return Err(stopped(path, error.to_string(), written));
            }
            written.push(path);
        }
        // once the trophies are written: the dated collections already won are deleted
        let mut deleted_dated = Vec::new();
        for (mode, ..) in plan
            .dated
            .iter()
            .filter(|(_, decision, _)| decision.removes())
        {
            if let Err(error) = self.folder.delete_dated(*mode) {
                let reason = format!("the dated collection in progress cannot be deleted: {error}");
                let path = DataFile::DatedCollection(*mode).path();
                return Err(stopped_after(path, reason, written, deleted_dated));
            }
            deleted_dated.push(*mode);
        }
        for (mode, before, after) in &replaced {
            tracing::info!(
                "Collection of {mode} replaced by the import: {} before, {after} finds after",
                finds_before(before)
            );
        }
        for (mode, decision, set_aside) in &plan.dated {
            log_dated_outcome(*mode, "the import", *decision, set_aside.as_deref());
        }
        for (mode, added, after) in &plan.trophies {
            tracing::info!(
                "Trophies of {mode} merged by the import: {} before, {} after, {added} added",
                after.len() - added,
                after.len()
            );
        }
        let result = DataImportResult {
            settings: import.holds(&DataFile::Settings),
            collections: replaced.len(),
            favourite_lists: import.count(|file| matches!(file, DataFile::FavouriteList { .. })),
            histories: import
                .count(|file| matches!(file, DataFile::ScanHistory | DataFile::BackupHistory)),
            dated_collections: plan
                .dated
                .into_iter()
                .map(|(mode, decision, set_aside)| DatedImported {
                    mode,
                    dated: decision.outcome,
                    set_aside,
                    won_as_trophy: decision.won_as_trophy,
                })
                .collect(),
            trophies: plan
                .trophies
                .iter()
                .map(|(mode, added, _)| TrophiesImported {
                    mode: *mode,
                    trophies_added: *added,
                })
                .collect(),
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

    /// What the import of `import` does with the trophies and the dated collections of its
    /// modes, as the user chose (`choice`), decided before any write: the trophies in place
    /// are read, the outcome of each dated collection decided, and each dated collection
    /// replaced set aside in `<data folder>/set-aside/YYYYMMDD/dated-collection-<suffix>-HHMMSS.json`
    /// (numbered `-2`, `-3`… when that name is taken).
    fn plan(
        &self,
        import: &CheckedImport,
        choice: Option<DatedChoice>,
    ) -> Result<DatedPlan, DataImportError> {
        let mut trophies = Vec::new();
        for (mode, imported) in import.trophies() {
            let kept = self.trophies_in_place(mode, &DataFile::Trophies(mode))?;
            let (merged, added) = merged_counting(kept, imported);
            trophies.push((mode, added, merged));
        }
        let mut dated = Vec::new();
        let mut conflicts = Vec::new();
        for mode in import.dated_modes() {
            let merged = match trophies.iter().find(|(of, ..)| *of == mode) {
                Some((_, _, merged)) => merged.clone(),
                None => self.trophies_in_place(mode, &DataFile::DatedCollection(mode))?,
            };
            let brought = import.dated_of(mode);
            let current = self.folder.dated(mode);
            match decide(
                &brought,
                &current,
                &merged,
                import.trophies_of(mode),
                choice,
            ) {
                Ok(decision)
                    if decision.outcome == DatedOutcome::None && !decision.won_as_trophy => {}
                Ok(decision) => dated.push((mode, decision, None)),
                Err(ChoiceRequired) => conflicts.push(mode),
            }
        }
        if !conflicts.is_empty() {
            return Err(refused(DataImportError::DatedChoiceRequired {
                modes: conflicts,
            }));
        }
        for (mode, decision, set_aside) in &mut dated {
            if !decision.sets_aside() {
                continue;
            }
            let name = format!("dated-collection-{}", mode.backup_suffix());
            let (file, copied) =
                set_aside_in_free_file(self.data_dir, self.clock, &name, &|file| {
                    self.folder.set_aside_dated(*mode, file)
                });
            match copied {
                Ok(done) => *set_aside = done.then(|| file.display().to_string()),
                Err(error) => {
                    let reason = format!(
                        "the dated collection in progress cannot be set aside in {}: {error}",
                        file.display()
                    );
                    return Err(stopped(
                        DataFile::DatedCollection(*mode).path(),
                        reason,
                        Vec::new(),
                    ));
                }
            }
        }
        Ok(DatedPlan { trophies, dated })
    }

    /// The trophies of `mode` in place; the import stopped at `file` before any write when
    /// they cannot be read.
    fn trophies_in_place(
        &self,
        mode: GameMode,
        file: &DataFile,
    ) -> Result<Vec<Trophy>, DataImportError> {
        self.folder.trophies(mode).map_err(|reason| {
            let reason = format!("the trophies in place cannot be read: {reason}");
            stopped(file.path(), reason, Vec::new())
        })
    }
}

impl DatedPlan {
    /// Whether the dated collection of `mode` in the zip is written.
    fn puts_back(&self, mode: GameMode) -> bool {
        self.dated
            .iter()
            .any(|(of, decision, _)| *of == mode && decision.puts_back())
    }
}

/// The import stopped at the file `path`, which cannot be written for `reason`, after the files
/// `written`; logged as an error.
fn stopped(path: String, reason: String, written: Vec<String>) -> DataImportError {
    stopped_after(path, reason, written, Vec::new())
}

/// See [`stopped`], after the dated collections in progress of the modes `deleted_dated` were
/// deleted.
fn stopped_after(
    path: String,
    reason: String,
    written: Vec<String>,
    deleted_dated: Vec<GameMode>,
) -> DataImportError {
    tracing::error!(
        "The data import stopped: the file {path} cannot be written: {reason}; files written \
         before: {}",
        written.join(", ")
    );
    DataImportError::WriteFailed {
        path,
        reason,
        written,
        deleted_dated,
    }
}

/// The trophies `kept` with those of `brought` whose start date none has, and the number of
/// trophies added.
fn merged_counting(kept: Vec<Trophy>, brought: &[Trophy]) -> (Vec<Trophy>, usize) {
    let before = kept.len();
    let merged = merged_trophies(kept, brought);
    let added = merged.len() - before;
    (merged, added)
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
    use std::path::{Path, PathBuf};

    use d2r_core::game_mode::GameMode;
    use d2r_game_data::game_kind::GameKind::{Expansion, Warlock};
    use d2r_test_tag::tag;
    use tracing::Level;

    use super::{
        CheckedFile, CheckedImport, DataImport, DataImportError, refused, refused_while_running,
    };
    use crate::collection::collection_dto::{CollectionState, DatedOutcome};
    use crate::collection::dated_collection::DatedCollection;
    use crate::collection::dated_restore::DatedChoice;
    use crate::collection::dated_store::{DatedCollectionStore, LoadedDatedCollection};
    use crate::collection::mode_collection::{Collection, Recording, Sighting};
    use crate::collection::rune_counts::RuneCounts;
    use crate::collection::start_snapshot::StartSnapshot;
    use crate::collection::trophy::Trophy;
    use crate::data::data_dto::{
        CurrentCollection, DataImportInspection, DataImportResult, DatedImported, HistoryKind,
        ImportedCollection, ImportedDatedCollection, ImportedFavouriteList, ImportedHistory,
        ImportedTrophies, TrophiesImported,
    };
    use crate::data::data_folder::{CheckedContent, DataFile, Manifest};
    use crate::exclusive_work::ExclusiveWork;
    use crate::testing::clock::FakeClock;
    use crate::testing::collection_store::FakeCollectionStore;
    use crate::testing::data_folder::FakeDataFolder;
    use crate::testing::dated_collection_store::FakeDatedCollectionStore;
    use crate::testing::log_capture::captured;
    use crate::time::timestamp::Timestamp;

    const WARLOCK: GameMode = GameMode::new(Warlock, false);
    const WARLOCK_HC: GameMode = GameMode::new(Warlock, true);
    const EXPANSION: GameMode = GameMode::new(Expansion, false);
    const EXPANSION_HC: GameMode = GameMode::new(Expansion, true);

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

    /// The import of the files of `folder` over the collections of `collections`, at
    /// 2026-12-10 00:30 local time: a dated collection replaced is set aside in `data`.
    fn importer<'a>(
        folder: &'a FakeDataFolder,
        collections: &'a FakeCollectionStore,
    ) -> DataImport<'a> {
        DataImport {
            folder,
            collections,
            clock: Box::leak(Box::new(
                FakeClock::new(1_796_859_000_000, 0).in_zone(|_| 3600),
            )),
            data_dir: Path::new("data"),
        }
    }

    /// A zip holding the manifest then `entries`.
    fn zip(entries: &[(&str, &str)]) -> Vec<u8> {
        let manifest = manifest();
        let mut all = vec![("manifest.json", manifest.as_str())];
        all.extend_from_slice(entries);
        FakeDataFolder::zip_of(&all)
    }

    #[tag(unit)]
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
        let import = importer(&folder, &collections);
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
                dated_collections: vec![],
                trophies: vec![],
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

    #[tag(unit)]
    #[test]
    fn a_zip_without_settings_says_so() {
        let folder = FakeDataFolder::default();
        let collections = FakeCollectionStore::default();
        let import = importer(&folder, &collections);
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
        let import = importer(folder, &collections);
        let (checked, logs) = captured(|| import.check(zip));
        (checked.expect_err("refused"), logs)
    }

    #[tag(unit)]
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
                zip(&[("logs/d2r-overlay.log", ""), ("logs/d2r-overlay.log", "")]),
                "logs/d2r-overlay.log is twice in the zip",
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

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn the_inspection_of_a_refused_zip_is_refused() {
        let folder = FakeDataFolder::default();
        let collections = FakeCollectionStore::default();
        let import = importer(&folder, &collections);
        assert_eq!(
            import.inspect(b"not a zip"),
            Err(DataImportError::NotAnExport {
                reason: "invalid Zip archive".to_owned()
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn the_logs_of_the_overlay_are_left_out_of_the_import_without_being_read() {
        // a check of the logs would refuse the zip
        let folder =
            FakeDataFolder::default().checking(b"log", Err("not read by the import".to_owned()));
        let collections = FakeCollectionStore::default();
        let import = importer(&folder, &collections);
        let (current, rolled) = (
            ("logs/d2r-overlay.log", "log"),
            ("logs/d2r-overlay.1.log", "log"),
        );
        // the export can have missed the current log, while the overlay renamed it
        for logs in [&[current, rolled][..], &[rolled]] {
            let entries = [&[("settings.json", "s")], logs].concat();
            let checked = import.check(&zip(&entries)).expect("an export");
            let files: Vec<DataFile> = checked.files.into_iter().map(|held| held.file).collect();
            assert_eq!(files, [DataFile::Settings]);
        }
    }

    #[tag(unit)]
    #[test]
    fn a_checked_zip_holds_its_files_in_order() {
        let folder = FakeDataFolder::default();
        let collections = FakeCollectionStore::default();
        let import = importer(&folder, &collections);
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

    #[tag(unit)]
    #[test]
    fn a_collection_counts_only_in_the_collection_file_of_its_game_mode() {
        let held = || CheckedContent::Collection(collection(1_000, &[]));
        let checked = checked(vec![
            (DataFile::Settings, "settings", held()),
            (DataFile::Trophies(WARLOCK), "trophies", held()),
            (DataFile::Collection(EXPANSION), "expansion", held()),
            (
                DataFile::Collection(WARLOCK_HC),
                "hardcore",
                CheckedContent::Other,
            ),
        ]);

        assert_eq!(checked.collection_modes().collect::<Vec<_>>(), [EXPANSION]);
    }

    #[tag(unit)]
    #[test]
    fn each_file_is_written_in_the_order_of_the_zip_and_the_import_is_logged() {
        let folder = FakeDataFolder::default();
        let collections = FakeCollectionStore::default()
            .with_collection(WARLOCK, collection(500, &["rune:r30"]))
            .unreadable(WARLOCK_HC, "invalid JSON");
        let import = importer(&folder, &collections);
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

        let (result, logs) = captured(|| import.write(&checked, None));

        assert_eq!(
            result,
            Ok(DataImportResult {
                settings: true,
                collections: 3,
                favourite_lists: 1,
                histories: 2,
                dated_collections: vec![],
                trophies: vec![],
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

    #[tag(unit)]
    #[test]
    fn an_import_without_settings_counts_none() {
        let folder = FakeDataFolder::default();
        let collections = FakeCollectionStore::default();
        let import = importer(&folder, &collections);
        let checked = checked(vec![(
            list(EXPANSION, "Gloves.json"),
            "gloves",
            CheckedContent::Other,
        )]);
        let (result, logs) = captured(|| import.write(&checked, None));
        assert_eq!(
            result,
            Ok(DataImportResult {
                settings: false,
                collections: 0,
                favourite_lists: 1,
                histories: 0,
                dated_collections: vec![],
                trophies: vec![],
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

    #[tag(unit)]
    #[test]
    fn a_write_that_fails_stops_the_import_and_says_which_files_were_written() {
        let folder = FakeDataFolder::default().failing_write("history/scans.json", "disk full");
        let collections = FakeCollectionStore::default();
        let import = importer(&folder, &collections);
        let checked = checked(vec![
            (DataFile::Settings, "settings", CheckedContent::Other),
            (list(WARLOCK, "Runes.json"), "runes", CheckedContent::Other),
            (DataFile::ScanHistory, "scans", CheckedContent::Other),
            (DataFile::BackupHistory, "backups", CheckedContent::Other),
        ]);

        let (result, logs) = captured(|| import.write(&checked, None));

        assert_eq!(
            result,
            Err(DataImportError::WriteFailed {
                path: "history/scans.json".to_owned(),
                reason: "disk full".to_owned(),
                written: vec![
                    "settings.json".to_owned(),
                    "favourites/rotw/Runes.json".to_owned()
                ],
                deleted_dated: vec![],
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

    #[tag(unit)]
    #[test]
    fn the_trophies_of_a_zip_are_added_to_those_in_place_and_none_is_lost() {
        let store = FakeDatedCollectionStore::default()
            .with_trophy(WARLOCK, trophy(0, &["set:7"]))
            .with_trophy(WARLOCK, trophy(5, &[]))
            .with_trophy(WARLOCK_HC, trophy(3, &[]));
        let folder = FakeDataFolder::default().with_dated_store(&store);
        let collections = FakeCollectionStore::default();
        let import = importer(&folder, &collections);
        let checked = checked(vec![
            (
                DataFile::DatedCollection(WARLOCK),
                "dated",
                CheckedContent::DatedCollection(dated(7)),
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
            (
                DataFile::Trophies(WARLOCK_HC),
                "trophies",
                // already in place: none is added
                CheckedContent::Trophies(vec![trophy(3, &[])]),
            ),
        ]);

        let (result, logs) = captured(|| import.write(&checked, None));

        assert_eq!(
            result,
            Ok(DataImportResult {
                settings: false,
                collections: 0,
                favourite_lists: 0,
                histories: 0,
                dated_collections: outcome(DatedOutcome::Restored, None),
                trophies: vec![
                    TrophiesImported {
                        mode: WARLOCK,
                        trophies_added: 1,
                    },
                    TrophiesImported {
                        mode: EXPANSION,
                        trophies_added: 1,
                    },
                    TrophiesImported {
                        mode: WARLOCK_HC,
                        trophies_added: 0,
                    },
                ],
            })
        );
        // the dated collection is put back, as it is
        assert_eq!(
            folder.written(),
            [("collection/rotw-dated.json".to_owned(), b"dated".to_vec())]
        );
        assert_eq!(
            store.trophies(WARLOCK),
            Ok(vec![
                trophy(0, &["set:7"]),
                trophy(5, &[]),
                trophy(9, &["set:8"])
            ])
        );
        assert_eq!(store.trophies(EXPANSION), Ok(vec![trophy(2, &[])]));
        assert_eq!(store.trophies(WARLOCK_HC), Ok(vec![trophy(3, &[])]));
        let info = |text: &str| (Level::INFO, text.to_owned());
        assert_eq!(
            logs,
            [
                info("Dated collection of Reign of the Warlock, softcore put back from the import"),
                info(
                    "Trophies of Reign of the Warlock, softcore merged by the import: 2 before, \
                     3 after, 1 added"
                ),
                info(
                    "Trophies of Expansion, softcore merged by the import: 0 before, 1 after, 1 \
                     added"
                ),
                info(
                    "Trophies of Reign of the Warlock, hardcore merged by the import: 1 before, 1 \
                     after, 0 added"
                ),
                info(
                    "Data imported: 4 files (settings: no, collections: 0, favourite lists: 0, \
                     histories: 0)"
                ),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn trophies_in_place_that_cannot_be_read_stop_the_import_before_any_write() {
        let dated = FakeDatedCollectionStore::default().unreadable_trophies(WARLOCK, "bad json");
        let folder = FakeDataFolder::default().with_dated_store(&dated);
        let collections = FakeCollectionStore::default();
        let import = importer(&folder, &collections);
        let checked = checked(vec![
            (DataFile::Settings, "settings", CheckedContent::Other),
            (
                DataFile::Trophies(WARLOCK),
                "trophies",
                CheckedContent::Trophies(vec![trophy(0, &[])]),
            ),
        ]);

        let (result, logs) = captured(|| import.write(&checked, None));

        assert_eq!(
            result,
            Err(DataImportError::WriteFailed {
                path: "collection/rotw-trophies.json".to_owned(),
                reason: "the trophies in place cannot be read: bad json".to_owned(),
                written: vec![],
                deleted_dated: vec![],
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

    #[tag(unit)]
    #[test]
    fn trophies_that_cannot_be_written_stop_the_import() {
        let dated = FakeDatedCollectionStore::default().unwritable();
        let folder = FakeDataFolder::default().with_dated_store(&dated);
        let collections = FakeCollectionStore::default();
        let import = importer(&folder, &collections);
        let checked = checked(vec![
            (DataFile::Settings, "settings", CheckedContent::Other),
            (
                DataFile::Trophies(WARLOCK),
                "trophies",
                CheckedContent::Trophies(vec![trophy(0, &[])]),
            ),
            (DataFile::ScanHistory, "scans", CheckedContent::Other),
        ]);

        let (result, logs) = captured(|| import.write(&checked, None));

        assert_eq!(
            result,
            Err(DataImportError::WriteFailed {
                path: "collection/rotw-trophies.json".to_owned(),
                reason: "disk full".to_owned(),
                written: vec!["settings.json".to_owned()],
                deleted_dated: vec![],
            })
        );
        assert_eq!(logs.len(), 1, "{logs:?}");
        assert_eq!(folder.written().len(), 1);
    }

    /// A dated collection started at `start`, its snapshot empty.
    fn dated(start: i64) -> DatedCollection {
        DatedCollection::start(at(start), StartSnapshot::new([], RuneCounts::default()))
    }

    /// Where a dated collection replaced by the import is set aside.
    const DATED_SET_ASIDE: &str = "data\\set-aside\\20261210\\dated-collection-ROTW-003000.json";

    /// A checked import of the dated collection of Reign of the Warlock started at 50 and of
    /// `trophies`, after the settings.
    fn dated_import(trophies: Vec<Trophy>) -> CheckedImport {
        let mut files = vec![
            (DataFile::Settings, "settings", CheckedContent::Other),
            (
                DataFile::DatedCollection(WARLOCK),
                "dated",
                CheckedContent::DatedCollection(dated(50)),
            ),
        ];
        if !trophies.is_empty() {
            files.push((
                DataFile::Trophies(WARLOCK),
                "trophies",
                CheckedContent::Trophies(trophies),
            ));
        }
        checked(files)
    }

    /// The result of an import, the paths it wrote and its logs.
    type ImportedDated = (
        Result<DataImportResult, DataImportError>,
        Vec<String>,
        Vec<(Level, String)>,
    );

    /// What the import of `checked` does over the dated collections of `dated`, as the user
    /// chose (`choice`): its result, the files written and the logs.
    fn imported_dated(
        dated: &FakeDatedCollectionStore,
        checked: &CheckedImport,
        choice: Option<DatedChoice>,
    ) -> ImportedDated {
        let folder = FakeDataFolder::default().with_dated_store(dated);
        let collections = FakeCollectionStore::default();
        let import = importer(&folder, &collections);
        let (result, logs) = captured(|| import.write(checked, choice));
        let written = folder.written().into_iter().map(|(path, _)| path).collect();
        (result, written, logs)
    }

    fn outcome(dated: DatedOutcome, set_aside: Option<&str>) -> Vec<DatedImported> {
        vec![DatedImported {
            mode: WARLOCK,
            dated,
            set_aside: set_aside.map(str::to_owned),
            won_as_trophy: false,
        }]
    }

    #[tag(unit)]
    #[test]
    fn a_dated_collection_of_the_zip_is_put_back_when_none_is_in_progress() {
        let store = FakeDatedCollectionStore::default();
        let (result, written, logs) = imported_dated(&store, &dated_import(vec![]), None);
        assert_eq!(
            result.map(|result| result.dated_collections),
            Ok(outcome(DatedOutcome::Restored, None))
        );
        assert_eq!(written, ["settings.json", "collection/rotw-dated.json"]);
        assert!(
            logs.contains(&(
                Level::INFO,
                "Dated collection of Reign of the Warlock, softcore put back from the import"
                    .to_owned()
            ))
        );
    }

    #[tag(unit)]
    #[test]
    fn another_dated_collection_in_progress_refuses_the_import_without_a_choice() {
        let store = FakeDatedCollectionStore::default().with_dated(WARLOCK, dated(40));
        let (result, written, logs) = imported_dated(&store, &dated_import(vec![]), None);
        assert_eq!(
            result,
            Err(DataImportError::DatedChoiceRequired {
                modes: vec![WARLOCK]
            })
        );
        assert_eq!(written, Vec::<String>::new());
        assert_eq!(store.set_aside_files(), []);
        assert_eq!(
            logs,
            [(
                Level::INFO,
                "The data import is refused: the zip holds another dated collection than the \
                 one in progress for Reign of the Warlock, softcore: a choice is required"
                    .to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_dated_collection_in_progress_is_replaced_or_kept_as_the_user_chose() {
        let store = FakeDatedCollectionStore::default().with_dated(WARLOCK, dated(40));
        let (result, written, logs) =
            imported_dated(&store, &dated_import(vec![]), Some(DatedChoice::Replace));
        assert_eq!(
            result.map(|result| result.dated_collections),
            Ok(outcome(DatedOutcome::Replaced, Some(DATED_SET_ASIDE)))
        );
        assert_eq!(written, ["settings.json", "collection/rotw-dated.json"]);
        assert_eq!(
            store.set_aside_files(),
            [(WARLOCK, PathBuf::from(DATED_SET_ASIDE))]
        );
        assert!(logs.contains(&(
            Level::INFO,
            format!(
                "Dated collection of Reign of the Warlock, softcore replaced by the one of the \
                 import; the one in progress set aside in {DATED_SET_ASIDE}"
            )
        )));

        let store = FakeDatedCollectionStore::default().with_dated(WARLOCK, dated(40));
        let (result, written, _) =
            imported_dated(&store, &dated_import(vec![]), Some(DatedChoice::Keep));
        assert_eq!(
            result.map(|result| result.dated_collections),
            Ok(outcome(DatedOutcome::Kept, None))
        );
        assert_eq!(written, ["settings.json"]);
        assert_eq!(store.set_aside_files(), []);
    }

    #[tag(unit)]
    #[test]
    fn a_dated_collection_set_aside_in_the_same_second_as_another_takes_a_numbered_name() {
        let store = FakeDatedCollectionStore::default().with_dated(WARLOCK, dated(40));
        // a version already set aside in that second, as a deletion just before does
        let taken = Path::new(DATED_SET_ASIDE);
        assert!(store.set_aside_dated(WARLOCK, taken).expect("set aside"));
        let (result, written, logs) =
            imported_dated(&store, &dated_import(vec![]), Some(DatedChoice::Replace));
        let numbered = DATED_SET_ASIDE.replace(".json", "-2.json");
        assert_eq!(
            result.map(|result| result.dated_collections),
            Ok(outcome(DatedOutcome::Replaced, Some(&numbered)))
        );
        assert_eq!(written, ["settings.json", "collection/rotw-dated.json"]);
        assert_eq!(
            store.set_aside_files(),
            [taken, Path::new(&numbered)].map(|file| (WARLOCK, file.to_path_buf()))
        );
        assert!(logs.contains(&(
            Level::INFO,
            format!(
                "Dated collection of Reign of the Warlock, softcore replaced by the one of the \
                 import; the one in progress set aside in {numbered}"
            )
        )));
    }

    #[tag(unit)]
    #[test]
    fn one_choice_covers_the_zip_and_each_mode_follows_its_own_outcome() {
        // Expansion has another dated collection in progress, Reign of the Warlock none
        let store = FakeDatedCollectionStore::default().with_dated(EXPANSION, dated(40));
        let checked = checked(vec![
            (
                DataFile::DatedCollection(EXPANSION),
                "dated",
                CheckedContent::DatedCollection(dated(50)),
            ),
            (
                DataFile::DatedCollection(WARLOCK),
                "dated",
                CheckedContent::DatedCollection(dated(50)),
            ),
        ]);
        let (result, written, _) = imported_dated(&store, &checked, Some(DatedChoice::Keep));
        assert_eq!(
            result.map(|result| result.dated_collections),
            Ok(vec![
                DatedImported {
                    mode: EXPANSION,
                    dated: DatedOutcome::Kept,
                    set_aside: None,
                    won_as_trophy: false,
                },
                DatedImported {
                    mode: WARLOCK,
                    dated: DatedOutcome::Restored,
                    set_aside: None,
                    won_as_trophy: false,
                },
            ])
        );
        assert_eq!(written, ["collection/rotw-dated.json"]);
    }

    #[tag(unit)]
    #[test]
    fn a_dated_collection_of_the_zip_whose_start_date_is_that_of_a_trophy_is_not_put_back() {
        let store = FakeDatedCollectionStore::default().with_dated(WARLOCK, dated(40));
        let (result, written, _) =
            imported_dated(&store, &dated_import(vec![trophy(50, &[])]), None);
        assert_eq!(
            result.map(|result| result.dated_collections),
            Ok(outcome(DatedOutcome::AlreadyTrophy, None))
        );
        assert_eq!(written, ["settings.json"]);
        assert_eq!(store.trophies(WARLOCK), Ok(vec![trophy(50, &[])]));
        assert_eq!(
            store.load_dated(WARLOCK),
            LoadedDatedCollection::Kept(dated(40))
        );
    }

    #[tag(unit)]
    #[test]
    fn trophies_in_place_that_cannot_be_read_stop_an_import_of_a_dated_collection() {
        let store = FakeDatedCollectionStore::default().unreadable_trophies(WARLOCK, "bad json");
        let (result, written, _) = imported_dated(&store, &dated_import(vec![]), None);
        assert_eq!(
            result,
            Err(DataImportError::WriteFailed {
                path: "collection/rotw-dated.json".to_owned(),
                reason: "the trophies in place cannot be read: bad json".to_owned(),
                written: vec![],
                deleted_dated: vec![],
            })
        );
        assert_eq!(written, Vec::<String>::new());
    }

    #[tag(unit)]
    #[test]
    fn a_dated_collection_in_progress_that_cannot_be_set_aside_stops_the_import_before_any_write() {
        let store = FakeDatedCollectionStore::default()
            .with_dated(WARLOCK, dated(40))
            .refusing_set_aside();
        let (result, written, logs) =
            imported_dated(&store, &dated_import(vec![]), Some(DatedChoice::Replace));
        assert_eq!(
            result,
            Err(DataImportError::WriteFailed {
                path: "collection/rotw-dated.json".to_owned(),
                reason: format!(
                    "the dated collection in progress cannot be set aside in {DATED_SET_ASIDE}: \
                     access denied"
                ),
                written: vec![],
                deleted_dated: vec![],
            })
        );
        assert_eq!(written, Vec::<String>::new());
        assert_eq!(logs.len(), 1, "{logs:?}");
    }

    /// A checked import of the settings, then the dated collection `brought` of Reign of the
    /// Warlock unless none, then its trophies started at 10 and 40.
    fn winning_import(brought: Option<i64>) -> CheckedImport {
        let mut files = vec![(DataFile::Settings, "settings", CheckedContent::Other)];
        if let Some(start) = brought {
            files.push((
                DataFile::DatedCollection(WARLOCK),
                "dated",
                CheckedContent::DatedCollection(dated(start)),
            ));
        }
        files.push((
            DataFile::Trophies(WARLOCK),
            "trophies",
            CheckedContent::Trophies(vec![trophy(10, &[]), trophy(40, &[])]),
        ));
        checked(files)
    }

    /// What became of the dated collections of Reign of the Warlock, the one in progress won
    /// as a trophy and set aside.
    fn won(dated: DatedOutcome) -> Vec<DatedImported> {
        vec![DatedImported {
            mode: WARLOCK,
            dated,
            set_aside: Some(DATED_SET_ASIDE.to_owned()),
            won_as_trophy: true,
        }]
    }

    /// The log of the end of the dated collection in progress, won as a trophy of the zip.
    fn ended() -> (Level, String) {
        (
            Level::INFO,
            format!(
                "Dated collection of Reign of the Warlock, softcore in progress ended: a trophy \
                 of the import has its start date; the one in progress set aside in \
                 {DATED_SET_ASIDE}"
            ),
        )
    }

    #[tag(unit)]
    #[test]
    fn a_trophy_of_the_zip_ends_the_dated_collection_in_progress_it_already_won() {
        // the zip holds no dated collection, or the same one: none is put back
        for (brought, outcome, written) in [
            (None, DatedOutcome::None, vec!["settings.json"]),
            (Some(40), DatedOutcome::AlreadyTrophy, vec!["settings.json"]),
        ] {
            let store = FakeDatedCollectionStore::default().with_dated(WARLOCK, dated(40));

            // no choice is asked: the one in progress is already a trophy
            let (result, files, logs) = imported_dated(&store, &winning_import(brought), None);

            assert_eq!(
                result.map(|result| result.dated_collections),
                Ok(won(outcome))
            );
            assert_eq!(files, written);
            assert_eq!(
                store.set_aside_files(),
                [(WARLOCK, PathBuf::from(DATED_SET_ASIDE))]
            );
            assert_eq!(store.load_dated(WARLOCK), LoadedDatedCollection::Absent);
            assert_eq!(
                store.trophies(WARLOCK),
                Ok(vec![trophy(10, &[]), trophy(40, &[])])
            );
            assert!(logs.contains(&ended()), "{logs:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_dated_collection_of_the_zip_takes_the_place_of_the_one_in_progress_it_ended() {
        let store = FakeDatedCollectionStore::default().with_dated(WARLOCK, dated(40));

        let (result, written, logs) = imported_dated(&store, &winning_import(Some(50)), None);

        assert_eq!(
            result.map(|result| result.dated_collections),
            Ok(won(DatedOutcome::Restored))
        );
        assert_eq!(written, ["settings.json", "collection/rotw-dated.json"]);
        assert_eq!(
            store.set_aside_files(),
            [(WARLOCK, PathBuf::from(DATED_SET_ASIDE))]
        );
        assert!(logs.contains(&ended()), "{logs:?}");
        assert!(
            logs.contains(&(
                Level::INFO,
                "Dated collection of Reign of the Warlock, softcore put back from the import"
                    .to_owned()
            ))
        );
    }

    #[tag(unit)]
    #[test]
    fn trophies_of_the_zip_that_end_no_dated_collection_say_nothing_of_it() {
        // the one in progress started at 30: no trophy of the zip has its start date
        let store = FakeDatedCollectionStore::default().with_dated(WARLOCK, dated(30));
        let (result, _, _) = imported_dated(&store, &winning_import(None), None);
        assert_eq!(result.map(|result| result.dated_collections), Ok(vec![]));
        assert_eq!(
            store.load_dated(WARLOCK),
            LoadedDatedCollection::Kept(dated(30))
        );
        assert_eq!(store.set_aside_files(), []);
    }

    #[tag(unit)]
    #[test]
    fn a_dated_collection_already_won_that_cannot_be_set_aside_stops_the_import_before_any_write() {
        let store = FakeDatedCollectionStore::default()
            .with_dated(WARLOCK, dated(40))
            .refusing_set_aside();
        let (result, written, _) = imported_dated(&store, &winning_import(None), None);
        assert_eq!(
            result,
            Err(DataImportError::WriteFailed {
                path: "collection/rotw-dated.json".to_owned(),
                reason: format!(
                    "the dated collection in progress cannot be set aside in {DATED_SET_ASIDE}: \
                     access denied"
                ),
                written: vec![],
                deleted_dated: vec![],
            })
        );
        assert_eq!(written, Vec::<String>::new());
        assert_eq!(store.trophies(WARLOCK), Ok(vec![]));
    }

    #[tag(unit)]
    #[test]
    fn a_dated_collection_already_won_that_cannot_be_deleted_stops_the_import_at_the_end() {
        let store = FakeDatedCollectionStore::default()
            .with_dated(WARLOCK, dated(40))
            .undeletable();
        let (result, _, logs) = imported_dated(&store, &winning_import(None), None);
        let written = vec![
            "settings.json".to_owned(),
            "collection/rotw-trophies.json".to_owned(),
        ];
        assert_eq!(
            result,
            Err(DataImportError::WriteFailed {
                path: "collection/rotw-dated.json".to_owned(),
                reason: "the dated collection in progress cannot be deleted: file in use"
                    .to_owned(),
                written,
                deleted_dated: vec![],
            })
        );
        assert_eq!(logs.len(), 1, "{logs:?}");
        // the trophies are written, the one in progress stays
        assert_eq!(
            store.trophies(WARLOCK),
            Ok(vec![trophy(10, &[]), trophy(40, &[])])
        );
        assert_eq!(
            store.load_dated(WARLOCK),
            LoadedDatedCollection::Kept(dated(40))
        );
    }

    #[tag(unit)]
    #[test]
    fn the_inspection_says_when_a_trophy_of_the_zip_ends_the_dated_collection_in_progress() {
        let store = FakeDatedCollectionStore::default().with_dated(WARLOCK, dated(40));
        let folder = FakeDataFolder::default()
            .with_dated_store(&store)
            .checking(b"rotw", Ok(CheckedContent::DatedCollection(dated(50))))
            .checking(
                b"trophies",
                Ok(CheckedContent::Trophies(vec![trophy(40, &[])])),
            );
        let collections = FakeCollectionStore::default();
        let import = importer(&folder, &collections);
        let zip = zip(&[
            ("collection/rotw-dated.json", "rotw"),
            ("collection/rotw-trophies.json", "trophies"),
        ]);
        let inspection = import.inspect(&zip).expect("an export");
        assert_eq!(
            inspection.dated_collections,
            [ImportedDatedCollection {
                mode: WARLOCK,
                started_at: Some(at(50)),
                current_started_at: Some(at(40)),
                current_unreadable: false,
                already_trophy: false,
                current_won_as_trophy: true,
                choice_required: false,
            }]
        );
        assert_eq!(folder.written(), []);
    }

    #[tag(unit)]
    #[test]
    fn the_inspection_says_when_trophies_alone_end_the_dated_collection_in_progress() {
        let store = FakeDatedCollectionStore::default()
            .with_dated(WARLOCK, dated(40))
            .unreadable_dated(WARLOCK_HC, "bad json")
            .with_dated(EXPANSION, dated(30));
        let folder = FakeDataFolder::default()
            .with_dated_store(&store)
            .checking(b"won", Ok(CheckedContent::Trophies(vec![trophy(40, &[])])))
            .checking(
                b"other",
                Ok(CheckedContent::Trophies(vec![trophy(31, &[])])),
            );
        let collections = FakeCollectionStore::default();
        let import = importer(&folder, &collections);
        // only the trophy of the mode whose dated collection in progress started at 40 ends it
        let zip = zip(&[
            ("collection/rotw-hardcore-trophies.json", "won"),
            ("collection/expansion-trophies.json", "other"),
            ("collection/rotw-trophies.json", "won"),
        ]);
        let inspection = import.inspect(&zip).expect("an export");
        assert_eq!(
            inspection.dated_collections,
            [ImportedDatedCollection {
                mode: WARLOCK,
                started_at: None,
                current_started_at: Some(at(40)),
                current_unreadable: false,
                already_trophy: false,
                current_won_as_trophy: true,
                choice_required: false,
            }]
        );
        assert_eq!(folder.written(), []);
    }

    #[tag(unit)]
    #[test]
    fn the_dated_collections_of_a_zip_are_compared_with_those_in_progress() {
        let store = FakeDatedCollectionStore::default()
            .with_dated(WARLOCK, dated(40))
            .unreadable_dated(WARLOCK_HC, "bad json")
            .with_trophy(EXPANSION, trophy(7, &[]));
        let folder = FakeDataFolder::default()
            .with_dated_store(&store)
            .checking(b"rotw", Ok(CheckedContent::DatedCollection(dated(50))))
            .checking(b"hardcore", Ok(CheckedContent::DatedCollection(dated(60))))
            .checking(b"expansion", Ok(CheckedContent::DatedCollection(dated(7))))
            // the start date of a trophy of the zip, but of another mode
            .checking(b"other", Ok(CheckedContent::DatedCollection(dated(60))))
            .checking(
                b"trophies",
                Ok(CheckedContent::Trophies(vec![trophy(60, &[])])),
            );
        let collections = FakeCollectionStore::default();
        let import = importer(&folder, &collections);
        let zip = zip(&[
            ("collection/rotw-dated.json", "rotw"),
            ("collection/rotw-hardcore-dated.json", "hardcore"),
            ("collection/rotw-hardcore-trophies.json", "trophies"),
            ("collection/expansion-dated.json", "expansion"),
            ("collection/expansion-hardcore-dated.json", "other"),
        ]);
        let inspection = import.inspect(&zip).expect("an export");
        let compared = |mode,
                        started_at,
                        current_started_at: Option<i64>,
                        current_unreadable,
                        already_trophy,
                        choice_required| ImportedDatedCollection {
            mode,
            started_at: Some(at(started_at)),
            current_started_at: current_started_at.map(at),
            current_unreadable,
            already_trophy,
            current_won_as_trophy: false,
            choice_required,
        };
        assert_eq!(
            inspection.dated_collections,
            [
                compared(WARLOCK, 50, Some(40), false, false, true),
                compared(WARLOCK_HC, 60, None, true, true, false),
                compared(EXPANSION, 7, None, false, true, false),
                compared(EXPANSION_HC, 60, None, false, false, false),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_inspection_counts_the_trophies_of_each_mode_and_those_the_import_adds() {
        let store = FakeDatedCollectionStore::default()
            .with_trophy(WARLOCK, trophy(0, &[]))
            .with_trophy(WARLOCK_HC, trophy(5, &[]));
        let folder = FakeDataFolder::default()
            .with_dated_store(&store)
            .checking(
                b"some new",
                Ok(CheckedContent::Trophies(vec![
                    trophy(0, &["set:7"]),
                    trophy(9, &[]),
                    trophy(12, &[]),
                ])),
            )
            .checking(
                b"all new",
                Ok(CheckedContent::Trophies(vec![trophy(2, &[])])),
            )
            .checking(
                b"none new",
                Ok(CheckedContent::Trophies(vec![trophy(5, &[])])),
            );
        let collections = FakeCollectionStore::default();
        let import = importer(&folder, &collections);
        let zip = zip(&[
            ("settings.json", "{}"),
            ("collection/expansion-trophies.json", "all new"),
            ("collection/rotw-trophies.json", "some new"),
            ("collection/rotw-hardcore-trophies.json", "none new"),
        ]);

        let inspection = import.inspect(&zip).expect("an export");

        let counted = |mode, trophies, trophies_added| ImportedTrophies {
            mode,
            trophies,
            trophies_added,
        };
        assert_eq!(
            inspection.trophies,
            [
                counted(EXPANSION, 1, 1),
                counted(WARLOCK, 3, 2),
                counted(WARLOCK_HC, 1, 0),
            ]
        );
        // trophies that end no dated collection add no entry there
        assert_eq!(inspection.dated_collections, []);
        assert_eq!(folder.written(), []);
    }

    #[tag(unit)]
    #[test]
    fn a_zip_without_trophies_counts_none() {
        let folder = FakeDataFolder::default();
        let collections = FakeCollectionStore::default();
        let import = importer(&folder, &collections);
        let inspection = import
            .inspect(&zip(&[("settings.json", "{}")]))
            .expect("an export");
        assert_eq!(inspection.trophies, []);
    }

    #[tag(unit)]
    #[test]
    fn the_inspection_counts_trophies_in_place_that_cannot_be_read_as_none() {
        let store = FakeDatedCollectionStore::default().unreadable_trophies(WARLOCK, "bad json");
        let folder = FakeDataFolder::default().with_dated_store(&store).checking(
            b"trophies",
            Ok(CheckedContent::Trophies(vec![
                trophy(0, &[]),
                trophy(9, &[]),
            ])),
        );
        let collections = FakeCollectionStore::default();
        let import = importer(&folder, &collections);
        let zip = zip(&[("collection/rotw-trophies.json", "trophies")]);
        let inspection = import.inspect(&zip).expect("an export");
        assert_eq!(
            inspection.trophies,
            [ImportedTrophies {
                mode: WARLOCK,
                trophies: 2,
                trophies_added: 2,
            }]
        );
    }

    #[tag(unit)]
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

    #[tag(unit)]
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
