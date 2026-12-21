//! The copies of the collection of a game mode that the backups made (`collection.json` of its
//! dated folders, `backup::collection_copies`): listed, and one of them restored in place of
//! the collection of its mode. The collection replaced is set aside in the data folder first.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::PoisonError;

use d2r_core::collection_catalogue::Catalogue;
use d2r_core::game_mode::GameMode;
use thiserror::Error;

use crate::backup::collection_copies::{COPY_FILE, DATED_COPY_FILE, TROPHIES_COPY_FILE};
use crate::backup::copies::DatedFolder;
use crate::backup::recorded_backups::ExclusiveWork;
use crate::backup::restore::SET_ASIDE_DIR;
use crate::collection::collection_service::{KnownDated, SharedCollections};
use crate::collection::collection_store::LoadedCollection;
use crate::collection::copy_store::CollectionCopyStore;
use crate::collection::dated_restore::{
    DatedChoice, decide, has_trophy_of, log_dated_outcome, merged_trophies,
};
use crate::collection::dated_store::LoadedDatedCollection;
use crate::collection::trophy::Trophy;
use crate::models::collection::{CollectionBackup, CollectionRestored};
use crate::save_store::SaveStoreError;
use crate::time::clock::Clock;
use crate::time::timestamp::Timestamp;

/// Why the copies of a collection could not be listed, or one restored. Its `Display` is an
/// English text for the logs.
#[derive(Debug, PartialEq, Error)]
pub enum CollectionCopyError {
    /// The backup of the mode on that day does not hold the collection.
    #[error("the backup {day} does not hold the collection")]
    NotFound {
        /// The dated folder asked.
        day: String,
    },
    /// The collection kept in the backup cannot be read, for the reason given: it is never
    /// restored.
    #[error("the collection kept in the backup {day} cannot be read: {reason}")]
    Unreadable {
        /// The dated folder of the copy.
        day: String,
        /// Why it cannot be read.
        reason: String,
    },
    /// A backup of the saves is running.
    #[error("a backup is running")]
    BackupRunning,
    /// A backup is being deleted.
    #[error("a backup deletion is running")]
    BackupDeletionRunning,
    /// An import of the data is writing.
    #[error("an import of the data is running")]
    DataImportRunning,
    /// Another copy of a collection is being restored.
    #[error("a restore of the collection is running")]
    CollectionRestoreRunning,
    /// The current collection could not be set aside, for the reason given: nothing changed.
    #[error("the current collection cannot be set aside: {0}")]
    NotSetAside(String),
    /// The dated collection in progress could not be set aside, for the reason given: nothing
    /// changed.
    #[error("the dated collection in progress cannot be set aside: {0}")]
    DatedNotSetAside(String),
    /// The collection restored could not be written, for the reason given.
    #[error("the collection cannot be written: {0}")]
    Unwritable(String),
    /// The backup holds another dated collection than the one in progress, and the user did
    /// not choose which one is kept: nothing changed.
    #[error(
        "the backup holds another dated collection than the one in progress: a choice is required"
    )]
    DatedChoiceRequired,
    /// The trophies of the mode cannot be read, for the reason given: nothing changed.
    #[error("the trophies of the mode cannot be read: {0}")]
    TrophiesUnreadable(String),
    /// The folder of the copies could not be listed.
    #[error(transparent)]
    Store(#[from] SaveStoreError),
}

impl SharedCollections {
    /// The copies of the collection of `mode` in the dated folders `folders` of that mode, in
    /// their order, each with the dated collection and the trophies its backup holds: a folder
    /// without a copy of the collection is left out.
    pub fn list_copies(&self, folders: Vec<DatedFolder>, mode: GameMode) -> Vec<CollectionBackup> {
        let in_progress = {
            let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
            match &known.dated_of(&*self.dated, mode).dated {
                LoadedDatedCollection::Kept(dated) => Some(dated.started_at()),
                LoadedDatedCollection::Absent | LoadedDatedCollection::Unreadable { .. } => None,
            }
        };
        list_copies(&*self.copies, folders, mode, in_progress)
    }
}

/// See [`SharedCollections::list_copies`], the copies read by `copies`, the dated collection in
/// progress started at `in_progress` (none when there is none or when it cannot be read).
fn list_copies(
    copies: &dyn CollectionCopyStore,
    folders: Vec<DatedFolder>,
    mode: GameMode,
    in_progress: Option<Timestamp>,
) -> Vec<CollectionBackup> {
    let catalogue = Catalogue::game(mode.game_kind);
    folders
        .into_iter()
        .filter_map(|folder| {
            let (started_at, found) = match copies.load_copy(&folder.path.join(COPY_FILE)) {
                LoadedCollection::NotStarted => return None,
                LoadedCollection::Started(collection) => (
                    Some(collection.started_at()),
                    Some(collection.found(catalogue)),
                ),
                LoadedCollection::Unreadable { .. } => (None, None),
            };
            let dated = copies.load_dated_copy(&folder.path.join(DATED_COPY_FILE));
            let trophies = copies.load_trophies_copy(&folder.path.join(TROPHIES_COPY_FILE));
            Some(CollectionBackup {
                day: folder.day,
                date: folder.date,
                readable: started_at.is_some(),
                started_at,
                found,
                dated_started_at: match &dated {
                    LoadedDatedCollection::Kept(dated) => Some(dated.started_at()),
                    LoadedDatedCollection::Absent | LoadedDatedCollection::Unreadable { .. } => {
                        None
                    }
                },
                dated_unreadable: matches!(dated, LoadedDatedCollection::Unreadable { .. }),
                // an unreadable copy is never restored: it ends nothing
                current_won_as_trophy: match (&trophies, in_progress, started_at) {
                    (Ok(trophies), Some(in_progress), Some(_)) => {
                        has_trophy_of(trophies, in_progress)
                    }
                    _ => false,
                },
                trophies: trophies.ok().as_ref().map(Vec::len),
            })
        })
        .collect()
}

/// The restore of the copy of the collection of a mode held by a dated backup.
#[derive(Clone, Copy, Debug)]
pub struct CopyRestore<'a> {
    /// The mode whose collection is replaced.
    pub mode: GameMode,
    /// The dated folder asked, `YYYYMMDD-<suffix of the mode>`.
    pub day: &'a str,
    /// Its folder, none when the backups of the mode hold no such folder.
    pub folder: Option<&'a Path>,
    /// The data folder, where the collection replaced is set aside.
    pub data_dir: &'a Path,
    /// What the user chose when the backup holds another dated collection than the one in
    /// progress; ignored otherwise.
    pub dated: Option<DatedChoice>,
}

/// The refusal of the restore of the collection of `mode` from the backup `day` while a backup
/// (`None`) or a work (`running`) runs, logged with what runs.
pub fn restore_refused_while_running(
    mode: GameMode,
    day: &str,
    running: Option<ExclusiveWork>,
) -> Result<CollectionRestored, CollectionCopyError> {
    let error = match running {
        Some(ExclusiveWork::DataImport) => CollectionCopyError::DataImportRunning,
        Some(ExclusiveWork::CollectionRestore) => CollectionCopyError::CollectionRestoreRunning,
        Some(ExclusiveWork::BackupDeletion) => CollectionCopyError::BackupDeletionRunning,
        None => CollectionCopyError::BackupRunning,
    };
    tracing::info!("Restore of the collection of {mode} from the backup {day} refused: {error}");
    Err(error)
}

impl SharedCollections {
    /// Replaces the collection of `restore.mode` by its copy in the backup `restore.day`, then
    /// puts back the rest of the mode that the backup holds, in memory too:
    ///
    /// - its trophies are added to those of the mode ([`merged_trophies`]);
    /// - its dated collection is put back, kept or replaced as [`decide`] says. When another
    ///   one is in progress and the user did not choose (`restore.dated`), the restore is
    ///   refused before any write;
    /// - the dated collection in progress is ended when one of its trophies has its start date:
    ///   it was already won, so it is set aside, then removed unless the one of the backup is
    ///   written in its place.
    ///
    /// Refused when there is no copy of the collection or when it cannot be read, and when the
    /// trophies of the mode cannot be read while the backup brings trophies or a dated
    /// collection. A dated collection or trophies of the backup that cannot be read are not
    /// put back. What is replaced is first copied to `<data folder>/set-aside/YYYYMMDD/`
    /// (`collection-<suffix>-HHMMSS.json`, `dated-collection-<suffix>-HHMMSS.json`, local date
    /// and time of `clock`, numbered `-2`, `-3`… when that name is taken); when it cannot be,
    /// nothing changes. The trophies are written
    /// first, then the dated collection (or the one in progress is deleted), then the
    /// collection.
    pub fn restore_copy(
        &self,
        clock: &dyn Clock,
        restore: CopyRestore<'_>,
    ) -> Result<CollectionRestored, CollectionCopyError> {
        let CopyRestore {
            mode,
            day,
            folder,
            data_dir,
            dated: choice,
        } = restore;
        let not_found = || {
            tracing::info!(
                "Restore of the collection of {mode} from the backup {day} refused: it does not \
                 hold the collection"
            );
            Err(CollectionCopyError::NotFound {
                day: day.to_owned(),
            })
        };
        let Some(folder) = folder else {
            return not_found();
        };
        let copy = match self.copies.load_copy(&folder.join(COPY_FILE)) {
            LoadedCollection::Started(copy) => copy,
            LoadedCollection::NotStarted => return not_found(),
            LoadedCollection::Unreadable { reason } => {
                tracing::info!(
                    "Restore of the collection of {mode} from the backup {day} refused: the \
                     collection kept in it cannot be read: {reason}"
                );
                return Err(CollectionCopyError::Unreadable {
                    day: day.to_owned(),
                    reason,
                });
            }
        };
        let refused = |error: CollectionCopyError| {
            tracing::info!(
                "Restore of the collection of {mode} from the backup {day} refused: {error}"
            );
            Err(error)
        };
        let failed = |what: String| {
            tracing::error!(
                "Restore of the collection of {mode} from the backup {day} failed: {what}"
            );
        };
        let brought = self.brought_dated(mode, day, folder);
        let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        // the trophies are read under the lock: a scan adds one under it
        let kept_trophies = if brought.brings() {
            match self.dated.trophies(mode) {
                Ok(trophies) => trophies,
                Err(reason) => return refused(CollectionCopyError::TrophiesUnreadable(reason)),
            }
        } else {
            Vec::new()
        };
        let kept_count = kept_trophies.len();
        let trophies = merged_trophies(kept_trophies, &brought.trophies);
        let trophies_added = trophies.len() - kept_count;
        let decided = {
            let nothing = LoadedDatedCollection::Absent;
            // the one in progress matters only when something is brought
            let current = if brought.brings() {
                &known.dated_of(&*self.dated, mode).dated
            } else {
                &nothing
            };
            decide(
                &brought.dated,
                current,
                &trophies,
                &brought.trophies,
                choice,
            )
        };
        let Ok(decision) = decided else {
            return refused(CollectionCopyError::DatedChoiceRequired);
        };
        let catalogue = Catalogue::game(mode.game_kind);
        let kept = known.of(&*self.store, mode);
        let before = match &kept.collection {
            LoadedCollection::NotStarted => "not started".to_owned(),
            LoadedCollection::Started(collection) => {
                format!("{} finds", collection.found(catalogue))
            }
            LoadedCollection::Unreadable { .. } => "unreadable".to_owned(),
        };
        let name = format!("collection-{}", mode.backup_suffix());
        let (file, copied) = set_aside_in_free_file(data_dir, clock, &name, &|file| {
            self.copies.set_aside(mode, file)
        });
        let set_aside = match copied {
            Ok(set_aside) => set_aside.then(|| file.display().to_string()),
            Err(error) => {
                failed(format!(
                    "the current collection cannot be set aside in {}: {error}",
                    file.display()
                ));
                return Err(CollectionCopyError::NotSetAside(error.to_string()));
            }
        };
        let dated_set_aside = if decision.sets_aside() {
            let name = format!("dated-collection-{}", mode.backup_suffix());
            let (file, copied) = set_aside_in_free_file(data_dir, clock, &name, &|file| {
                self.dated.set_aside_dated(mode, file)
            });
            match copied {
                Ok(set_aside) => set_aside.then(|| file.display().to_string()),
                Err(error) => {
                    failed(format!(
                        "the dated collection in progress cannot be set aside in {}: {error}",
                        file.display()
                    ));
                    return Err(CollectionCopyError::DatedNotSetAside(error.to_string()));
                }
            }
        } else {
            None
        };
        if trophies_added > 0 {
            if let Err(error) = self.dated.save_trophies(mode, &trophies) {
                failed(format!("the trophies cannot be written: {error}"));
                return Err(CollectionCopyError::Unwritable(error.to_string()));
            }
            tracing::info!(
                "Trophies of {mode} restored from the backup {day}: {trophies_added} added"
            );
        }
        if let (LoadedDatedCollection::Kept(dated), true) = (brought.dated, decision.puts_back()) {
            if let Err(error) = self.dated.save_dated(mode, &dated) {
                failed(format!("the dated collection cannot be written: {error}"));
                return Err(CollectionCopyError::Unwritable(error.to_string()));
            }
            *known.dated_of(&*self.dated, mode) =
                KnownDated::read(LoadedDatedCollection::Kept(dated));
        } else if decision.removes() {
            if let Err(error) = self.dated.delete_dated(mode) {
                failed(format!(
                    "the dated collection in progress cannot be deleted: {error}"
                ));
                return Err(CollectionCopyError::Unwritable(error.to_string()));
            }
            *known.dated_of(&*self.dated, mode) = KnownDated::read(LoadedDatedCollection::Absent);
        }
        log_dated_outcome(
            mode,
            &format!("the backup {day}"),
            decision,
            dated_set_aside.as_deref(),
        );
        if let Err(error) = self.store.save(mode, &copy) {
            failed(format!("the collection cannot be written: {error}"));
            return Err(CollectionCopyError::Unwritable(error.to_string()));
        }
        let found = copy.found(catalogue);
        let started_at = copy.started_at();
        let kept = known.of(&*self.store, mode);
        kept.collection = LoadedCollection::Started(copy);
        kept.unsaved = false;
        let replaced = set_aside.as_ref().map_or_else(
            || "no collection replaced".to_owned(),
            |path| format!("the collection replaced set aside in {path}"),
        );
        tracing::info!(
            "Collection of {mode} restored from the backup {day}: {before} before, {found} finds \
             after; {replaced}"
        );
        Ok(CollectionRestored {
            day: day.to_owned(),
            started_at,
            found,
            set_aside,
            dated: decision.outcome,
            dated_set_aside,
            dated_won_as_trophy: decision.won_as_trophy,
            trophies_added,
        })
    }

    /// The dated collection and the trophies of `mode` that the backup `day` holds in its
    /// dated folder `folder`. What cannot be read is logged and not brought.
    fn brought_dated(&self, mode: GameMode, day: &str, folder: &Path) -> Brought {
        let dated = self.copies.load_dated_copy(&folder.join(DATED_COPY_FILE));
        if let LoadedDatedCollection::Unreadable { reason } = &dated {
            tracing::warn!(
                "The dated collection kept in the backup {day} cannot be read, it is not put \
                 back for {mode}: {reason}"
            );
        }
        let trophies = self
            .copies
            .load_trophies_copy(&folder.join(TROPHIES_COPY_FILE))
            .unwrap_or_else(|reason| {
                tracing::warn!(
                    "The trophies kept in the backup {day} cannot be read, none is added to \
                     those of {mode}: {reason}"
                );
                Vec::new()
            });
        Brought { dated, trophies }
    }
}

/// What a backup holds of the dated collections of a mode, besides its collection.
struct Brought {
    /// Its dated collection, absent when it holds none.
    dated: LoadedDatedCollection,
    /// Its trophies, none when it holds none or when they cannot be read.
    trophies: Vec<Trophy>,
}

impl Brought {
    /// Whether it brings a dated collection or trophies.
    fn brings(&self) -> bool {
        matches!(self.dated, LoadedDatedCollection::Kept(_)) || !self.trophies.is_empty()
    }
}

/// The last number a file set aside in a given second can take: past it, the refusal of the
/// store is answered, so that a store always answering that the file exists stops the loop.
const LAST_NUMBER: u32 = 100;

/// Sets aside with `copy` the file of a collection named `name` (`collection-ROTW`), replaced
/// or deleted now as `clock` dates it, in the data folder `data_dir`:
/// `set-aside/YYYYMMDD/<name>-HHMMSS.json`, at the local date and time of now. While `copy`
/// answers that the file exists, the next name is tried: `<name>-HHMMSS-2.json`, then `-3`…
/// up to `-100` ([`LAST_NUMBER`]). The file tried last, with what `copy` answered for it.
pub(crate) fn set_aside_in_free_file(
    data_dir: &Path,
    clock: &dyn Clock,
    name: &str,
    copy: &dyn Fn(&Path) -> io::Result<bool>,
) -> (PathBuf, io::Result<bool>) {
    let now = clock.local_date_time(clock.now());
    let folder = data_dir
        .join(SET_ASIDE_DIR)
        .join(format!("{:04}{:02}{:02}", now.year, now.month, now.day));
    let stem = format!("{name}-{:02}{:02}{:02}", now.hour, now.minute, now.second);
    let mut file = folder.join(format!("{stem}.json"));
    for number in 2..=LAST_NUMBER {
        match copy(&file) {
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                file = folder.join(format!("{stem}-{number}.json"));
            }
            copied => return (file, copied),
        }
    }
    let copied = copy(&file);
    (file, copied)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod dated_tests;
