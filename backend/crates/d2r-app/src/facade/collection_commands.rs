//! The collection commands of the facade: the collection of the mode shown, the search of its
//! catalogue, its novelties, its copies in the backups and their restore, and its dated
//! collections.

use d2r_core::game_mode::GameMode;

use crate::backup::copies::{dated_folders, day_dir};
use crate::collection::backup_copies::{
    CollectionCopyError, CopyRestore, restore_refused_while_running,
};
use crate::collection::catalogue_dto::CatalogueMatch;
use crate::collection::collection_dto::{CollectionBackup, CollectionRestored, CollectionView};
use crate::collection::collection_service::{CollectionError, CollectionService};
use crate::collection::dated_collections_dto::{
    DatedCollectionDeleted, DatedCollectionStarted, DatedCollections,
};
use crate::collection::dated_restore::DatedChoice;
use crate::collection::dated_service::DatedCollectionError;
use crate::exclusive_work::ExclusiveWork;
use crate::inbound::CollectionCommands;
use crate::time::timestamp::Timestamp;

use super::{AppFacade, Ports, copies_dir};

impl<P: Ports> AppFacade<P> {
    /// The use cases of the collections, over their files and the collections known in
    /// memory.
    pub(super) fn collection_service(&self) -> CollectionService<'_> {
        self.collections
            .service(&self.clock, self.settings.current().dated_collections)
    }
}

impl<P: Ports> CollectionCommands for AppFacade<P> {
    fn collection(&self) -> CollectionView {
        let snapshot = self.snapshot_of(&self.settings.current());
        self.collection_service().view(&snapshot)
    }

    fn search_catalogue(&self, text: &str) -> Vec<CatalogueMatch> {
        let snapshot = self.snapshot_of(&self.settings.current());
        self.collection_service().search_catalogue(&snapshot, text)
    }

    fn mark_collection_seen(&self) -> Result<usize, CollectionError> {
        let mode = self.snapshot_of(&self.settings.current()).game_mode;
        self.collection_service().mark_seen(mode)
    }

    fn collection_novelties(&self, mode: GameMode) -> usize {
        self.collection_service().novelties(mode)
    }

    fn collection_copies(&self) -> Result<Vec<CollectionBackup>, CollectionCopyError> {
        let settings = self.settings.current();
        let Ok(copies_dir) = copies_dir(&settings) else {
            return Ok(Vec::new());
        };
        let mode = self.snapshot_of(&settings).game_mode;
        let folders = dated_folders(&self.saves, &copies_dir, mode)?;
        Ok(self.collections.list_copies(folders, mode))
    }

    /// Refused while a copy, a deletion of a backup, an import or another restore runs, the
    /// refusal naming it. A copy asked during the restore waits for its end.
    fn restore_collection(
        &self,
        day: &str,
        dated: Option<DatedChoice>,
    ) -> Result<CollectionRestored, CollectionCopyError> {
        let settings = self.settings.current();
        let mode = self.snapshot_of(&settings).game_mode;
        self.copies
            .unless_running(ExclusiveWork::CollectionRestore, || {
                let folder = copies_dir(&settings)
                    .ok()
                    .and_then(|dir| day_dir(&self.saves, &dir, day, mode).ok());
                self.collections.restore_copy(
                    &self.clock,
                    CopyRestore {
                        mode,
                        day,
                        folder: folder.as_deref(),
                        data_dir: &self.data_dir,
                        dated,
                    },
                )
            })
            .unwrap_or_else(|running| restore_refused_while_running(mode, day, running))
    }

    fn dated_overview(&self) -> DatedCollections {
        self.dated_collections().listing()
    }

    fn dated_view(&self) -> Result<CollectionView, DatedCollectionError> {
        self.dated_collection()
    }

    fn trophy_view(&self, started_at: Timestamp) -> Result<CollectionView, DatedCollectionError> {
        self.trophy(started_at)
    }

    fn start_dated(&self) -> Result<DatedCollectionStarted, DatedCollectionError> {
        let started_at = self.start_dated_collection()?;
        Ok(DatedCollectionStarted { started_at })
    }

    fn delete_dated(&self) -> Result<DatedCollectionDeleted, DatedCollectionError> {
        self.delete_dated_collection()
            .map(DatedCollectionDeleted::from)
    }
}
