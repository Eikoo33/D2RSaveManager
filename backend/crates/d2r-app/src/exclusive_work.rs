//! The works done while no copy of the saves runs ([`ExclusiveWork`]): each one names what holds
//! the copies when another work or a copy is refused.

/// A work done while no copy runs: no copy nor other such work runs meanwhile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExclusiveWork {
    /// The deletion of a backup by the user.
    BackupDeletion,
    /// The restore of a copy of the collection of a game mode.
    CollectionRestore,
    /// The writes of an import of the data.
    DataImport,
}
