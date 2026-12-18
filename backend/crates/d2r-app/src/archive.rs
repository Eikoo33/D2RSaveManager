//! Archiving of the characters: all the files of a
//! character move together between the root of the saves (seen by the game) and the archive
//! folders (ignored by the game), and the archive folders are created, renamed and deleted.
//! No file is ever overwritten nor deleted (`RG-ARC-01` to `RG-ARC-05`).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use d2r_core::save_files::{FolderNameError, base_name, extension, validate_folder_name};
use thiserror::Error;

use crate::backup::game_process::GameProbe;
use crate::error_chain::ErrorChain;
use crate::models::archive::MoveResult;
use crate::save_store::{SaveStore, SaveStoreError, SaveWriter};
use crate::saves_write_lock::SavesWriteLock;
use crate::scan::library::SaveLibrary;
use crate::scan::save_files::{character_files, eq_ignore_case, exists, file_name, resolve_folder};
use crate::time::clock::Clock;

/// A character to move: its folder (none or blank for the active characters) and its name.
#[derive(Clone, Debug, PartialEq)]
pub struct CharacterRef {
    /// Archive folder, none or blank for the active characters.
    pub folder: Option<String>,
    /// Name of the character (base name of its files).
    pub name: String,
}

/// Why an archiving operation was refused or failed. Each variant carries what the inbound
/// adapters need to write the message in their own language; its `Display` is an English text
/// for the logs, which does not repeat the wrapped error given by `source()`.
#[derive(Debug, PartialEq, Error)]
pub enum ArchiveError {
    /// The game is running, and the operation was not forced.
    #[error("the game is running")]
    GameRunning,
    /// The folder of the saves is not a folder.
    #[error("saves folder not found: {}", dir.display())]
    SavesDirNotFound {
        /// Folder of the saves.
        dir: PathBuf,
    },
    /// A folder name is invalid.
    #[error("refused folder name")]
    FolderName(#[from] FolderNameError),
    /// The archive folder does not exist.
    #[error("archive folder '{name}' not found")]
    FolderNotFound {
        /// Name of the folder, as given.
        name: String,
    },
    /// The target folder of a move could not be created.
    #[error("cannot create the target folder")]
    CannotCreateFolder(#[source] SaveStoreError),
    /// The character is already in the target folder.
    #[error("{name} is already in the target folder")]
    SameFolder {
        /// Name of the character.
        name: String,
    },
    /// The folder holds no save (`.d2s`) of the character.
    #[error("no save of {name} in the folder")]
    CharacterNotFound {
        /// Name of the character.
        name: String,
    },
    /// The target folder already holds a save of a character of the same name, regardless of
    /// case: the move would make a second copy of it.
    #[error("{name} is already in the folder '{folder}'")]
    AlreadyInFolder {
        /// Name of the character.
        name: String,
        /// Target folder, empty for the active characters.
        folder: String,
    },
    /// The target folder already holds a file of the character, other than its save.
    #[error("the folder '{folder}' already holds {file}, a file of {name}")]
    FileExists {
        /// Name of the file, as found in the target folder.
        file: String,
        /// Name of the character.
        name: String,
        /// Target folder, empty for the active characters.
        folder: String,
    },
    /// A move failed: the files already moved were put back.
    #[error("move interrupted, the files already moved were put back")]
    MoveInterrupted(#[source] SaveStoreError),
    /// The new archive folder already exists.
    #[error("archive folder '{name}' already exists")]
    FolderExists {
        /// Name of the folder, as given.
        name: String,
    },
    /// Only an empty folder can be deleted.
    #[error("archive folder '{name}' is not empty")]
    FolderNotEmpty {
        /// Name of the folder, as given.
        name: String,
    },
    /// The folder looks empty in the game mode shown, but holds saves of other game modes:
    /// only an empty folder can be deleted.
    #[error("archive folder '{name}' holds saves of other game modes")]
    FolderHoldsOtherModes {
        /// Name of the folder, as given.
        name: String,
    },
    /// The store could not list, create, move or delete an entry.
    #[error("the saves folder could not be read or changed")]
    Store(#[from] SaveStoreError),
}

/// What must forget its snapshot once the saves changed on the disk.
pub trait Invalidate {
    /// Forgets the snapshot: the next access scans again.
    fn invalidate(&self);
}

impl<T: Invalidate + ?Sized> Invalidate for &T {
    fn invalidate(&self) {
        (**self).invalidate();
    }
}

/// A library shared between several services is invalidated through the share.
impl<T: Invalidate + ?Sized> Invalidate for Arc<T> {
    fn invalidate(&self) {
        (**self).invalidate();
    }
}

impl<S: SaveStore, C: Clock> Invalidate for SaveLibrary<S, C> {
    fn invalidate(&self) {
        SaveLibrary::invalidate(self);
    }
}

/// Archiving through the store `store`, refused while the game seen by `game` runs, and
/// invalidating `library` once the disk changed. Its operations run one at a time, and never
/// during another write of the saves sharing its lock `writes`.
pub struct ArchiveService<S, G, L> {
    store: S,
    game: G,
    library: L,
    /// Held during an operation, shared with the other services that write the saves: two
    /// writes never overlap.
    writes: SavesWriteLock,
}

impl<S: SaveWriter, G: GameProbe, L: Invalidate> ArchiveService<S, G, L> {
    /// The archiving of the saves of `store`, its writes under the shared lock `writes`.
    pub fn new(store: S, game: G, library: L, writes: SavesWriteLock) -> Self {
        ArchiveService {
            store,
            game,
            library,
            writes,
        }
    }

    /// Moves the files of `characters` to the folder `target` (blank for the active
    /// characters) of the saves folder `saves_dir`, creating it if `create_target`. Refused
    /// while the game runs unless `force`. Every character is checked before the first move.
    pub fn move_characters(
        &self,
        saves_dir: &Path,
        characters: &[CharacterRef],
        target: &str,
        create_target: bool,
        force: bool,
    ) -> Result<Vec<MoveResult>, ArchiveError> {
        let _writes = self.writes.hold();
        self.ensure_game_stopped(force)?;
        let root = self.root(saves_dir)?;
        let target_dir = resolve_folder(root, Some(target))?;
        if !self.store.is_directory(&target_dir) {
            if !create_target {
                return Err(ArchiveError::FolderNotFound {
                    name: target.to_owned(),
                });
            }
            self.store
                .create_folder(&target_dir)
                .map_err(ArchiveError::CannotCreateFolder)?;
        }
        // checks of every character, before any move
        let plans = characters
            .iter()
            .map(|character| self.plan(root, character, &target_dir))
            .collect::<Result<Vec<_>, _>>()?;
        let moved = characters
            .iter()
            .zip(plans)
            .map(|(character, files)| self.move_character(character, files, &target_dir, target))
            .collect();
        self.library.invalidate();
        moved
    }

    /// Creates the archive folder `name` in the saves folder `saves_dir`.
    pub fn create_folder(&self, saves_dir: &Path, name: Option<&str>) -> Result<(), ArchiveError> {
        let _writes = self.writes.hold();
        let dir = self.archive_folder(saves_dir, name)?;
        if exists(&self.store, &dir) {
            return Err(ArchiveError::FolderExists {
                name: name.unwrap_or_default().to_owned(),
            });
        }
        let created = self.store.create_folder(&dir).map_err(ArchiveError::Store);
        self.library.invalidate();
        created
    }

    /// Renames the archive folder `name` to `new_name`; refused while the game runs unless
    /// `force`. A change of case only is allowed: it goes through a temporary hidden name,
    /// as a Windows disk sees the new name as the folder itself.
    pub fn rename_folder(
        &self,
        saves_dir: &Path,
        name: &str,
        new_name: Option<&str>,
        force: bool,
    ) -> Result<(), ArchiveError> {
        let _writes = self.writes.hold();
        self.ensure_game_stopped(force)?;
        let root = self.root(saves_dir)?;
        let dir = root.join(validate_folder_name(Some(name))?);
        let new = validate_folder_name(new_name)?;
        let target = root.join(&new);
        if !self.store.is_directory(&dir) {
            return Err(ArchiveError::FolderNotFound {
                name: name.to_owned(),
            });
        }
        let case_only = file_name(&dir).to_lowercase() == new.to_lowercase();
        if exists(&self.store, &target) && !case_only {
            return Err(ArchiveError::FolderExists {
                name: new_name.unwrap_or_default().to_owned(),
            });
        }
        let renamed = if case_only {
            let temporary = root.join(format!(".rename-{new}"));
            self.store
                .move_entry(&dir, &temporary)
                .and_then(|()| self.store.move_entry(&temporary, &target))
        } else {
            self.store.move_entry(&dir, &target)
        };
        self.library.invalidate();
        renamed.map_err(ArchiveError::Store)
    }

    /// Deletes the archive folder `name`, which must be empty. `other_modes_only` tells that
    /// the folder, as the game mode shown lists it, holds no save but saves of other modes:
    /// its refusal then says so.
    pub fn delete_folder(
        &self,
        saves_dir: &Path,
        name: &str,
        other_modes_only: bool,
    ) -> Result<(), ArchiveError> {
        let _writes = self.writes.hold();
        let dir = self.archive_folder(saves_dir, Some(name))?;
        if !self.store.is_directory(&dir) {
            return Err(ArchiveError::FolderNotFound {
                name: name.to_owned(),
            });
        }
        if !self.store.list(&dir)?.is_empty() {
            let name = name.to_owned();
            return Err(if other_modes_only {
                ArchiveError::FolderHoldsOtherModes { name }
            } else {
                ArchiveError::FolderNotEmpty { name }
            });
        }
        let deleted = self.store.delete_folder(&dir).map_err(ArchiveError::Store);
        self.library.invalidate();
        deleted
    }

    /// The archive folder `name` of the saves folder `saves_dir`, its name validated.
    fn archive_folder(
        &self,
        saves_dir: &Path,
        name: Option<&str>,
    ) -> Result<PathBuf, ArchiveError> {
        let root = self.root(saves_dir)?;
        let name = validate_folder_name(name)?;
        Ok(root.join(name))
    }

    /// Refused while the game runs, unless `force`.
    fn ensure_game_stopped(&self, force: bool) -> Result<(), ArchiveError> {
        if !force && self.game.is_running() {
            return Err(ArchiveError::GameRunning);
        }
        Ok(())
    }

    /// The folder of the saves, which must be a folder.
    fn root<'a>(&self, saves_dir: &'a Path) -> Result<&'a Path, ArchiveError> {
        if !self.store.is_directory(saves_dir) {
            return Err(ArchiveError::SavesDirNotFound {
                dir: saves_dir.to_path_buf(),
            });
        }
        Ok(saves_dir)
    }

    /// The files of `character` to move into `target_dir`, once checked: another folder, a
    /// save among them, none already in the target, no active homonym.
    fn plan(
        &self,
        root: &Path,
        character: &CharacterRef,
        target_dir: &Path,
    ) -> Result<Vec<PathBuf>, ArchiveError> {
        let name = &character.name;
        let source_dir = resolve_folder(root, character.folder.as_deref())?;
        // folder names ignore case on Windows
        if eq_ignore_case(&source_dir.to_string_lossy(), &target_dir.to_string_lossy()) {
            return Err(ArchiveError::SameFolder { name: name.clone() });
        }
        let files = character_files(&self.store, &source_dir, name)?;
        if !files.iter().any(|file| is_save(&file_name(file))) {
            return Err(ArchiveError::CharacterNotFound { name: name.clone() });
        }
        self.check_target(root, target_dir, name, &files)?;
        Ok(files)
    }

    /// Refused if `target_dir` already holds a save named `name` (a second copy of the
    /// character), or another of the files `files`, regardless of case as on Windows.
    fn check_target(
        &self,
        root: &Path,
        target_dir: &Path,
        name: &str,
        files: &[PathBuf],
    ) -> Result<(), ArchiveError> {
        let folder = if target_dir == root {
            String::new()
        } else {
            file_name(target_dir)
        };
        let present: Vec<String> = self
            .store
            .list(target_dir)?
            .iter()
            .map(|path| file_name(path))
            .collect();
        if present
            .iter()
            .any(|file| is_save(file) && eq_ignore_case(base_name(file), name))
        {
            return Err(ArchiveError::AlreadyInFolder {
                name: name.to_owned(),
                folder,
            });
        }
        let moved: Vec<String> = files.iter().map(|file| file_name(file)).collect();
        if let Some(file) = present
            .into_iter()
            .find(|file| moved.iter().any(|moved| eq_ignore_case(moved, file)))
        {
            return Err(ArchiveError::FileExists {
                file,
                name: name.to_owned(),
                folder,
            });
        }
        Ok(())
    }

    /// Moves the files `files` of `character` into `target_dir`, the folder `target`; if a
    /// move fails, the files already moved are put back, the last one first.
    fn move_character(
        &self,
        character: &CharacterRef,
        files: Vec<PathBuf>,
        target_dir: &Path,
        target: &str,
    ) -> Result<MoveResult, ArchiveError> {
        let mut done: Vec<(&Path, PathBuf)> = Vec::new();
        for file in &files {
            let destination = target_dir.join(file_name(file));
            if let Err(error) = self.store.move_entry(file, &destination) {
                for (file, destination) in done.iter().rev() {
                    if let Err(rollback) = self.store.move_entry(destination, file) {
                        tracing::error!("Cannot put back a moved file: {}", ErrorChain(&rollback));
                    }
                }
                return Err(ArchiveError::MoveInterrupted(error));
            }
            done.push((file, destination));
        }
        let from = character.folder.clone().unwrap_or_default();
        tracing::info!("{}: {} -> {}", character.name, label(&from), label(target));
        Ok(MoveResult {
            name: character.name.clone(),
            from,
            to: target.to_owned(),
            files: files.iter().map(|file| file_name(file)).collect(),
        })
    }
}

/// Whether the file is a save of a character (`.d2s`, regardless of case).
fn is_save(file_name: &str) -> bool {
    eq_ignore_case(extension(file_name), "d2s")
}

/// Name of a folder in the logs: `(active)` for the active characters.
fn label(folder: &str) -> &str {
    if folder.is_empty() {
        "(active)"
    } else {
        folder
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::game_mode::GameMode;
    use d2r_core::language::Language;
    use d2r_core::save_files::FolderNameError;

    use super::{ArchiveError, ArchiveService, CharacterRef, Invalidate};
    use crate::backup::game_process::GameProbe;
    use crate::models::archive::MoveResult;
    use crate::save_store::SaveStoreError;
    use crate::saves_write_lock::SavesWriteLock;
    use crate::scan::library::{SaveLibrary, ScanSettings, ScanTrigger};
    use crate::scan::{Languages, MiscItems};
    use crate::testing::clock::FakeClock;
    use crate::testing::disk::FakeDisk;

    /// Folder of the saves.
    const SAVES: &str = "saves";

    /// Game whose state is set by the test.
    #[derive(Default)]
    struct FakeGame(AtomicBool);

    impl GameProbe for &FakeGame {
        fn is_running(&self) -> bool {
            self.0.load(Ordering::SeqCst)
        }
    }

    /// Library that counts its invalidations.
    #[derive(Default)]
    struct FakeLibrary(AtomicUsize);

    impl Invalidate for FakeLibrary {
        fn invalidate(&self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    /// A disk, the game, the library and the lock of the writes of a test.
    struct Fixture {
        disk: FakeDisk,
        game: FakeGame,
        library: FakeLibrary,
        writes: SavesWriteLock,
    }

    impl Fixture {
        /// The disk `disk`, the game stopped.
        fn new(disk: FakeDisk) -> Self {
            Fixture {
                disk,
                game: FakeGame::default(),
                library: FakeLibrary::default(),
                writes: SavesWriteLock::default(),
            }
        }

        fn archives(&self) -> ArchiveService<FakeDisk, &FakeGame, &FakeLibrary> {
            ArchiveService::new(
                self.disk.clone(),
                &self.game,
                &self.library,
                self.writes.clone(),
            )
        }

        fn invalidations(&self) -> usize {
            self.library.0.load(Ordering::SeqCst)
        }

        /// Moves `characters` (folder, name) to `target`.
        fn move_characters(
            &self,
            characters: &[(Option<&str>, &str)],
            target: &str,
            create_target: bool,
            force: bool,
        ) -> Result<Vec<MoveResult>, ArchiveError> {
            let characters: Vec<CharacterRef> = characters
                .iter()
                .map(|(folder, name)| CharacterRef {
                    folder: folder.map(str::to_owned),
                    name: (*name).to_owned(),
                })
                .collect();
            self.archives().move_characters(
                Path::new(SAVES),
                &characters,
                target,
                create_target,
                force,
            )
        }
    }

    /// The folder `folder` and the files of the character `name` in it, each holding the
    /// name and its extension.
    fn character(disk: FakeDisk, folder: &str, name: &str) -> FakeDisk {
        ["d2s", "key", "ctl", "map", "ma0", "ma1"].iter().fold(
            disk.with_folder(folder),
            |disk, extension| {
                disk.with_file(
                    &format!("{folder}/{name}.{extension}"),
                    format!("{name}{extension}"),
                )
            },
        )
    }

    /// The saves folder, empty.
    fn saves() -> FakeDisk {
        FakeDisk::default().with_folder(SAVES)
    }

    fn strings(texts: &[&str]) -> Vec<String> {
        texts.iter().map(|text| (*text).to_owned()).collect()
    }

    /// Files of a character, in the order of the paths.
    const FILES: [&str; 6] = [
        "Azula.ctl",
        "Azula.d2s",
        "Azula.key",
        "Azula.ma0",
        "Azula.ma1",
        "Azula.map",
    ];

    #[test]
    fn all_the_files_of_a_character_move_into_a_new_folder() {
        let disk = character(character(saves(), SAVES, "Azula"), SAVES, "Azulax")
            .with_file("saves/default.fltr", "filter");
        let fixture = Fixture::new(disk);
        let moved = fixture.move_characters(&[(Some(""), "Azula")], "Mules", true, false);
        assert_eq!(
            moved,
            Ok(vec![MoveResult {
                name: "Azula".to_owned(),
                from: String::new(),
                to: "Mules".to_owned(),
                files: strings(&FILES),
            }])
        );
        assert_eq!(fixture.disk.names("saves/Mules"), FILES);
        assert_eq!(fixture.disk.content("saves/Mules/Azula.d2s"), "Azulad2s");
        // the other character and the shared filter stay
        assert_eq!(
            fixture.disk.names(SAVES),
            [
                "Azulax.ctl",
                "Azulax.d2s",
                "Azulax.key",
                "Azulax.ma0",
                "Azulax.ma1",
                "Azulax.map",
                "Mules",
                "default.fltr"
            ]
        );
        assert_eq!(fixture.invalidations(), 1);
    }

    #[test]
    fn a_character_moves_back_to_the_active_characters() {
        // other active characters, or a file of Ella that is not a save, are not homonyms
        let disk = character(saves(), "saves/Mules", "Ella")
            .with_file("saves/Azula.d2s", "other")
            .with_file("saves/Ella.txt", "note");
        let fixture = Fixture::new(disk);
        let moved = fixture
            .move_characters(&[(Some("Mules"), "Ella")], "", false, false)
            .expect("moved");
        assert_eq!(
            (moved[0].from.as_str(), moved[0].to.as_str()),
            ("Mules", "")
        );
        assert_eq!(fixture.disk.content("saves/Ella.d2s"), "Ellad2s");
        assert_eq!(fixture.disk.names("saves/Mules"), Vec::<String>::new());
    }

    #[test]
    fn no_folder_is_the_active_characters_and_the_moves_are_logged() {
        let fixture = Fixture::new(character(saves(), SAVES, "Azula"));
        let (results, logged) = crate::testing::log_capture::captured(|| {
            [
                fixture.move_characters(&[(None, "Azula")], "Mules", true, false),
                fixture.move_characters(&[(Some("Mules"), "Azula")], "", false, false),
            ]
        });
        let [out, back] = results.map(|moved| moved.expect("moved").remove(0));
        assert_eq!((out.from.as_str(), back.to.as_str()), ("", ""));
        assert_eq!(fixture.disk.content("saves/Azula.d2s"), "Azulad2s");
        assert_eq!(
            logged,
            [
                (tracing::Level::INFO, "Azula: (active) -> Mules".to_owned()),
                (tracing::Level::INFO, "Azula: Mules -> (active)".to_owned())
            ]
        );
    }

    /// The move of Azula from the active characters to `Mules`, which may be created.
    fn move_azula(fixture: &Fixture) -> Result<Vec<MoveResult>, ArchiveError> {
        fixture.move_characters(&[(Some(""), "Azula")], "Mules", true, false)
    }

    #[test]
    fn a_missing_saves_folder_is_refused() {
        let fixture = Fixture::new(FakeDisk::default());
        assert_eq!(
            move_azula(&fixture),
            Err(ArchiveError::SavesDirNotFound {
                dir: PathBuf::from(SAVES)
            })
        );
        assert_eq!(fixture.disk.names(""), Vec::<String>::new());
    }

    #[test]
    fn a_target_that_cannot_be_created_is_reported_and_nothing_moves() {
        // a file already has the name of the target folder
        let fixture =
            Fixture::new(character(saves(), SAVES, "Azula").with_file("saves/Mules", "file"));
        assert_eq!(
            move_azula(&fixture),
            Err(ArchiveError::CannotCreateFolder(
                SaveStoreError::Unwritable {
                    path: PathBuf::from("saves/Mules"),
                    reason: "refused".to_owned()
                }
            ))
        );
        assert_eq!(fixture.disk.content("saves/Azula.d2s"), "Azulad2s");
    }

    #[test]
    fn a_missing_target_is_refused_unless_it_may_be_created() {
        let fixture = Fixture::new(character(saves(), SAVES, "Azula"));
        assert_eq!(
            fixture.move_characters(&[(Some(""), "Azula")], "Absent", false, false),
            Err(ArchiveError::FolderNotFound {
                name: "Absent".to_owned()
            })
        );
        assert!(!fixture.disk.names(SAVES).contains(&"Absent".to_owned()));
    }

    #[test]
    fn an_invalid_target_or_source_folder_name_is_refused() {
        let fixture = Fixture::new(character(saves(), SAVES, "Azula"));
        assert_eq!(
            fixture.move_characters(&[(Some(""), "Azula")], "../out", true, false),
            Err(ArchiveError::FolderName(FolderNameError::Invalid {
                name: "../out".to_owned()
            }))
        );
        assert_eq!(
            fixture.move_characters(&[(Some("CON"), "Azula")], "Mules", true, false),
            Err(ArchiveError::FolderName(FolderNameError::Reserved {
                name: "CON".to_owned()
            }))
        );
        assert_eq!(fixture.disk.names(""), [SAVES]);
        assert_eq!(fixture.disk.content("saves/Azula.d2s"), "Azulad2s");
    }

    #[test]
    fn a_missing_source_folder_is_the_store_error() {
        let fixture = Fixture::new(saves().with_folder("saves/Mules"));
        assert_eq!(
            fixture.move_characters(&[(Some("Absent"), "Azula")], "Mules", false, false),
            Err(ArchiveError::Store(SaveStoreError::Unlistable {
                folder: PathBuf::from("saves/Absent"),
                reason: "unlistable".to_owned()
            }))
        );
    }

    #[test]
    fn a_character_without_its_save_file_or_unknown_is_not_found() {
        // a key without a `.d2s` is not a character
        let fixture = Fixture::new(saves().with_file("saves/Azula.key", "key"));
        for name in ["Azula", "Nobody"] {
            assert_eq!(
                fixture.move_characters(&[(Some(""), name)], "Mules", true, false),
                Err(ArchiveError::CharacterNotFound {
                    name: name.to_owned()
                })
            );
        }
        assert_eq!(fixture.disk.content("saves/Azula.key"), "key");
        assert_eq!(fixture.invalidations(), 0);
    }

    #[test]
    fn a_save_file_whose_extension_differs_by_case_is_a_character() {
        let fixture = Fixture::new(saves().with_file("saves/Azula.D2S", "save"));
        assert!(move_azula(&fixture).is_ok());
        assert_eq!(fixture.disk.names("saves/Mules"), ["Azula.D2S"]);
    }

    #[test]
    fn a_conflict_moves_nothing_at_all() {
        // the target already holds a file of Ella: neither Azula nor Ella moves
        let disk = character(character(saves(), SAVES, "Azula"), SAVES, "Ella")
            .with_folder("saves/Mules")
            .with_file("saves/Mules/Ella.key", "old");
        let fixture = Fixture::new(disk);
        assert_eq!(
            fixture.move_characters(
                &[(Some(""), "Azula"), (Some(""), "Ella")],
                "Mules",
                false,
                false
            ),
            Err(ArchiveError::FileExists {
                file: "Ella.key".to_owned(),
                name: "Ella".to_owned(),
                folder: "Mules".to_owned()
            })
        );
        assert_eq!(fixture.disk.names("saves/Mules"), ["Ella.key"]);
        assert_eq!(fixture.disk.content("saves/Mules/Ella.key"), "old");
        assert_eq!(fixture.disk.names(SAVES).len(), 13);
        assert_eq!(fixture.invalidations(), 0);
    }

    #[test]
    fn an_active_homonym_is_refused() {
        let disk = character(saves(), SAVES, "Ella")
            .with_folder("saves/Mules")
            .with_file("saves/Mules/ella.d2s", "save");
        let fixture = Fixture::new(disk);
        assert_eq!(
            fixture.move_characters(&[(Some("Mules"), "ella")], "", false, false),
            Err(ArchiveError::AlreadyInFolder {
                name: "ella".to_owned(),
                folder: String::new()
            })
        );
        assert_eq!(fixture.disk.names("saves/Mules"), ["ella.d2s"]);
    }

    #[test]
    fn a_save_of_the_name_in_another_case_in_an_archive_folder_is_refused() {
        // Windows sees `eikar.d2s` as the file of Eikar: the move would make a second copy
        let disk = character(saves(), SAVES, "Eikar")
            .with_folder("saves/Mules")
            .with_file("saves/Mules/eikar.d2s", "copy");
        let fixture = Fixture::new(disk);
        assert_eq!(
            fixture.move_characters(&[(Some(""), "Eikar")], "Mules", false, false),
            Err(ArchiveError::AlreadyInFolder {
                name: "Eikar".to_owned(),
                folder: "Mules".to_owned()
            })
        );
        assert_eq!(fixture.disk.names("saves/Mules"), ["eikar.d2s"]);
        assert_eq!(fixture.disk.content("saves/Mules/eikar.d2s"), "copy");
        assert_eq!(fixture.disk.names(SAVES).len(), 7);
        assert_eq!(fixture.invalidations(), 0);
    }

    #[test]
    fn another_file_of_the_name_in_another_case_is_refused_with_its_name() {
        let disk = character(saves(), SAVES, "Azula")
            .with_folder("saves/Mules")
            .with_file("saves/Mules/azula.KEY", "old");
        let fixture = Fixture::new(disk);
        assert_eq!(
            fixture.move_characters(&[(Some(""), "Azula")], "Mules", false, false),
            Err(ArchiveError::FileExists {
                file: "azula.KEY".to_owned(),
                name: "Azula".to_owned(),
                folder: "Mules".to_owned()
            })
        );
        assert_eq!(fixture.disk.names("saves/Mules"), ["azula.KEY"]);
        assert_eq!(fixture.invalidations(), 0);
    }

    #[test]
    fn no_move_changes_the_number_of_saves_of_a_name_nor_puts_two_in_a_folder() {
        // Eikar active, a copy `eikar` in Mules: every move between the three folders, in turn
        let folders = [SAVES, "saves/Mules", "saves/Archive"];
        let disk = character(saves(), SAVES, "Eikar")
            .with_folder("saves/Mules")
            .with_file("saves/Mules/eikar.d2s", "copy")
            .with_folder("saves/Archive");
        let fixture = Fixture::new(disk);
        let saves_in = |folder: &str| {
            fixture
                .disk
                .names(folder)
                .iter()
                .filter(|file| file.to_lowercase() == "eikar.d2s")
                .count()
        };
        let mut moved = 0;
        for _ in 0..2 {
            for from in ["", "Mules", "Archive"] {
                for to in ["", "Mules", "Archive"] {
                    moved += usize::from(
                        fixture
                            .move_characters(&[(Some(from), "Eikar")], to, false, false)
                            .is_ok(),
                    );
                    let counts: Vec<usize> = folders.iter().map(|f| saves_in(f)).collect();
                    assert_eq!(counts.iter().sum::<usize>(), 2, "{from:?} -> {to:?}");
                    assert!(counts.iter().all(|&count| count <= 1), "{from:?} -> {to:?}");
                }
            }
        }
        // some moves went through: the loop did not only see refusals
        assert!(moved > 0);
    }

    #[test]
    fn an_unlistable_saves_folder_is_reported_when_moving_back() {
        let disk = character(saves(), "saves/Mules", "Ella").with_unlistable(SAVES);
        let fixture = Fixture::new(disk);
        assert_eq!(
            fixture.move_characters(&[(Some("Mules"), "Ella")], "", false, false),
            Err(ArchiveError::Store(SaveStoreError::Unlistable {
                folder: PathBuf::from(SAVES),
                reason: "unlistable".to_owned()
            }))
        );
        assert_eq!(fixture.disk.content("saves/Mules/Ella.d2s"), "Ellad2s");
    }

    #[test]
    fn a_character_already_in_the_target_folder_is_refused() {
        let fixture = Fixture::new(character(saves(), "saves/Mules", "Azula"));
        // on Windows, folder names ignore case
        for (folder, target) in [("", ""), ("Mules", "Mules"), ("mules", " Mules ")] {
            assert_eq!(
                fixture.move_characters(&[(Some(folder), "Azula")], target, false, false),
                Err(ArchiveError::SameFolder {
                    name: "Azula".to_owned()
                }),
                "{folder:?} -> {target:?}"
            );
        }
    }

    #[test]
    fn a_move_is_refused_while_the_game_runs_unless_forced() {
        let fixture = Fixture::new(character(saves(), SAVES, "Azula"));
        fixture.game.0.store(true, Ordering::SeqCst);
        assert_eq!(move_azula(&fixture), Err(ArchiveError::GameRunning));
        assert_eq!(fixture.disk.content("saves/Azula.d2s"), "Azulad2s");
        assert_eq!(fixture.disk.names(SAVES).len(), 6);
        let forced = fixture.move_characters(&[(Some(""), "Azula")], "Mules", true, true);
        assert!(forced.is_ok());
        assert_eq!(fixture.disk.content("saves/Mules/Azula.d2s"), "Azulad2s");
    }

    #[test]
    fn an_interrupted_move_puts_the_files_of_the_character_back() {
        // the checks pass (Mules is empty), but the first character puts Azula.d2s there: the
        // second one moves Azula.ctl, then stumbles on Azula.d2s
        let disk = saves()
            .with_file("saves/Azula.d2s", "active")
            .with_folder("saves/Others")
            .with_file("saves/Others/Azula.ctl", "ctl")
            .with_file("saves/Others/Azula.d2s", "archived");
        let fixture = Fixture::new(disk);
        assert_eq!(
            fixture.move_characters(
                &[(Some(""), "Azula"), (Some("Others"), "Azula")],
                "Mules",
                true,
                false
            ),
            Err(ArchiveError::MoveInterrupted(SaveStoreError::Unwritable {
                path: PathBuf::from("saves/Others/Azula.d2s"),
                reason: "already exists".to_owned()
            }))
        );
        assert_eq!(
            fixture.disk.names("saves/Others"),
            ["Azula.ctl", "Azula.d2s"]
        );
        assert_eq!(fixture.disk.content("saves/Others/Azula.d2s"), "archived");
        // the first character stays moved
        assert_eq!(fixture.disk.names("saves/Mules"), ["Azula.d2s"]);
        assert_eq!(fixture.disk.content("saves/Mules/Azula.d2s"), "active");
        assert_eq!(fixture.invalidations(), 1);
    }

    #[test]
    fn a_failed_put_back_leaves_the_file_where_it_is_and_is_logged() {
        // a disk that accepts the first move, then refuses everything
        let disk = saves()
            .with_folder("saves/Others")
            .with_file("saves/Others/Azula.ctl", "ctl")
            .with_file("saves/Others/Azula.d2s", "archived")
            .with_moves_left(1);
        let fixture = Fixture::new(disk);
        let (moved, logged) = crate::testing::log_capture::captured(|| {
            fixture.move_characters(&[(Some("Others"), "Azula")], "Mules", true, false)
        });
        assert_eq!(
            moved,
            Err(ArchiveError::MoveInterrupted(SaveStoreError::Unwritable {
                path: PathBuf::from("saves/Others/Azula.d2s"),
                reason: "disk full".to_owned()
            }))
        );
        assert_eq!(fixture.disk.names("saves/Mules"), ["Azula.ctl"]);
        assert_eq!(fixture.disk.names("saves/Others"), ["Azula.d2s"]);
        assert_eq!(
            logged,
            [(
                tracing::Level::ERROR,
                format!(
                    "Cannot put back a moved file: cannot write {}: disk full",
                    Path::new(SAVES).join("Mules").join("Azula.ctl").display()
                )
            )]
        );
        assert_eq!(fixture.invalidations(), 1);
    }

    #[test]
    fn every_file_already_moved_is_put_back() {
        let disk =
            character(saves(), "saves/Others", "Azula").with_refused("saves/Others/Azula.ma1");
        let fixture = Fixture::new(disk);
        assert_eq!(
            fixture.move_characters(&[(Some("Others"), "Azula")], "Mules", true, false),
            Err(ArchiveError::MoveInterrupted(SaveStoreError::Unwritable {
                path: PathBuf::from("saves/Others/Azula.ma1"),
                reason: "refused".to_owned()
            }))
        );
        assert_eq!(fixture.disk.names("saves/Others"), FILES);
        assert_eq!(fixture.disk.content("saves/Others/Azula.ma0"), "Azulama0");
        assert_eq!(fixture.disk.names("saves/Mules"), Vec::<String>::new());
    }

    impl Fixture {
        fn create_folder(&self, name: Option<&str>) -> Result<(), ArchiveError> {
            self.archives().create_folder(Path::new(SAVES), name)
        }

        fn rename_folder(
            &self,
            name: &str,
            new_name: &str,
            force: bool,
        ) -> Result<(), ArchiveError> {
            self.archives()
                .rename_folder(Path::new(SAVES), name, Some(new_name), force)
        }

        fn delete_folder(&self, name: &str) -> Result<(), ArchiveError> {
            self.archives().delete_folder(Path::new(SAVES), name, false)
        }
    }

    #[test]
    fn folders_are_created_renamed_and_deleted() {
        let fixture = Fixture::new(saves());
        assert_eq!(fixture.create_folder(Some(" Mules ")), Ok(()));
        assert_eq!(fixture.disk.names(SAVES), ["Mules"]);
        assert_eq!(fixture.invalidations(), 1);
        assert_eq!(fixture.rename_folder("Mules", "Runes", false), Ok(()));
        assert_eq!(fixture.disk.names(SAVES), ["Runes"]);
        assert_eq!(fixture.invalidations(), 2);
        assert_eq!(fixture.delete_folder(" Runes "), Ok(()));
        assert_eq!(fixture.disk.names(SAVES), Vec::<String>::new());
        assert_eq!(fixture.invalidations(), 3);
    }

    #[test]
    fn a_folder_operation_without_the_saves_folder_is_refused() {
        let fixture = Fixture::new(FakeDisk::default());
        let refused = Err(ArchiveError::SavesDirNotFound {
            dir: PathBuf::from(SAVES),
        });
        assert_eq!(fixture.create_folder(Some("Mules")), refused);
        assert_eq!(fixture.rename_folder("Mules", "Runes", false), refused);
        assert_eq!(fixture.delete_folder("Mules"), refused);
    }

    #[test]
    fn an_existing_or_invalid_folder_is_not_created() {
        let fixture = Fixture::new(
            saves()
                .with_folder("saves/Mules")
                .with_file("saves/Notes", "x"),
        );
        for name in ["Mules", "Notes"] {
            assert_eq!(
                fixture.create_folder(Some(name)),
                Err(ArchiveError::FolderExists {
                    name: name.to_owned()
                })
            );
        }
        assert_eq!(
            fixture.create_folder(None),
            Err(ArchiveError::FolderName(FolderNameError::Missing))
        );
        assert_eq!(fixture.invalidations(), 0);
    }

    #[test]
    fn a_rename_refuses_an_existing_target_a_missing_folder_and_the_running_game() {
        let fixture = Fixture::new(saves().with_folder("saves/A").with_folder("saves/B"));
        assert_eq!(
            fixture.rename_folder("A", "B", false),
            Err(ArchiveError::FolderExists {
                name: "B".to_owned()
            })
        );
        assert_eq!(
            fixture.rename_folder("Absent", "C", false),
            Err(ArchiveError::FolderNotFound {
                name: "Absent".to_owned()
            })
        );
        assert_eq!(
            fixture
                .archives()
                .rename_folder(Path::new(SAVES), "A", None, false),
            Err(ArchiveError::FolderName(FolderNameError::Missing))
        );
        assert_eq!(
            fixture.rename_folder("..", "C", false),
            Err(ArchiveError::FolderName(FolderNameError::Invalid {
                name: "..".to_owned()
            }))
        );
        fixture.game.0.store(true, Ordering::SeqCst);
        assert_eq!(
            fixture.rename_folder("A", "C", false),
            Err(ArchiveError::GameRunning)
        );
        assert_eq!(fixture.disk.names(SAVES), ["A", "B"]);
        assert_eq!(fixture.invalidations(), 0);
        assert_eq!(fixture.rename_folder("A", "C", true), Ok(()));
        assert_eq!(fixture.disk.names(SAVES), ["B", "C"]);
    }

    #[test]
    fn a_rename_to_the_same_name_or_another_case_keeps_the_content() {
        // the disk, like Windows, refuses a direct move to the same name in another case:
        // the folder goes through a temporary name
        let fixture = Fixture::new(
            saves()
                .with_folder("saves/Runes")
                .with_file("saves/Runes/Ella.d2s", "x"),
        );
        assert_eq!(fixture.rename_folder("Runes", "Runes", false), Ok(()));
        assert_eq!(fixture.rename_folder("Runes", "RUNES", false), Ok(()));
        assert_eq!(fixture.disk.names(SAVES), ["RUNES"]);
        assert_eq!(fixture.disk.content("saves/RUNES/Ella.d2s"), "x");
        assert_eq!(fixture.invalidations(), 2);
    }

    #[test]
    fn a_case_rename_stopped_at_the_temporary_name_is_reported() {
        let fixture = Fixture::new(
            saves()
                .with_folder("saves/Runes")
                .with_refused("saves/.rename-RUNES"),
        );
        assert_eq!(
            fixture.rename_folder("Runes", "RUNES", false),
            Err(ArchiveError::Store(SaveStoreError::Unwritable {
                path: PathBuf::from("saves/.rename-RUNES"),
                reason: "refused".to_owned()
            }))
        );
        // the folder stays under its temporary name
        assert_eq!(fixture.disk.names(SAVES), [".rename-RUNES"]);
        assert_eq!(fixture.invalidations(), 1);
    }

    /// The saves folder with an archive folder `Backup`: Ella's save at its top.
    fn backup_archive_folder() -> FakeDisk {
        character(saves(), "saves/Backup", "Ella")
    }

    #[test]
    fn a_folder_named_backup_is_created_and_deleted_like_any_other() {
        let fixture = Fixture::new(saves());
        for name in ["backup", "Backup", "BACKUP"] {
            assert_eq!(fixture.create_folder(Some(name)), Ok(()), "{name}");
            assert_eq!(fixture.disk.names(SAVES), [name]);
            assert_eq!(fixture.delete_folder(name), Ok(()), "{name}");
            assert_eq!(fixture.disk.names(SAVES), Vec::<String>::new());
        }
    }

    #[test]
    fn a_folder_is_renamed_to_and_from_backup_like_any_other() {
        let fixture = Fixture::new(backup_archive_folder());
        assert_eq!(fixture.rename_folder("Backup", "Old", false), Ok(()));
        assert_eq!(fixture.disk.names(SAVES), ["Old"]);
        assert_eq!(fixture.rename_folder("Old", "bAcKuP", false), Ok(()));
        assert_eq!(fixture.disk.names(SAVES), ["bAcKuP"]);
        assert_eq!(fixture.rename_folder("bAcKuP", "Backup", false), Ok(()));
        assert_eq!(fixture.disk.names(SAVES), ["Backup"]);
        assert_eq!(fixture.disk.content("saves/Backup/Ella.d2s"), "Ellad2s");
        // a folder named backup without a save at its top, its content moved with it
        let fixture = Fixture::new(
            saves()
                .with_folder("saves/backup")
                .with_folder("saves/backup/20261216")
                .with_file("saves/backup/20261216/Ella.d2s", "Ellad2s"),
        );
        assert_eq!(fixture.rename_folder("backup", "Old", false), Ok(()));
        assert_eq!(
            fixture.disk.content("saves/Old/20261216/Ella.d2s"),
            "Ellad2s"
        );
    }

    #[test]
    fn a_character_moves_into_and_out_of_a_backup_folder_like_any_other() {
        let fixture = Fixture::new(character(saves(), SAVES, "Azula").with_folder("saves/backup"));
        let moved = fixture
            .move_characters(&[(Some(""), "Azula")], "backup", false, false)
            .expect("moved in");
        assert_eq!(
            (moved[0].from.as_str(), moved[0].to.as_str()),
            ("", "backup")
        );
        assert_eq!(fixture.disk.content("saves/backup/Azula.d2s"), "Azulad2s");
        let moved = fixture
            .move_characters(&[(Some("backup"), "Azula")], "", false, false)
            .expect("moved out");
        assert_eq!(
            (moved[0].from.as_str(), moved[0].to.as_str()),
            ("backup", "")
        );
        assert_eq!(fixture.disk.content("saves/Azula.d2s"), "Azulad2s");
        assert_eq!(fixture.disk.names("saves/backup"), Vec::<String>::new());
        // a folder named backup created by the move
        let fixture = Fixture::new(character(saves(), SAVES, "Azula"));
        assert!(
            fixture
                .move_characters(&[(None, "Azula")], "Backup", true, false)
                .is_ok()
        );
        assert_eq!(fixture.disk.content("saves/Backup/Azula.d2s"), "Azulad2s");
    }

    #[test]
    fn only_an_existing_empty_folder_is_deleted() {
        let fixture = Fixture::new(
            saves()
                .with_folder("saves/Runes")
                .with_file("saves/Runes/Ella.d2s", "x"),
        );
        assert_eq!(
            fixture.delete_folder("Runes"),
            Err(ArchiveError::FolderNotEmpty {
                name: "Runes".to_owned()
            })
        );
        assert_eq!(
            fixture.delete_folder("Absent"),
            Err(ArchiveError::FolderNotFound {
                name: "Absent".to_owned()
            })
        );
        assert_eq!(
            fixture.delete_folder("a|b"),
            Err(ArchiveError::FolderName(FolderNameError::Invalid {
                name: "a|b".to_owned()
            }))
        );
        assert_eq!(fixture.disk.names("saves/Runes"), ["Ella.d2s"]);
        assert_eq!(fixture.invalidations(), 0);
    }

    #[test]
    fn a_folder_holding_only_saves_of_other_modes_is_refused_as_such() {
        let fixture = Fixture::new(
            saves()
                .with_folder("saves/Hardcore")
                .with_file("saves/Hardcore/Ella.d2s", "x")
                .with_folder("saves/Empty"),
        );
        let delete = |name| {
            fixture
                .archives()
                .delete_folder(Path::new(SAVES), name, true)
        };
        assert_eq!(
            delete("Hardcore"),
            Err(ArchiveError::FolderHoldsOtherModes {
                name: "Hardcore".to_owned()
            })
        );
        assert_eq!(fixture.disk.names("saves/Hardcore"), ["Ella.d2s"]);
        // a folder found empty on the disk is deleted
        assert_eq!(delete("Empty"), Ok(()));
        assert_eq!(fixture.disk.names(SAVES), ["Hardcore"]);
    }

    #[test]
    fn folder_operations_refused_by_the_disk_are_reported() {
        let fixture = Fixture::new(
            saves()
                .with_folder("saves/Empty")
                .with_folder("saves/Unlistable")
                .with_unlistable("saves/Unlistable")
                .with_refused("saves/Mules")
                .with_refused("saves/Empty"),
        );
        assert_eq!(
            fixture.delete_folder("Unlistable"),
            Err(ArchiveError::Store(SaveStoreError::Unlistable {
                folder: PathBuf::from("saves/Unlistable"),
                reason: "unlistable".to_owned()
            }))
        );
        assert_eq!(fixture.invalidations(), 0);
        let refused = |path: &str| {
            Err(ArchiveError::Store(SaveStoreError::Unwritable {
                path: PathBuf::from(path),
                reason: "refused".to_owned(),
            }))
        };
        assert_eq!(fixture.create_folder(Some("Mules")), refused("saves/Mules"));
        assert_eq!(
            fixture.rename_folder("Empty", "Other", false),
            refused("saves/Empty")
        );
        assert_eq!(fixture.delete_folder("Empty"), refused("saves/Empty"));
        // the snapshot is invalidated even after a failure
        assert_eq!(fixture.invalidations(), 3);
        assert_eq!(fixture.disk.names(SAVES), ["Empty", "Unlistable"]);
    }

    #[test]
    fn no_operation_runs_during_a_move() {
        // the first move blocks until the test releases it; meanwhile, another move, a
        // creation, a rename and a deletion are asked from other threads
        let (started, started_rx) = mpsc::channel();
        let (release, release_rx) = mpsc::channel::<()>();
        let disk = character(character(saves(), SAVES, "Azula"), SAVES, "Ella")
            .with_folder("saves/A")
            .with_folder("saves/Empty")
            .with_before_first_write(move || {
                started.send(()).expect("test waiting");
                let _ = release_rx.recv_timeout(Duration::from_secs(10));
            });
        let fixture = Fixture::new(disk);
        let service = &fixture.archives();
        let saves_dir = Path::new(SAVES);
        let active = |name: &str| {
            [CharacterRef {
                folder: None,
                name: name.to_owned(),
            }]
        };
        thread::scope(|scope| {
            let first = scope.spawn(|| {
                service.move_characters(saves_dir, &active("Azula"), "Mules", true, false)
            });
            started_rx
                .recv_timeout(Duration::from_secs(10))
                .expect("first move started");
            let operations: [Box<dyn FnOnce() -> bool + Send + '_>; 4] = [
                Box::new(|| {
                    service
                        .move_characters(saves_dir, &active("Ella"), "Mules", true, false)
                        .is_ok()
                }),
                Box::new(|| service.create_folder(saves_dir, Some("Runes")).is_ok()),
                Box::new(|| {
                    service
                        .rename_folder(saves_dir, "A", Some("B"), false)
                        .is_ok()
                }),
                Box::new(|| service.delete_folder(saves_dir, "Empty", false).is_ok()),
            ];
            let (done, done_rx) = mpsc::channel();
            let others: Vec<_> = operations
                .into_iter()
                .map(|operation| {
                    let done = done.clone();
                    scope.spawn(move || {
                        let succeeded = operation();
                        let _ = done.send(());
                        succeeded
                    })
                })
                .collect();
            // an operation that does not wait for the move ends now, during it; one that
            // waits only starts once the move is over
            let ended = done_rx.recv_timeout(Duration::from_millis(200)).is_ok();
            release.send(()).expect("first move waiting");
            assert!(first.join().expect("first move").is_ok());
            for other in others {
                assert!(other.join().expect("other operation"));
            }
            assert!(!ended, "an operation ran during the move");
        });
        assert_eq!(fixture.disk.names("saves/Mules").len(), 12);
        assert_eq!(fixture.disk.names(SAVES), ["B", "Mules", "Runes"]);
    }

    #[test]
    fn no_operation_runs_during_another_write_of_the_saves() {
        // another write (a move of items) holds the shared lock; meanwhile, a move, a
        // creation, a rename and a deletion are asked from other threads
        let disk = character(saves(), SAVES, "Azula")
            .with_folder("saves/A")
            .with_folder("saves/Empty");
        let fixture = Fixture::new(disk);
        let service = &fixture.archives();
        let saves_dir = Path::new(SAVES);
        let azula = [CharacterRef {
            folder: None,
            name: "Azula".to_owned(),
        }];
        thread::scope(|scope| {
            let other_write = fixture.writes.hold();
            let operations: [Box<dyn FnOnce() -> bool + Send + '_>; 4] = [
                Box::new(|| {
                    service
                        .move_characters(saves_dir, &azula, "Mules", true, false)
                        .is_ok()
                }),
                Box::new(|| service.create_folder(saves_dir, Some("Runes")).is_ok()),
                Box::new(|| {
                    service
                        .rename_folder(saves_dir, "A", Some("B"), false)
                        .is_ok()
                }),
                Box::new(|| service.delete_folder(saves_dir, "Empty", false).is_ok()),
            ];
            let (done, done_rx) = mpsc::channel();
            let operations: Vec<_> = operations
                .into_iter()
                .map(|operation| {
                    let done = done.clone();
                    scope.spawn(move || {
                        let succeeded = operation();
                        let _ = done.send(());
                        succeeded
                    })
                })
                .collect();
            // an operation that does not wait for the other write ends now, during it
            let ended = done_rx.recv_timeout(Duration::from_millis(200)).is_ok();
            drop(other_write);
            for operation in operations {
                assert!(operation.join().expect("operation"));
            }
            assert!(!ended, "an operation ran during another write of the saves");
        });
        assert_eq!(fixture.disk.names("saves/Mules").len(), 6);
        assert_eq!(fixture.disk.names(SAVES), ["B", "Mules", "Runes"]);
    }

    #[test]
    fn after_a_move_the_library_scans_again_and_sees_the_character_in_its_new_folder() {
        let disk = saves().with_file("saves/Azula.d2s", "not a save");
        let library = SaveLibrary::new(
            disk.clone(),
            FakeClock::new(1000, 25),
            ItemDescriber::game(),
        );
        let settings = ScanSettings {
            saves_dir: PathBuf::from(SAVES),
            languages: Languages {
                ui: Language::En,
                items: Language::En,
            },
            misc_items: MiscItems::Hidden,
            game_mode: GameMode::default(),
        };
        let folders = |library: &SaveLibrary<FakeDisk, FakeClock>| {
            let snapshot = library.current(&settings);
            snapshot
                .characters
                .iter()
                .map(|character| format!("{}/{}", character.folder, character.name))
                .collect::<Vec<_>>()
        };
        assert_eq!(folders(&library), ["/Azula"]);
        let game = FakeGame::default();
        let moved = ArchiveService::new(disk, &game, &library, SavesWriteLock::default())
            .move_characters(
                Path::new(SAVES),
                &[CharacterRef {
                    folder: None,
                    name: "Azula".to_owned(),
                }],
                "Mules",
                true,
                false,
            );
        assert!(moved.is_ok());
        assert_eq!(folders(&library), ["Mules/Azula"]);
        assert_eq!(library.last_trigger(), Some(ScanTrigger::Change));
    }

    #[test]
    fn a_shared_library_is_invalidated_through_the_share() {
        let game = FakeGame::default();
        let library = Arc::new(FakeLibrary::default());
        let archives = ArchiveService::new(
            saves(),
            &game,
            Arc::clone(&library),
            SavesWriteLock::default(),
        );
        assert_eq!(
            archives.create_folder(Path::new(SAVES), Some("Mules")),
            Ok(())
        );
        assert_eq!(library.0.load(Ordering::SeqCst), 1);
    }

    /// A failure of the store, for the texts and the sources.
    fn unwritable() -> SaveStoreError {
        SaveStoreError::Unwritable {
            path: PathBuf::from("saves\\Mules"),
            reason: "access denied".to_owned(),
        }
    }

    #[test]
    fn every_error_has_an_english_text_for_the_logs() {
        let name = || "Azula".to_owned();
        let texts = [
            (ArchiveError::GameRunning, "the game is running"),
            (
                ArchiveError::SavesDirNotFound {
                    dir: PathBuf::from("C:\\saves"),
                },
                "saves folder not found: C:\\saves",
            ),
            (
                ArchiveError::FolderName(FolderNameError::Empty),
                "refused folder name",
            ),
            (
                ArchiveError::FolderNotFound {
                    name: "Mules".to_owned(),
                },
                "archive folder 'Mules' not found",
            ),
            (
                ArchiveError::CannotCreateFolder(unwritable()),
                "cannot create the target folder",
            ),
            (
                ArchiveError::SameFolder { name: name() },
                "Azula is already in the target folder",
            ),
            (
                ArchiveError::CharacterNotFound { name: name() },
                "no save of Azula in the folder",
            ),
            (
                ArchiveError::AlreadyInFolder {
                    name: name(),
                    folder: "Mules".to_owned(),
                },
                "Azula is already in the folder 'Mules'",
            ),
            (
                ArchiveError::FileExists {
                    file: "Azula.key".to_owned(),
                    name: name(),
                    folder: "Mules".to_owned(),
                },
                "the folder 'Mules' already holds Azula.key, a file of Azula",
            ),
            (
                ArchiveError::MoveInterrupted(unwritable()),
                "move interrupted, the files already moved were put back",
            ),
            (
                ArchiveError::FolderExists {
                    name: "Mules".to_owned(),
                },
                "archive folder 'Mules' already exists",
            ),
            (
                ArchiveError::FolderNotEmpty {
                    name: "Mules".to_owned(),
                },
                "archive folder 'Mules' is not empty",
            ),
            (
                ArchiveError::FolderHoldsOtherModes {
                    name: "Mules".to_owned(),
                },
                "archive folder 'Mules' holds saves of other game modes",
            ),
            (
                ArchiveError::Store(unwritable()),
                "the saves folder could not be read or changed",
            ),
        ];
        for (error, text) in texts {
            assert_eq!(error.to_string(), text);
        }
    }

    #[test]
    fn an_error_that_wraps_another_gives_it_as_its_source() {
        let source =
            |error: &ArchiveError| std::error::Error::source(error).map(ToString::to_string);
        let store = Some("cannot write saves\\Mules: access denied".to_owned());
        assert_eq!(
            source(&ArchiveError::FolderName(FolderNameError::Empty)),
            Some("empty folder name".to_owned())
        );
        assert_eq!(
            source(&ArchiveError::CannotCreateFolder(unwritable())),
            store
        );
        assert_eq!(source(&ArchiveError::MoveInterrupted(unwritable())), store);
        assert_eq!(source(&ArchiveError::Store(unwritable())), store);
        assert_eq!(source(&ArchiveError::GameRunning), None);
    }

    /// `result`, its error converted by `?`.
    fn converted<E>(result: Result<(), E>) -> Result<(), ArchiveError>
    where
        ArchiveError: From<E>,
    {
        result?;
        Ok(())
    }

    #[test]
    fn a_question_mark_turns_a_folder_name_error_into_an_archive_error() {
        assert_eq!(
            converted(Err(FolderNameError::Missing)),
            Err(ArchiveError::FolderName(FolderNameError::Missing))
        );
    }

    #[test]
    fn a_question_mark_turns_a_store_error_into_a_store_failure() {
        assert_eq!(
            converted(Err(unwritable())),
            Err(ArchiveError::Store(unwritable()))
        );
        // the same instantiation lets a success through
        assert_eq!(converted::<SaveStoreError>(Ok(())), Ok(()));
    }
}
