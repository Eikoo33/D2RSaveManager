//! The copies of the collection of a game mode that the backups made (`collection.json` of its
//! dated folders, `backup::collection_copies`): listed, and one of them restored in place of
//! the collection of its mode. The collection replaced is set aside in the data folder first.

use std::path::{Path, PathBuf};
use std::sync::PoisonError;

use d2r_core::collection_catalogue::Catalogue;
use d2r_core::game_mode::GameMode;
use thiserror::Error;

use crate::backup::collection_copies::COPY_FILE;
use crate::backup::copies::DatedFolder;
use crate::backup::recorded_backups::ExclusiveWork;
use crate::backup::restore::SET_ASIDE_DIR;
use crate::collection::collection_service::SharedCollections;
use crate::collection::collection_store::LoadedCollection;
use crate::collection::copy_store::CollectionCopyStore;
use crate::models::collection::{CollectionBackup, CollectionRestored};
use crate::save_store::SaveStoreError;
use crate::time::clock::Clock;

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
    /// The collection restored could not be written, for the reason given.
    #[error("the collection cannot be written: {0}")]
    Unwritable(String),
    /// The folder of the copies could not be listed.
    #[error(transparent)]
    Store(#[from] SaveStoreError),
}

/// The copies of the collection of `mode` that `copies` reads in the dated folders `folders` of
/// that mode, in their order: a folder without a copy is left out.
pub fn list_copies(
    copies: &dyn CollectionCopyStore,
    folders: Vec<DatedFolder>,
    mode: GameMode,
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
            Some(CollectionBackup {
                day: folder.day,
                date: folder.date,
                readable: started_at.is_some(),
                started_at,
                found,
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
    /// Replaces the collection of `restore.mode` by its copy in the backup `restore.day`, the
    /// collection held in memory too. Refused when there is no such copy or when it cannot be
    /// read. The file of the current collection, if there is one, is first copied to
    /// `<data folder>/set-aside/YYYYMMDD/collection-<suffix>-HHMMSS.json` (local date and time
    /// of `clock`); when it cannot be, nothing changes.
    pub fn restore_copy(
        &self,
        clock: &dyn Clock,
        restore: CopyRestore<'_>,
    ) -> Result<CollectionRestored, CollectionCopyError> {
        let CopyRestore {
            mode, day, folder, ..
        } = restore;
        let copy = match folder.map(|folder| self.copies.load_copy(&folder.join(COPY_FILE))) {
            Some(LoadedCollection::Started(copy)) => copy,
            None | Some(LoadedCollection::NotStarted) => {
                tracing::info!(
                    "Restore of the collection of {mode} from the backup {day} refused: it does \
                     not hold the collection"
                );
                return Err(CollectionCopyError::NotFound {
                    day: day.to_owned(),
                });
            }
            Some(LoadedCollection::Unreadable { reason }) => {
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
        let failed = |what: String| {
            tracing::error!(
                "Restore of the collection of {mode} from the backup {day} failed: {what}"
            );
        };
        let catalogue = Catalogue::game(mode.game_kind);
        let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        let kept = known.of(&*self.store, mode);
        let before = match &kept.collection {
            LoadedCollection::NotStarted => "not started".to_owned(),
            LoadedCollection::Started(collection) => {
                format!("{} finds", collection.found(catalogue))
            }
            LoadedCollection::Unreadable { .. } => "unreadable".to_owned(),
        };
        let name = format!("collection-{}", mode.backup_suffix());
        let file = set_aside_file(restore.data_dir, clock, &name);
        let set_aside = match self.copies.set_aside(mode, &file) {
            Ok(set_aside) => set_aside.then(|| file.display().to_string()),
            Err(error) => {
                failed(format!(
                    "the current collection cannot be set aside in {}: {error}",
                    file.display()
                ));
                return Err(CollectionCopyError::NotSetAside(error.to_string()));
            }
        };
        if let Err(error) = self.store.save(mode, &copy) {
            failed(format!("the collection cannot be written: {error}"));
            return Err(CollectionCopyError::Unwritable(error.to_string()));
        }
        let found = copy.found(catalogue);
        let started_at = copy.started_at();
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
        })
    }
}

/// Where the file of a collection named `name` (`collection-ROTW`), replaced or deleted now
/// as `clock` dates it, is set aside in the data folder `data_dir`:
/// `set-aside/YYYYMMDD/<name>-HHMMSS.json`, at the local date and time of now.
pub(super) fn set_aside_file(data_dir: &Path, clock: &dyn Clock, name: &str) -> PathBuf {
    let now = clock.local_date_time(clock.now());
    data_dir
        .join(SET_ASIDE_DIR)
        .join(format!("{:04}{:02}{:02}", now.year, now.month, now.day))
        .join(format!(
            "{name}-{:02}{:02}{:02}.json",
            now.hour, now.minute, now.second
        ))
}

#[cfg(test)]
mod tests;
