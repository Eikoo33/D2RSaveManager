//! Port to the copies of the collections that the backups make, each a file in the format of
//! the collections; the adapter lives in `d2r-infra`.

use std::io;
use std::path::Path;

use crate::collection::collection_store::LoadedCollection;
use crate::collection::mode_collection::Collection;

/// Reading and writing of the copies of the collections.
pub trait CollectionCopyStore {
    /// The copy of a collection kept in the file `file`: `NotStarted` when there is no such
    /// file. Logs nothing.
    fn load_copy(&self, file: &Path) -> LoadedCollection;

    /// Writes `collection` into the file `file`, creating its folders; the file is written
    /// whole or not at all. The size of the file written, in bytes.
    fn save_copy(&self, file: &Path, collection: &Collection) -> io::Result<u64>;
}
