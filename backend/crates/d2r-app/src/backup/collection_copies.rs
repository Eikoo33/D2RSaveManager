//! Copy of the collection of a game mode into the dated folder of its mode, at each backup: the
//! collection as the application knows it, written as `collection.json` at the top of the
//! dated folder, in the format of the collections, through the `CollectionCopyStore` port. One
//! copy per day and per mode: the copy of the day is replaced when the collection changed
//! since. A collection not started is not copied; one that cannot be read is not copied
//! either, so that it never replaces the copy of the day.

use std::path::Path;

use d2r_core::game_mode::GameMode;

use crate::backup::{CopyFailure, CopyReport};
use crate::collection::collection_service::SharedCollections;
use crate::collection::collection_store::LoadedCollection;
use crate::time::clock::Clock;

/// Name of the copy of the collection in a dated folder.
pub const COPY_FILE: &str = "collection.json";

/// What the copy of the collection of a mode did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CollectionCopy {
    /// The collection is not started: nothing to copy.
    NotStarted,
    /// The collection cannot be read: not copied.
    Unreadable,
    /// The copy of the day was already the collection.
    Unchanged,
    /// The collection was copied.
    Copied,
    /// The copy failed.
    Failed,
}

impl CollectionCopy {
    /// Whether the copy fills the dated folder: the collection is started and readable.
    pub(crate) fn fills_folder(self) -> bool {
        matches!(
            self,
            CollectionCopy::Unchanged | CollectionCopy::Copied | CollectionCopy::Failed
        )
    }
}

/// Copies the collection of `mode`, as `collections` knows it (read with `clock`), into the
/// dated folder `target`, named `folder`, unless the copy there is already that collection;
/// counted in `report` as a file named `<folder>/collection.json`. An unreadable collection and
/// a copy that failed are logged.
pub(crate) fn copy_collection(
    collections: &SharedCollections,
    clock: &dyn Clock,
    mode: GameMode,
    target: &Path,
    folder: &str,
    report: &mut CopyReport,
) -> CollectionCopy {
    // only the global collection is read: the setting of the dated collections does not matter
    let collection = match collections.service(clock, false).current(mode) {
        LoadedCollection::NotStarted => return CollectionCopy::NotStarted,
        LoadedCollection::Unreadable { reason } => {
            tracing::warn!(
                "The collection of {mode} cannot be read, not copied to the backup {}: {reason}",
                target.display()
            );
            return CollectionCopy::Unreadable;
        }
        LoadedCollection::Started(collection) => collection,
    };
    let file = target.join(COPY_FILE);
    let name = format!("{folder}/{COPY_FILE}");
    if collections.copies.load_copy(&file) == LoadedCollection::Started(collection.clone()) {
        report.add_unchanged();
        return CollectionCopy::Unchanged;
    }
    match collections.copies.save_copy(&file, &collection) {
        Ok(size) => {
            report.add_copied(&name, size);
            CollectionCopy::Copied
        }
        Err(error) => {
            tracing::warn!(
                "The collection of {mode} could not be copied to the backup {}: {error}",
                target.display()
            );
            report.add_failed(CopyFailure {
                file: name,
                reason: error.to_string(),
                temporary_left: None,
            });
            CollectionCopy::Failed
        }
    }
}
