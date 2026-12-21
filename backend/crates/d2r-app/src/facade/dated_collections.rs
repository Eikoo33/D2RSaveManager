//! The public functions of the facade over the dated collections of the mode shown: started,
//! deleted and read, and the check that refuses a change while a backup or a work runs.

use crate::collection::collection_dto::CollectionView;
use crate::collection::dated_service::{
    DatedAction, DatedCollectionError, DatedDeleted, DatedOverview,
    refused_while_running as dated_refused_while_running,
};
use crate::time::timestamp::Timestamp;

use super::{AppFacade, Ports};

/// The dated collections of the mode shown (Backlog task TASK-86). The inbound port of the
/// collections gives them to the routes.
impl<P: Ports> AppFacade<P> {
    /// Starts the dated collection of the mode shown, over the saves as the scan reads them
    /// now; its start date. Refused while a backup, a backup deletion, a restore of the
    /// collection or an import of the data runs, the refusal naming it.
    pub fn start_dated_collection(&self) -> Result<Timestamp, DatedCollectionError> {
        self.unless_dated_blocked(DatedAction::Start)?;
        let snapshot = self.snapshot_of(&self.settings.current());
        self.collection_service().start_dated(&snapshot)
    }

    /// Deletes the dated collection of the mode shown, set aside first in the data folder.
    /// Refused while a backup or a work runs, as the start.
    pub fn delete_dated_collection(&self) -> Result<DatedDeleted, DatedCollectionError> {
        self.unless_dated_blocked(DatedAction::Deletion)?;
        let mode = self.settings.current().game_mode;
        self.collection_service().delete_dated(mode, &self.data_dir)
    }

    /// Refuses `action` on the dated collection of the mode shown while a backup or a work
    /// runs. A backup or a work that starts right after waits for the collections it changes.
    fn unless_dated_blocked(&self, action: DatedAction) -> Result<(), DatedCollectionError> {
        self.copies.idle().map_err(|running| {
            dated_refused_while_running(self.settings.current().game_mode, action, running)
        })
    }

    /// The dated collection in progress of the mode shown and its trophies.
    pub fn dated_collections(&self) -> DatedOverview {
        let mode = self.settings.current().game_mode;
        self.collection_service().dated_overview(mode)
    }

    /// The view of the dated collection of the mode shown.
    pub fn dated_collection(&self) -> Result<CollectionView, DatedCollectionError> {
        let snapshot = self.snapshot_of(&self.settings.current());
        self.collection_service().dated_view(&snapshot)
    }

    /// The view of the trophy of the mode shown started at `started_at`.
    pub fn trophy(&self, started_at: Timestamp) -> Result<CollectionView, DatedCollectionError> {
        let snapshot = self.snapshot_of(&self.settings.current());
        self.collection_service().trophy_view(&snapshot, started_at)
    }
}
