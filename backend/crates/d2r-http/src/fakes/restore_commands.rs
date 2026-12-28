//! The dated backups of the fake application: the commands received, and its answers set by
//! the tests.

use std::sync::Mutex;

use d2r_app::backup::restore::RestoreRequest;
use d2r_app::backup::restore_dto::{BackupCopy, RestoreResult};
use d2r_app::backup::restore_error::RestoreError;
use d2r_app::inbound::RestoreCommands;
use d2r_app::scan::read_queries;
use d2r_app::scan::saves_dto::{CharacterDetail, CharacterInfo};
use d2r_app::scan::sheet_choice::SheetChoice;
use d2r_app::scan::snapshot::Snapshot;

use super::FakeApp;

/// A command of the backups received by the fake application.
#[derive(Debug, PartialEq)]
pub(crate) enum RestoreCommand {
    /// [`RestoreCommands::backup_copies`].
    Copies,
    /// [`RestoreCommands::backup_characters`].
    Characters { day: String },
    /// [`RestoreCommands::backup_character`].
    Character {
        day: String,
        folder: String,
        name: String,
        choice: SheetChoice,
    },
    /// [`RestoreCommands::restore_character`].
    Restore {
        day: String,
        folder: Option<String>,
        name: String,
    },
    /// [`RestoreCommands::delete_backup`].
    Delete { day: String },
    /// [`RestoreCommands::open_backup_folder`].
    OpenFolder,
    /// [`RestoreCommands::open_backup_copy_folder`].
    OpenCopyFolder { day: String },
}

/// The answers of the backups, and the commands received.
pub(crate) struct FakeRestore {
    /// The dated backups listed.
    pub copies: Vec<BackupCopy>,
    /// What every backup holds.
    pub backup: Snapshot,
    /// Refusal of the next command, none to carry it out.
    pub refusal: Mutex<Option<RestoreError>>,
    /// Commands received, in their order.
    pub received: Mutex<Vec<RestoreCommand>>,
}

impl FakeRestore {
    /// No backup, each of them holding `backup`.
    pub(crate) fn new(backup: Snapshot) -> Self {
        FakeRestore {
            copies: Vec::new(),
            backup,
            refusal: Mutex::default(),
            received: Mutex::default(),
        }
    }

    /// Records `command`, then answers `done` unless a refusal was set.
    fn command<T>(
        &self,
        command: RestoreCommand,
        done: impl FnOnce() -> Result<T, RestoreError>,
    ) -> Result<T, RestoreError> {
        self.received.lock().unwrap().push(command);
        match self.refusal.lock().unwrap().take() {
            Some(refusal) => Err(refusal),
            None => done(),
        }
    }
}

impl RestoreCommands for FakeApp {
    fn backup_copies(&self) -> Result<Vec<BackupCopy>, RestoreError> {
        let restore = &self.restore;
        restore.command(RestoreCommand::Copies, || Ok(restore.copies.clone()))
    }

    fn backup_characters(&self, day: &str) -> Result<Vec<CharacterInfo>, RestoreError> {
        let restore = &self.restore;
        let command = RestoreCommand::Characters {
            day: day.to_owned(),
        };
        restore.command(command, || Ok(restore.backup.characters.clone()))
    }

    fn backup_character(
        &self,
        day: &str,
        folder: &str,
        name: &str,
        choice: &SheetChoice,
    ) -> Result<CharacterDetail, RestoreError> {
        let restore = &self.restore;
        let command = RestoreCommand::Character {
            day: day.to_owned(),
            folder: folder.to_owned(),
            name: name.to_owned(),
            choice: choice.clone(),
        };
        restore.command(command, || {
            read_queries::character(&restore.backup, folder, name, choice).map_err(|_| {
                RestoreError::CharacterNotFound {
                    name: name.to_owned(),
                    day: day.to_owned(),
                }
            })
        })
    }

    fn restore_character(
        &self,
        request: RestoreRequest<'_>,
    ) -> Result<RestoreResult, RestoreError> {
        let command = RestoreCommand::Restore {
            day: request.day.to_owned(),
            folder: request.folder.map(str::to_owned),
            name: request.name.to_owned(),
        };
        self.restore.command(command, || {
            Ok(RestoreResult {
                name: request.name.to_owned(),
                folder: request.folder.unwrap_or_default().to_owned(),
                replaced: true,
                set_aside: Some(format!(
                    r"C:\data\set-aside\20260101\{}-000000",
                    request.name
                )),
                files: vec![format!("{}.d2s", request.name)],
            })
        })
    }

    fn delete_backup(&self, day: &str) -> Result<(), RestoreError> {
        let command = RestoreCommand::Delete {
            day: day.to_owned(),
        };
        self.restore.command(command, || Ok(()))
    }

    fn open_backup_folder(&self) -> Result<(), RestoreError> {
        self.restore.command(RestoreCommand::OpenFolder, || Ok(()))
    }

    fn open_backup_copy_folder(&self, day: &str) -> Result<(), RestoreError> {
        let command = RestoreCommand::OpenCopyFolder {
            day: day.to_owned(),
        };
        self.restore.command(command, || Ok(()))
    }
}
