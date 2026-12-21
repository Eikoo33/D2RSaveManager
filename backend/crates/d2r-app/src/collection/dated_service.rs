//! The use cases of the dated collections (Backlog task TASK-86), kept through the
//! `DatedCollectionStore` port: start the dated collection of the mode shown, record in the
//! dated collection of every mode what each scan saw, keep it as a trophy once complete, and
//! delete it. While the setting of the dated collections is off, the collection is paused and
//! records nothing; the first scan that reads every save after it is on again resumes it.

use std::path::Path;

use d2r_core::collection_catalogue::Catalogue;
use d2r_core::game_mode::GameMode;
use thiserror::Error;

use crate::backup::recorded_backups::ExclusiveWork;
use crate::collection::backup_copies::set_aside_in_free_file;
use crate::collection::collection_service::{
    CollectionError, CollectionService, KnownDated, Seen, chronicle_keys, held_entries, held_runes,
    recorded_runes,
};
use crate::collection::collection_store::LoadedCollection;
use crate::collection::collection_view::collection_view;
use crate::collection::dated_collection::{DatedCollection, DatedRecorded, SeenInMode};
use crate::collection::dated_store::{LoadedDatedCollection, keep_as_trophy};
use crate::collection::mode_collection::Sighting;
use crate::collection::start_snapshot::StartSnapshot;
use crate::models::collection::CollectionView;
use crate::models::dated_collections::{
    DatedCollectionDeleted, DatedCollectionState, DatedCollectionSummary, DatedCollections,
    TrophyEntry,
};
use crate::scan::snapshot::Snapshot;
use crate::time::timestamp::Timestamp;

/// Why a dated collection could not be started, deleted or shown. Its `Display` is an English
/// text for the logs.
#[derive(Debug, PartialEq, Error)]
pub enum DatedCollectionError {
    /// The setting of the dated collections is off.
    #[error("the dated collections are turned off")]
    TurnedOff,
    /// A dated collection of the mode is in progress, readable or not.
    #[error("a dated collection is in progress")]
    InProgress,
    /// The dated collection of the mode is complete, but not kept as a trophy yet.
    #[error("the dated collection is complete but not a trophy yet")]
    NotTrophyYet,
    /// A save of the mode cannot be read: its items would be missing from the snapshot.
    #[error("the save {save} cannot be read")]
    UnreadableSave {
        /// The first save that cannot be read: a character (`Lydia`, `Archive/Lydia`) or a
        /// shared stash (its file name).
        save: String,
    },
    /// The scan found no save of the mode.
    #[error("the game mode has no save")]
    NoSaves,
    /// The mode has no dated collection.
    #[error("there is no dated collection")]
    NotFound,
    /// The dated collection could not be set aside, for the reason given: nothing changed.
    #[error("the dated collection cannot be set aside: {0}")]
    NotSetAside(String),
    /// The dated collection could not be deleted, for the reason given: it stays.
    #[error("the dated collection cannot be deleted: {0}")]
    NotDeleted(String),
    /// The mode has no trophy started at the date asked.
    #[error("there is no trophy of that start date")]
    TrophyNotFound,
    /// The trophies of the mode cannot be read, for the reason given.
    #[error("the trophies cannot be read: {0}")]
    TrophiesUnreadable(String),
    /// The dated collection cannot be written, for the reason given.
    #[error("the dated collection cannot be written: {0}")]
    Unwritable(String),
    /// A backup or a work runs: the start or the deletion waits for its end.
    #[error(transparent)]
    Blocked(DatedBlocked),
}

/// A start or a deletion of a dated collection refused while a backup or a work runs. Its
/// `Display` is an English text for the logs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
#[error("{}", running_text(*running))]
pub struct DatedBlocked {
    /// What was asked.
    pub action: DatedAction,
    /// What runs: none for a backup.
    pub running: Option<ExclusiveWork>,
}

/// What the user asked of a dated collection, named by a refusal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DatedAction {
    /// Its start.
    Start,
    /// Its deletion.
    Deletion,
}

/// What runs, for the logs: a backup (`None`) or a work.
fn running_text(running: Option<ExclusiveWork>) -> &'static str {
    match running {
        None => "a backup is running",
        Some(ExclusiveWork::BackupDeletion) => "a backup deletion is running",
        Some(ExclusiveWork::CollectionRestore) => "a restore of the collection is running",
        Some(ExclusiveWork::DataImport) => "an import of the data is running",
    }
}

/// The refusal of `action` on the dated collection of `mode` while a backup (`None`) or a work
/// (`running`) runs, logged with what runs.
pub fn refused_while_running(
    mode: GameMode,
    action: DatedAction,
    running: Option<ExclusiveWork>,
) -> DatedCollectionError {
    let error = DatedCollectionError::Blocked(DatedBlocked { action, running });
    match action {
        DatedAction::Start => {
            tracing::info!("Start of a dated collection of {mode} refused: {error}");
        }
        DatedAction::Deletion => {
            tracing::info!("Deletion of the dated collection of {mode} refused: {error}");
        }
    }
    error
}

/// A dated collection deleted.
#[derive(Debug, PartialEq, Eq)]
pub struct DatedDeleted {
    /// Its finds of the catalogue, lost; none when it could not be read.
    pub found: Option<usize>,
    /// The file it was set aside in, none when it had no file.
    pub set_aside: Option<String>,
}

/// The dated collection of a mode, as the Collection tab lists it.
#[derive(Debug, PartialEq, Eq)]
pub enum DatedState {
    /// The mode has no dated collection.
    Absent,
    /// A dated collection is in progress.
    InProgress {
        /// When it started.
        started_at: Timestamp,
        /// Its finds of the catalogue.
        found: usize,
        /// Paused while the setting of the dated collections is off.
        paused: bool,
        /// When it was complete; none until then. A complete one waits for a scan made with
        /// the setting on to become a trophy.
        ended_at: Option<Timestamp>,
    },
    /// The dated collection is kept but cannot be read.
    Unreadable,
}

/// A trophy, as the Collection tab lists it.
#[derive(Debug, PartialEq, Eq)]
pub struct TrophySummary {
    /// When its dated collection started.
    pub started_at: Timestamp,
    /// When it was complete.
    pub ended_at: Timestamp,
    /// Its finds of the catalogue.
    pub found: usize,
}

/// The dated collections of a mode: the one in progress and the trophies.
#[derive(Debug, PartialEq, Eq)]
pub struct DatedOverview {
    /// Whether the setting of the dated collections is on. Off, the overview holds nothing.
    pub enabled: bool,
    /// The entries of the catalogue of the mode.
    pub total: usize,
    /// The dated collection in progress.
    pub dated: DatedState,
    /// The trophies, sorted by start date; why they cannot be read otherwise.
    pub trophies: Result<Vec<TrophySummary>, String>,
}

impl DatedOverview {
    /// The overview as the selector of the Collection tab lists it.
    pub fn listing(self) -> DatedCollections {
        let dated = match self.dated {
            DatedState::Absent => absent_or_unreadable(DatedCollectionState::None),
            DatedState::InProgress {
                started_at,
                found,
                paused,
                ended_at,
            } => DatedCollectionSummary {
                state: if ended_at.is_some() {
                    DatedCollectionState::Complete
                } else if paused {
                    DatedCollectionState::Paused
                } else {
                    DatedCollectionState::InProgress
                },
                started_at: Some(started_at),
                ended_at,
                found,
            },
            DatedState::Unreadable => absent_or_unreadable(DatedCollectionState::Unreadable),
        };
        let trophies_readable = self.trophies.is_ok();
        let trophies = self.trophies.unwrap_or_default().into_iter();
        DatedCollections {
            enabled: self.enabled,
            total: self.total,
            dated,
            trophies: trophies
                .map(|trophy| TrophyEntry {
                    started_at: trophy.started_at,
                    ended_at: trophy.ended_at,
                    found: trophy.found,
                })
                .collect(),
            trophies_readable,
        }
    }
}

/// A dated collection listed as `state`, without a date nor a find: none, or unreadable.
fn absent_or_unreadable(state: DatedCollectionState) -> DatedCollectionSummary {
    DatedCollectionSummary {
        state,
        started_at: None,
        ended_at: None,
        found: 0,
    }
}

impl From<DatedDeleted> for DatedCollectionDeleted {
    fn from(DatedDeleted { found, set_aside }: DatedDeleted) -> Self {
        DatedCollectionDeleted { found, set_aside }
    }
}

impl CollectionService<'_> {
    /// The dated collection of `mode` and its trophies, as they are now; nothing while the
    /// dated collections are off (the trophies are not even read).
    pub fn dated_overview(&self, mode: GameMode) -> DatedOverview {
        let catalogue = Catalogue::game(mode.game_kind);
        let total = catalogue.entries().len();
        if !self.dated_collections {
            return DatedOverview {
                enabled: false,
                total,
                dated: DatedState::Absent,
                trophies: Ok(Vec::new()),
            };
        }
        let dated = match &self.known().dated_of(self.dated, mode).dated {
            LoadedDatedCollection::Absent => DatedState::Absent,
            LoadedDatedCollection::Kept(dated) => DatedState::InProgress {
                started_at: dated.started_at(),
                found: dated.collection().found(catalogue),
                paused: dated.paused(),
                ended_at: dated.ended_at(),
            },
            LoadedDatedCollection::Unreadable { .. } => DatedState::Unreadable,
        };
        let trophies = self.dated.trophies(mode).map(|trophies| {
            trophies
                .iter()
                .map(|trophy| TrophySummary {
                    started_at: trophy.started_at(),
                    ended_at: trophy.ended_at(),
                    found: trophy.collection().found(catalogue),
                })
                .collect()
        });
        DatedOverview {
            enabled: true,
            total,
            dated,
            trophies,
        }
    }

    /// The dated collection of the mode of `snapshot` (the mode shown), as the Collection tab
    /// shows it with the items of `snapshot`. Records nothing. Refused while the dated
    /// collections are off.
    pub fn dated_view(&self, snapshot: &Snapshot) -> Result<CollectionView, DatedCollectionError> {
        if !self.dated_collections {
            return Err(DatedCollectionError::TurnedOff);
        }
        let loaded = match &self.known().dated_of(self.dated, snapshot.game_mode).dated {
            LoadedDatedCollection::Absent => return Err(DatedCollectionError::NotFound),
            LoadedDatedCollection::Kept(dated) => {
                LoadedCollection::Started(dated.collection().clone())
            }
            LoadedDatedCollection::Unreadable { reason } => LoadedCollection::Unreadable {
                reason: reason.clone(),
            },
        };
        Ok(collection_view(&loaded, snapshot, self.clock))
    }

    /// The trophy of the mode of `snapshot` started at `started_at`, as the Collection tab
    /// shows it with the items of `snapshot`. Refused while the dated collections are off.
    pub fn trophy_view(
        &self,
        snapshot: &Snapshot,
        started_at: Timestamp,
    ) -> Result<CollectionView, DatedCollectionError> {
        if !self.dated_collections {
            return Err(DatedCollectionError::TurnedOff);
        }
        let trophy = self
            .dated
            .trophies(snapshot.game_mode)
            .map_err(DatedCollectionError::TrophiesUnreadable)?
            .into_iter()
            .find(|trophy| trophy.started_at() == started_at)
            .ok_or(DatedCollectionError::TrophyNotFound)?;
        let loaded = LoadedCollection::Started(trophy.collection().clone());
        Ok(collection_view(&loaded, snapshot, self.clock))
    }

    /// Deletes the dated collection of `mode`, readable or not, after its file is set aside in
    /// the data folder `data_dir` (`set-aside/YYYYMMDD/dated-collection-<suffix>-HHMMSS.json`,
    /// numbered `-2`, `-3`… when that name is taken).
    /// The global collection and the other modes are unchanged. While the dated collections are
    /// turned off, only a dated collection that cannot be read is deleted.
    pub fn delete_dated(
        &self,
        mode: GameMode,
        data_dir: &Path,
    ) -> Result<DatedDeleted, DatedCollectionError> {
        let refused = |error: DatedCollectionError| {
            tracing::info!("Deletion of the dated collection of {mode} refused: {error}");
            Err(error)
        };
        let failed = |what: String| {
            tracing::error!("Deletion of the dated collection of {mode} failed: {what}");
        };
        let mut known = self.known();
        let kept = known.dated_of(self.dated, mode);
        // while turned off, only one that cannot be read can be deleted
        let unreadable = matches!(kept.dated, LoadedDatedCollection::Unreadable { .. });
        if !self.dated_collections && !unreadable {
            return refused(DatedCollectionError::TurnedOff);
        }
        let found = match &kept.dated {
            LoadedDatedCollection::Absent => return refused(DatedCollectionError::NotFound),
            LoadedDatedCollection::Kept(dated) => {
                Some(dated.collection().found(Catalogue::game(mode.game_kind)))
            }
            LoadedDatedCollection::Unreadable { .. } => None,
        };
        let name = format!("dated-collection-{}", mode.backup_suffix());
        let (file, copied) = set_aside_in_free_file(data_dir, self.clock, &name, &|file| {
            self.dated.set_aside_dated(mode, file)
        });
        let set_aside = match copied {
            Ok(set_aside) => set_aside.then(|| file.display().to_string()),
            Err(error) => {
                failed(format!(
                    "it cannot be set aside in {}: {error}",
                    file.display()
                ));
                return Err(DatedCollectionError::NotSetAside(error.to_string()));
            }
        };
        if let Err(error) = self.dated.delete_dated(mode) {
            failed(format!("it cannot be deleted: {error}"));
            return Err(DatedCollectionError::NotDeleted(error.to_string()));
        }
        kept.dated = LoadedDatedCollection::Absent;
        kept.unsaved = false;
        let lost = found.map_or_else(
            || "unreadable".to_owned(),
            |found| format!("{found} finds lost"),
        );
        let set_aside_in = set_aside.as_ref().map_or_else(
            || "nothing set aside".to_owned(),
            |path| format!("set aside in {path}"),
        );
        tracing::info!("Dated collection of {mode} deleted: {lost}; {set_aside_in}");
        Ok(DatedDeleted { found, set_aside })
    }

    /// Starts the dated collection of the mode shown by `snapshot`, dated now: its snapshot
    /// holds the identity of every complete item of the mode and the number of each rune.
    /// Returns its start date.
    pub fn start_dated(&self, snapshot: &Snapshot) -> Result<Timestamp, DatedCollectionError> {
        let mode = snapshot.game_mode;
        let refused = |error: DatedCollectionError| {
            tracing::info!("Start of a dated collection of {mode} refused: {error}");
            Err(error)
        };
        if !self.dated_collections {
            return refused(DatedCollectionError::TurnedOff);
        }
        let mut known = self.known();
        let kept = known.dated_of(self.dated, mode);
        match &kept.dated {
            LoadedDatedCollection::Absent => {}
            LoadedDatedCollection::Kept(dated) if dated.ended_at().is_some() => {
                return refused(DatedCollectionError::NotTrophyYet);
            }
            LoadedDatedCollection::Kept(_) | LoadedDatedCollection::Unreadable { .. } => {
                return refused(DatedCollectionError::InProgress);
            }
        }
        if let Some(save) = first_unreadable_save(snapshot) {
            return refused(DatedCollectionError::UnreadableSave { save });
        }
        if !snapshot.game_modes.contains(&mode) {
            return refused(DatedCollectionError::NoSaves);
        }
        let catalogue = Catalogue::game(mode.game_kind);
        let runes = held_runes(&held_entries(snapshot, catalogue));
        let identities = snapshot.identities.all.iter().copied();
        let started_at = self.clock.now();
        let dated = DatedCollection::start(started_at, StartSnapshot::new(identities, runes));
        self.write_dated(mode, &dated, false)
            .map_err(DatedCollectionError::Unwritable)?;
        tracing::info!(
            "Dated collection of {mode} started: {} items in its snapshot",
            dated.snapshot().identities().count()
        );
        kept.dated = LoadedDatedCollection::Kept(dated);
        kept.unsaved = false;
        Ok(started_at)
    }

    /// Records in the dated collection of `mode` what a scan ended at `at` saw of it (`seen`,
    /// only taken then), then writes it when it changed or when its last write failed:
    ///
    /// - the dated collections off, a collection in progress is paused from this scan;
    /// - on, a paused collection is resumed when the scan read every save of the mode;
    /// - on, a collection in progress records the scan as [`DatedCollection::record`] says.
    ///   A rune taken as made in the Horadric Cube is logged.
    ///
    /// Once written complete, and the dated collections on, the collection is kept as a trophy
    /// ([`keep_as_trophy`]), and forgotten.
    pub(super) fn record_dated<'a>(
        &self,
        mode: GameMode,
        at: Timestamp,
        seen: &dyn Fn() -> Seen<'a>,
    ) {
        let mut known = self.known();
        let kept = known.dated_of(self.dated, mode);
        let KnownDated {
            dated: LoadedDatedCollection::Kept(dated),
            unsaved,
            trophy_failing,
            resume_postponed,
        } = kept
        else {
            return;
        };
        let changed = if !self.dated_collections {
            pause(dated, mode, at)
        } else if dated.paused() {
            resume(dated, mode, at, &seen(), resume_postponed)
        } else {
            dated.ended_at().is_none() && record_seen_in(dated, mode, at, &seen())
        };
        if changed || *unsaved {
            *unsaved = self.write_dated(mode, dated, *unsaved).is_err();
        }
        if !self.dated_collections || *unsaved || dated.ended_at().is_none() {
            return;
        }
        let catalogue = Catalogue::game(mode.game_kind);
        let kept_as_trophy =
            keep_as_trophy(self.dated, mode, dated, *trophy_failing).unwrap_or(false);
        *trophy_failing = !kept_as_trophy;
        if kept_as_trophy {
            tracing::info!(
                "Dated collection of {mode} complete: kept as a trophy with {} finds",
                dated.collection().found(catalogue)
            );
            kept.dated = LoadedDatedCollection::Absent;
        }
    }

    /// The novelties of the dated collection of `mode` while the dated collections are on and
    /// the collection can be read; none otherwise.
    pub(super) fn dated_novelties(&self, mode: GameMode) -> Option<usize> {
        if !self.dated_collections {
            return None;
        }
        match &self.known().dated_of(self.dated, mode).dated {
            LoadedDatedCollection::Kept(dated) => Some(
                dated
                    .collection()
                    .novelties(Catalogue::game(mode.game_kind)),
            ),
            LoadedDatedCollection::Absent | LoadedDatedCollection::Unreadable { .. } => None,
        }
    }

    /// The user has seen the dated collection of `mode`, while the dated collections are on:
    /// none of its finds is a novelty any more. How many were; written only when there were
    /// some. When it cannot be written, its novelties stay.
    pub(super) fn mark_dated_seen(&self, mode: GameMode) -> Result<usize, CollectionError> {
        if !self.dated_collections {
            return Ok(0);
        }
        let mut known = self.known();
        let kept = known.dated_of(self.dated, mode);
        let LoadedDatedCollection::Kept(dated) = &kept.dated else {
            return Ok(0);
        };
        let cleared = dated
            .collection()
            .novelties(Catalogue::game(mode.game_kind));
        if cleared == 0 {
            return Ok(0);
        }
        let mut seen = dated.clone();
        seen.clear_novelties();
        self.write_dated(mode, &seen, false)
            .map_err(CollectionError::Unwritable)?;
        kept.dated = LoadedDatedCollection::Kept(seen);
        kept.unsaved = false;
        tracing::debug!("Dated collection of {mode}: {cleared} novelties seen");
        Ok(cleared)
    }

    /// Writes `dated` as the dated collection of `mode`; why it cannot be otherwise. A failure
    /// is logged as an error, unless the last write of a scan failed too (`failing`).
    fn write_dated(
        &self,
        mode: GameMode,
        dated: &DatedCollection,
        failing: bool,
    ) -> Result<(), String> {
        self.dated.save_dated(mode, dated).map_err(|error| {
            if failing {
                tracing::debug!("The dated collection of {mode} still cannot be written: {error}");
            } else {
                tracing::error!("The dated collection of {mode} cannot be written: {error}");
            }
            error.to_string()
        })
    }
}

/// Pauses the dated collection `dated` of `mode` from the scan ended at `at`, unless it is
/// complete or paused already. Whether it was paused now.
fn pause(dated: &mut DatedCollection, mode: GameMode, at: Timestamp) -> bool {
    let paused = dated.pause(at);
    if paused {
        tracing::info!(
            "Dated collection of {mode} paused: nothing found counts until the dated \
             collections are turned on again"
        );
    }
    paused
}

/// Resumes the paused dated collection `dated` of `mode` at the scan ended at `at`, when it
/// read every save of the mode (`seen`): every item the saves hold joins the snapshot, and
/// the runes held become the numbers kept. Otherwise the resume waits, logged as information
/// once, then as a debug line while it keeps waiting (`postponed`). Whether it was resumed.
fn resume(
    dated: &mut DatedCollection,
    mode: GameMode,
    at: Timestamp,
    seen: &Seen<'_>,
    postponed: &mut bool,
) -> bool {
    if !seen.every_save_read {
        if *postponed {
            tracing::debug!(
                "Resume of the dated collection of {mode} still postponed: a save of the mode \
                 cannot be read"
            );
        } else {
            tracing::info!(
                "Resume of the dated collection of {mode} postponed: a save of the mode cannot \
                 be read"
            );
        }
        *postponed = true;
        return false;
    }
    *postponed = false;
    let identities = seen.identities.all.iter().copied();
    let added = dated
        .resume(at, identities, held_runes(&seen.held))
        .unwrap_or_default();
    tracing::info!("Dated collection of {mode} resumed: {added} items added to its snapshot");
    true
}

/// Records in the dated collection `dated` of `mode` what a scan ended at `at` saw (`seen`):
/// the finds of its readable Chronicles, the entries of its complete items, and its runes when
/// every save was read. Logs the new finds, and each rune not found yet taken as made in the
/// Horadric Cube. Whether the collection changed.
fn record_seen_in(
    dated: &mut DatedCollection,
    mode: GameMode,
    at: Timestamp,
    seen: &Seen<'_>,
) -> bool {
    let catalogue = Catalogue::game(mode.game_kind);
    let chronicle: Vec<Sighting> = seen
        .chronicles
        .iter()
        .filter_map(|stash| stash.chronicle.as_ref().ok())
        .flat_map(|chronicle| chronicle_keys(chronicle, catalogue))
        .filter_map(|(find, key)| {
            key.map(|key| Sighting::chronicle(key, find.source, find.minutes))
        })
        .collect();
    let held = held_runes(&seen.held);
    recorded_runes(
        "Dated collection",
        dated.collection(),
        &held,
        seen.every_save_read,
        catalogue,
        mode,
    );
    let recorded = dated.record(
        &SeenInMode {
            at,
            chronicle: &chronicle,
            items: &seen.identities.held,
            runes: seen.every_save_read.then_some(&held),
        },
        catalogue,
    );
    if recorded.new_finds + recorded.updated > 0 {
        tracing::info!(
            "Dated collection of {mode}: {} new finds, {} updated from the Chronicle",
            recorded.new_finds,
            recorded.updated
        );
    }
    recorded != DatedRecorded::default()
}

/// The first save of the mode of `snapshot` that cannot be read, whole or one of its items:
/// a character by its identifier without the leading `/` of the saves folder (`Lydia`,
/// `Archive/Lydia`), then a shared stash by its file name.
fn first_unreadable_save(snapshot: &Snapshot) -> Option<String> {
    let characters = snapshot
        .characters
        .iter()
        .filter(|character| character.error.is_some())
        .map(|character| &character.id);
    let stashes = snapshot
        .stashes
        .iter()
        .filter(|stash| stash.error.is_some())
        .map(|stash| &stash.id);
    characters
        .chain(stashes)
        .next()
        .map(|id| id.trim_start_matches('/').to_owned())
}
