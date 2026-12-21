//! Port to the copies of the collections: those the backups make, and the file of a collection
//! set aside before a restore replaces it; the adapter lives in `d2r-infra`. A backup holds
//! three copies per game mode, each in the format of the file it copies: the global
//! collection, the dated collection in progress and the trophies.

use std::io;
use std::path::Path;

use d2r_core::game_mode::GameMode;

use crate::collection::collection_store::LoadedCollection;
use crate::collection::dated_collection::DatedCollection;
use crate::collection::dated_store::LoadedDatedCollection;
use crate::collection::mode_collection::Collection;
use crate::collection::trophy::Trophy;

/// Name of the copy of the collection in a dated folder.
pub const COPY_FILE: &str = "collection.json";

/// Name of the copy of the dated collection in a dated folder.
pub const DATED_COPY_FILE: &str = "collection-dated.json";

/// Name of the copy of the trophies in a dated folder.
pub const TROPHIES_COPY_FILE: &str = "collection-trophies.json";

/// Reading and writing of the copies of the collections.
pub trait CollectionCopyStore {
    /// The copy of a collection kept in the file `file`: `NotStarted` when there is no such
    /// file. Logs nothing.
    fn load_copy(&self, file: &Path) -> LoadedCollection;

    /// Writes `collection` into the file `file`, creating its folders; the file is written
    /// whole or not at all. The size of the file written, in bytes.
    fn save_copy(&self, file: &Path, collection: &Collection) -> io::Result<u64>;

    /// The copy of a dated collection kept in the file `file`: `Absent` when there is no such
    /// file. Logs nothing.
    fn load_dated_copy(&self, file: &Path) -> LoadedDatedCollection;

    /// Writes `dated` into the file `file`, creating its folders; the file is written whole or
    /// not at all. The size of the file written, in bytes.
    fn save_dated_copy(&self, file: &Path, dated: &DatedCollection) -> io::Result<u64>;

    /// The copy of trophies kept in the file `file`, sorted by start date: none when there is
    /// no such file; why it cannot be read otherwise. Logs nothing.
    fn load_trophies_copy(&self, file: &Path) -> Result<Vec<Trophy>, String>;

    /// Writes `trophies` into the file `file`, creating its folders; the file is written whole
    /// or not at all. The size of the file written, in bytes.
    fn save_trophies_copy(&self, file: &Path, trophies: &[Trophy]) -> io::Result<u64>;

    /// Copies the file of the collection of `mode`, as it is (readable or not), to the new
    /// file `to`, creating its folders; refused with
    /// `io::ErrorKind::AlreadyExists` when `to` exists. Whether there was a file to
    /// copy: none when the collection of `mode` has no file.
    fn set_aside(&self, mode: GameMode, to: &Path) -> io::Result<bool>;
}
