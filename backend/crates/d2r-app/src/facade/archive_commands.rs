//! The archive commands of the facade: characters moved between folders, and the folders of
//! the saves created, renamed and deleted.

use std::path::Path;

use crate::archive::archive_dto::MoveResult;
use crate::archive::{ArchiveError, CharacterRef};
use crate::inbound::ArchiveCommands;

use super::{AppFacade, Ports};

impl<P: Ports> ArchiveCommands for AppFacade<P> {
    fn move_characters(
        &self,
        saves_dir: &Path,
        characters: &[CharacterRef],
        target: &str,
        create_target: bool,
        force: bool,
    ) -> Result<Vec<MoveResult>, ArchiveError> {
        self.archive
            .move_characters(saves_dir, characters, target, create_target, force)
    }

    fn create_folder(&self, saves_dir: &Path, name: Option<&str>) -> Result<(), ArchiveError> {
        self.archive.create_folder(saves_dir, name)
    }

    fn rename_folder(
        &self,
        saves_dir: &Path,
        name: &str,
        new_name: Option<&str>,
        force: bool,
    ) -> Result<(), ArchiveError> {
        self.archive.rename_folder(saves_dir, name, new_name, force)
    }

    fn delete_folder(&self, saves_dir: &Path, name: &str) -> Result<(), ArchiveError> {
        let other_modes_only = self
            .snapshot_of(&self.settings.current())
            .holds_only_other_modes(name);
        self.archive
            .delete_folder(saves_dir, name, other_modes_only)
    }
}
