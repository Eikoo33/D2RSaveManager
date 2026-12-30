//! The commands of the collections (`CollectionService`), on the collection of the mode shown
//! by the last scan of the saves folder of the settings: the collection read, its catalogue
//! searched by name, its novelties counted and cleared once seen, its copies in the backups
//! listed and restored; its dated collection started, shown and deleted, and its trophies shown.

use d2r_core::game_mode::GameMode;

use crate::collection::backup_copies::CollectionCopyError;
use crate::collection::catalogue_dto::CatalogueMatch;
use crate::collection::collection_dto::{CollectionBackup, CollectionRestored, CollectionView};
use crate::collection::collection_service::CollectionError;
use crate::collection::dated_collections_dto::{
    DatedCollectionDeleted, DatedCollectionStarted, DatedCollections,
};
use crate::collection::dated_restore::DatedChoice;
use crate::collection::dated_service::DatedCollectionError;
use crate::time::timestamp::Timestamp;

/// The collections, as their inbound adapters command them.
pub trait CollectionCommands {
    /// The collection of the mode shown, as the Collection tab shows it with the items of the
    /// last scan. Records nothing.
    fn collection(&self) -> CollectionView;

    /// The entries of the catalogue of the mode shown whose name, in the language of the items,
    /// matches `text`, owned or not, each with its number of copies in the last scan and its
    /// state in the collection. Records nothing.
    fn search_catalogue(&self, text: &str) -> Vec<CatalogueMatch>;

    /// The user has seen the collection of the mode shown: none of its finds is a novelty any
    /// more. Returns how many were, 0 when it is not started.
    fn mark_collection_seen(&self) -> Result<usize, CollectionError>;

    /// Number of novelties of the collection of `mode`, 0 when it is not started: read from
    /// memory once the collection was read.
    fn collection_novelties(&self, mode: GameMode) -> usize;

    /// The copies of the collection of the mode shown that the backups of the folder of the
    /// copies of the settings hold, newest first; none when no folder of the copies is set or
    /// found.
    fn collection_copies(&self) -> Result<Vec<CollectionBackup>, CollectionCopyError>;

    /// Replaces the collection of the mode shown by its copy in the backup `day`, the current
    /// one set aside in the data folder first, then puts back the trophies and the dated
    /// collection of the backup, the dated collection as the user chose (`dated`) when another
    /// one is in progress. Refused while a backup, the writes of an import or another restore
    /// run, for a copy unknown or unreadable, without a choice when one is needed, and when
    /// what is replaced cannot be set aside or the copy written.
    fn restore_collection(
        &self,
        day: &str,
        dated: Option<DatedChoice>,
    ) -> Result<CollectionRestored, CollectionCopyError>;

    /// The dated collection of the mode shown and its trophies, for the selector of the
    /// Collection tab; nothing while the setting of the dated collections is off.
    fn dated_overview(&self) -> DatedCollections;

    /// The dated collection of the mode shown, as the Collection tab shows it with the items
    /// of the last scan. Refused when there is none, and while the setting is off.
    fn dated_view(&self) -> Result<CollectionView, DatedCollectionError>;

    /// The trophy of the mode shown started at `started_at`, as the Collection tab shows it.
    /// Refused when there is none, when the trophies cannot be read, and while the setting is
    /// off.
    fn trophy_view(&self, started_at: Timestamp) -> Result<CollectionView, DatedCollectionError>;

    /// Starts the dated collection of the mode shown, now. Refused while the setting is off,
    /// while one is in progress or complete, and while a save of the mode cannot be read.
    fn start_dated(&self) -> Result<DatedCollectionStarted, DatedCollectionError>;

    /// Deletes the dated collection of the mode shown, readable or not, set aside first in
    /// the data folder. Refused when there is none, and while the setting is off.
    fn delete_dated(&self) -> Result<DatedCollectionDeleted, DatedCollectionError>;
}
