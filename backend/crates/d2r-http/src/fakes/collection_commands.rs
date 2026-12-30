//! The collections of the fake application: the commands received, the refusal and the
//! answers set by the tests.

use std::sync::Mutex;

use d2r_app::collection::backup_copies::CollectionCopyError;
use d2r_app::collection::catalogue_dto::CatalogueMatch;
use d2r_app::collection::collection_dto::{
    CollectionBackup, CollectionRestored, CollectionState, CollectionView, DatedOutcome,
    OriginLabels,
};
use d2r_app::collection::collection_service::CollectionError;
use d2r_app::collection::dated_collections_dto::{
    DatedCollectionDeleted, DatedCollectionStarted, DatedCollectionState, DatedCollectionSummary,
    DatedCollections,
};
use d2r_app::collection::dated_restore::DatedChoice;
use d2r_app::collection::dated_service::DatedCollectionError;
use d2r_app::inbound::CollectionCommands;
use d2r_app::time::timestamp::Timestamp;
use d2r_core::game_mode::GameMode;

use super::FakeApp;

/// A command of the collections received by the fake application.
#[derive(Debug, PartialEq)]
pub(crate) enum CollectionCommand {
    View,
    SearchCatalogue(String),
    MarkSeen,
    Novelties(GameMode),
    Copies,
    Restore(String, Option<DatedChoice>),
    DatedOverview,
    DatedView,
    TrophyView(Timestamp),
    StartDated,
    DeleteDated,
}

/// The answers of the collections, and the commands they received.
pub(crate) struct FakeCollections {
    /// Refusal of the next clearing of the novelties, none for a success.
    pub refusal: Mutex<Option<CollectionError>>,
    /// The collection answered, made anew at each read.
    pub view: fn() -> CollectionView,
    /// The entries of the catalogue found by a search, made anew at each search.
    pub catalogue: fn() -> Vec<CatalogueMatch>,
    /// The novelties cleared by the next clearing.
    pub seen: usize,
    /// The novelties of each mode, none for the others.
    pub novelties: Vec<(GameMode, usize)>,
    /// Refusal of the next listing or restore of the copies, none for a success.
    pub copy_refusal: Mutex<Option<CollectionCopyError>>,
    /// The copies listed.
    pub copies: Vec<CollectionBackup>,
    /// Refusal of the next command of the dated collections, none for a success.
    pub dated_refusal: Mutex<Option<DatedCollectionError>>,
    /// The dated collections listed, made anew at each read.
    pub overview: fn() -> DatedCollections,
    /// The finds lost by the next deletion of the dated collection, none when it could not be
    /// read.
    pub deleted_found: Option<usize>,
    /// Each command received.
    pub received: Mutex<Vec<CollectionCommand>>,
}

impl Default for FakeCollections {
    /// The collection of the default mode not started, no novelty.
    fn default() -> Self {
        FakeCollections {
            refusal: Mutex::default(),
            view: not_started,
            catalogue: Vec::new,
            seen: 0,
            novelties: Vec::new(),
            copy_refusal: Mutex::default(),
            copies: Vec::new(),
            dated_refusal: Mutex::default(),
            overview: no_dated_collection,
            deleted_found: Some(12),
            received: Mutex::default(),
        }
    }
}

/// The collection of the default mode, not started, without its categories.
pub(crate) fn not_started() -> CollectionView {
    CollectionView {
        game_mode: GameMode::default(),
        state: CollectionState::NotStarted,
        started_at: None,
        found: 0,
        total: 0,
        novelties: 0,
        origin_labels: OriginLabels {
            chronicle: "Chronicle",
            scan: "Scan",
            found_before: "Found before",
        },
        categories: Vec::new(),
        last_finds: Vec::new(),
        progress: Vec::new(),
    }
}

/// The dated collections of the default mode: none in progress, no trophy.
pub(crate) fn no_dated_collection() -> DatedCollections {
    DatedCollections {
        enabled: true,
        total: 0,
        dated: DatedCollectionSummary {
            state: DatedCollectionState::None,
            started_at: None,
            ended_at: None,
            found: 0,
        },
        trophies: Vec::new(),
        trophies_readable: true,
    }
}

impl FakeCollections {
    /// Records `command`, then answers `answer` unless a refusal was set.
    fn command<T>(&self, command: CollectionCommand, answer: T) -> Result<T, CollectionError> {
        self.received.lock().unwrap().push(command);
        self.refusal.lock().unwrap().take().map_or(Ok(answer), Err)
    }

    /// Records `command`, then answers `answer` unless a refusal of the dated collections was
    /// set.
    fn dated_command<T>(
        &self,
        command: CollectionCommand,
        answer: T,
    ) -> Result<T, DatedCollectionError> {
        self.received.lock().unwrap().push(command);
        self.dated_refusal
            .lock()
            .unwrap()
            .take()
            .map_or(Ok(answer), Err)
    }

    /// Records `command`, then answers `answer` unless a refusal of the copies was set.
    fn copy_command<T>(
        &self,
        command: CollectionCommand,
        answer: T,
    ) -> Result<T, CollectionCopyError> {
        self.received.lock().unwrap().push(command);
        self.copy_refusal
            .lock()
            .unwrap()
            .take()
            .map_or(Ok(answer), Err)
    }
}

impl CollectionCommands for FakeApp {
    fn collection(&self) -> CollectionView {
        let collections = &self.collections;
        collections
            .received
            .lock()
            .unwrap()
            .push(CollectionCommand::View);
        (collections.view)()
    }

    fn search_catalogue(&self, text: &str) -> Vec<CatalogueMatch> {
        let collections = &self.collections;
        collections
            .received
            .lock()
            .unwrap()
            .push(CollectionCommand::SearchCatalogue(text.to_owned()));
        (collections.catalogue)()
    }

    fn mark_collection_seen(&self) -> Result<usize, CollectionError> {
        let collections = &self.collections;
        collections.command(CollectionCommand::MarkSeen, collections.seen)
    }

    fn collection_novelties(&self, mode: GameMode) -> usize {
        let collections = &self.collections;
        collections
            .received
            .lock()
            .unwrap()
            .push(CollectionCommand::Novelties(mode));
        collections
            .novelties
            .iter()
            .find(|(of, _)| *of == mode)
            .map_or(0, |(_, novelties)| *novelties)
    }

    fn collection_copies(&self) -> Result<Vec<CollectionBackup>, CollectionCopyError> {
        let collections = &self.collections;
        collections.copy_command(CollectionCommand::Copies, collections.copies.clone())
    }

    /// The copy restored started at 5 with 12 finds, the collection replaced set aside; with a
    /// choice, its dated collection kept or replaced, and a trophy added.
    fn restore_collection(
        &self,
        day: &str,
        dated: Option<DatedChoice>,
    ) -> Result<CollectionRestored, CollectionCopyError> {
        let (outcome, dated_set_aside, trophies_added) = match dated {
            None => (DatedOutcome::None, None, 0),
            Some(DatedChoice::Keep) => (DatedOutcome::Kept, None, 1),
            Some(DatedChoice::Replace) => (
                DatedOutcome::Replaced,
                Some(r"C:\data\set-aside\20261216\dated-collection-ROTW-143012.json".to_owned()),
                1,
            ),
        };
        let restored = CollectionRestored {
            day: day.to_owned(),
            started_at: Timestamp::from_millis(5),
            found: 12,
            set_aside: Some(r"C:\data\set-aside\20261216\collection-ROTW-143012.json".to_owned()),
            dated: outcome,
            dated_set_aside,
            dated_won_as_trophy: false,
            trophies_added,
        };
        self.collections
            .copy_command(CollectionCommand::Restore(day.to_owned(), dated), restored)
    }

    fn dated_overview(&self) -> DatedCollections {
        let collections = &self.collections;
        collections
            .received
            .lock()
            .unwrap()
            .push(CollectionCommand::DatedOverview);
        (collections.overview)()
    }

    fn dated_view(&self) -> Result<CollectionView, DatedCollectionError> {
        let collections = &self.collections;
        collections.dated_command(CollectionCommand::DatedView, (collections.view)())
    }

    fn trophy_view(&self, started_at: Timestamp) -> Result<CollectionView, DatedCollectionError> {
        let collections = &self.collections;
        let command = CollectionCommand::TrophyView(started_at);
        collections.dated_command(command, (collections.view)())
    }

    /// Started at 5.
    fn start_dated(&self) -> Result<DatedCollectionStarted, DatedCollectionError> {
        let started = DatedCollectionStarted {
            started_at: Timestamp::from_millis(5),
        };
        self.collections
            .dated_command(CollectionCommand::StartDated, started)
    }

    /// The finds of `deleted_found` lost, set aside in the data folder.
    fn delete_dated(&self) -> Result<DatedCollectionDeleted, DatedCollectionError> {
        let deleted = DatedCollectionDeleted {
            found: self.collections.deleted_found,
            set_aside: Some(
                r"C:\data\set-aside\20261216\dated-collection-ROTW-143012.json".to_owned(),
            ),
        };
        self.collections
            .dated_command(CollectionCommand::DeleteDated, deleted)
    }
}
