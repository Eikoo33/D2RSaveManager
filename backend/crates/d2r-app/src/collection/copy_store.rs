//! Port to the copies of the collections: those the backups make, each a file in the format of
//! the collections, and the file of a collection set aside before a restore replaces it; the
//! adapter lives in `d2r-infra`.

use std::io;
use std::path::Path;

use d2r_core::game_mode::GameMode;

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

    /// Copies the file of the collection of `mode`, as it is (readable or not), to the new
    /// file `to`, creating its folders; refused when `to` exists. Whether there was a file to
    /// copy: none when the collection of `mode` has no file.
    fn set_aside(&self, mode: GameMode, to: &Path) -> io::Result<bool>;
}
