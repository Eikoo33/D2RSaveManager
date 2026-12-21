//! The archiving of the fake application: the commands received, and its answers set by the
//! tests.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use d2r_app::archive::archive_dto::MoveResult;
use d2r_app::archive::{ArchiveError, CharacterRef};
use d2r_app::inbound::ArchiveCommands;

use super::FakeApp;

/// An archiving command received by the fake application.
#[derive(Debug, PartialEq)]
pub(crate) enum ArchiveCommand {
    Move {
        saves_dir: PathBuf,
        characters: Vec<CharacterRef>,
        target: String,
        create_target: bool,
        force: bool,
    },
    CreateFolder {
        saves_dir: PathBuf,
        name: Option<String>,
    },
    RenameFolder {
        saves_dir: PathBuf,
        name: String,
        new_name: Option<String>,
        force: bool,
    },
    DeleteFolder {
        saves_dir: PathBuf,
        name: String,
    },
}

/// The answers of the archiving, and the commands it received.
#[derive(Default)]
pub(crate) struct FakeArchive {
    /// Characters answered by the next move.
    pub moved: Mutex<Vec<MoveResult>>,
    /// Refusal of the next command, none to carry it out.
    pub refusal: Mutex<Option<ArchiveError>>,
    /// Each command received, with the number of snapshots asked before it.
    pub received: Mutex<Vec<(ArchiveCommand, usize)>>,
}

impl FakeApp {
    /// Records `command`, then answers `done` unless a refusal was set.
    fn command<T>(&self, command: ArchiveCommand, done: T) -> Result<T, ArchiveError> {
        let snapshots = self.scanned_with.lock().unwrap().len();
        self.archive
            .received
            .lock()
            .unwrap()
            .push((command, snapshots));
        match self.archive.refusal.lock().unwrap().take() {
            Some(refusal) => Err(refusal),
            None => Ok(done),
        }
    }
}

impl ArchiveCommands for FakeApp {
    fn move_characters(
        &self,
        saves_dir: &Path,
        characters: &[CharacterRef],
        target: &str,
        create_target: bool,
        force: bool,
    ) -> Result<Vec<MoveResult>, ArchiveError> {
        let moved = std::mem::take(&mut *self.archive.moved.lock().unwrap());
        let command = ArchiveCommand::Move {
            saves_dir: saves_dir.to_path_buf(),
            characters: characters.to_vec(),
            target: target.to_owned(),
            create_target,
            force,
        };
        self.command(command, moved)
    }

    fn create_folder(&self, saves_dir: &Path, name: Option<&str>) -> Result<(), ArchiveError> {
        let command = ArchiveCommand::CreateFolder {
            saves_dir: saves_dir.to_path_buf(),
            name: name.map(str::to_owned),
        };
        self.command(command, ())
    }

    fn rename_folder(
        &self,
        saves_dir: &Path,
        name: &str,
        new_name: Option<&str>,
        force: bool,
    ) -> Result<(), ArchiveError> {
        let command = ArchiveCommand::RenameFolder {
            saves_dir: saves_dir.to_path_buf(),
            name: name.to_owned(),
            new_name: new_name.map(str::to_owned),
            force,
        };
        self.command(command, ())
    }

    fn delete_folder(&self, saves_dir: &Path, name: &str) -> Result<(), ArchiveError> {
        let command = ArchiveCommand::DeleteFolder {
            saves_dir: saves_dir.to_path_buf(),
            name: name.to_owned(),
        };
        self.command(command, ())
    }
}
