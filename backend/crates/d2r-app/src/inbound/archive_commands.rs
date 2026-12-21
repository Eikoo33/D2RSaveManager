//! The archiving commands of the application facade (`ArchiveService`): moves of characters
//! and archive folders created, renamed and deleted. Each command forgets the snapshot of the
//! saves once the disk changed, so that the folders read afterwards are the new ones.

use std::path::Path;

use crate::archive::archive_dto::MoveResult;
use crate::archive::{ArchiveError, CharacterRef};

/// The archiving, as the routes command it.
pub trait ArchiveCommands {
    /// Moves `characters` to the folder `target` (blank for the active characters) of the
    /// saves folder `saves_dir`, creating it if `create_target`; refused while the game runs
    /// unless `force`.
    fn move_characters(
        &self,
        saves_dir: &Path,
        characters: &[CharacterRef],
        target: &str,
        create_target: bool,
        force: bool,
    ) -> Result<Vec<MoveResult>, ArchiveError>;

    /// Creates the archive folder `name` (none if the request had none) of `saves_dir`.
    fn create_folder(&self, saves_dir: &Path, name: Option<&str>) -> Result<(), ArchiveError>;

    /// Renames the archive folder `name` of `saves_dir` to `new_name` (none if the request
    /// had none); refused while the game runs unless `force`.
    fn rename_folder(
        &self,
        saves_dir: &Path,
        name: &str,
        new_name: Option<&str>,
        force: bool,
    ) -> Result<(), ArchiveError>;

    /// Deletes the archive folder `name` of `saves_dir`, which must be empty.
    fn delete_folder(&self, saves_dir: &Path, name: &str) -> Result<(), ArchiveError>;
}
