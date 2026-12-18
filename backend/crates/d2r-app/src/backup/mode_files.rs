//! The files of the saves folder that a copy takes, mode by mode: the files of each readable
//! character of a mode (`RG-ARC-01`), at the root and in the archive folders, and the shared
//! stashes of the mode at the root. Nothing else is copied: a Classic character, a save that
//! cannot be read or of an unknown game version (and its files), a shared stash of an archive
//! folder, any other file.

use std::path::{Path, PathBuf};

use d2r_core::game_mode::GameMode;
use d2r_core::save_files::{base_name, extension, is_character_extension, may_be_archive_folder};
use d2r_save::character::read_d2s_without_items;

use crate::backup::CopyFailure;
use crate::save_store::{EntryKind, SaveStore, SaveStoreError};
use crate::scan::save_files::{eq_ignore_case, file_name};

/// The files of one mode, relative to the saves folder.
#[derive(Clone, Debug, PartialEq)]
pub struct ModeFiles {
    /// The mode.
    pub mode: GameMode,
    /// Its files, relative to the saves folder, sorted.
    pub files: Vec<PathBuf>,
}

/// The files of `saves_dir` of each mode that has some, in the order of [`GameMode::ALL`], and
/// the folders and saves that could not be listed or read, relative to `saves_dir`.
///
/// The mode of a character is read from its save without its items
/// ([`read_d2s_without_items`]): the game version and the hardcore flag lie before them, and
/// that reading refuses exactly the saves the scan cannot read.
pub fn files_by_mode(
    store: &dyn SaveStore,
    saves_dir: &Path,
) -> (Vec<ModeFiles>, Vec<CopyFailure>) {
    let mut selection = Selection {
        store,
        saves_dir,
        found: Vec::new(),
        failures: Vec::new(),
    };
    if let Some(root) = selection.list(Path::new("")) {
        let archive_folders: Vec<String> = root
            .folders
            .iter()
            .filter(|name| may_be_archive_folder(name))
            .cloned()
            .collect();
        selection.characters(Path::new(""), &root.files);
        selection.found.extend(
            root.files
                .iter()
                .filter(|name| is_kind(name, "d2i"))
                .map(|name| (GameMode::of_shared_stash(name), PathBuf::from(name))),
        );
        for folder in archive_folders {
            if let Some(listed) = selection.list(Path::new(&folder)) {
                selection.characters(Path::new(&folder), &listed.files);
            }
        }
    }
    let Selection {
        found, failures, ..
    } = selection;
    let modes = GameMode::ALL
        .into_iter()
        .filter_map(|mode| {
            let mut files: Vec<PathBuf> = found
                .iter()
                .filter(|(of, _)| *of == mode)
                .map(|(_, file)| file.clone())
                .collect();
            files.sort();
            (!files.is_empty()).then_some(ModeFiles { mode, files })
        })
        .collect();
    (modes, failures)
}

/// A selection of the files of a saves folder in progress.
struct Selection<'a> {
    store: &'a dyn SaveStore,
    saves_dir: &'a Path,
    /// The files taken so far, relative to the saves folder, each with its mode.
    found: Vec<(GameMode, PathBuf)>,
    /// The folders and saves that could not be listed or read.
    failures: Vec<CopyFailure>,
}

/// The names of the entries of a folder, sorted.
struct Listed {
    /// Its regular files. The safety copies and the temporary files of an item move
    /// ([`LEFT_OUT_EXTENSIONS`](crate::backup::LEFT_OUT_EXTENSIONS): `*.bak`, `*.tmp`) are
    /// never taken: their extension is neither a save's nor one of a character's files.
    files: Vec<String>,
    /// Its folders.
    folders: Vec<String>,
}

impl Selection<'_> {
    /// The entries of the folder `folder` (relative), none if it cannot be listed, which is a
    /// failure.
    fn list(&mut self, folder: &Path) -> Option<Listed> {
        let entries = match self.store.list_with_kinds(&self.saves_dir.join(folder)) {
            Ok(entries) => entries,
            Err(error) => {
                self.failures.push(failure(folder, &error));
                return None;
            }
        };
        let mut listed = Listed {
            files: Vec::new(),
            folders: Vec::new(),
        };
        for entry in entries {
            let name = file_name(&entry.path);
            match entry.kind {
                EntryKind::Folder => listed.folders.push(name),
                EntryKind::File => listed.files.push(name),
                _ => {}
            }
        }
        listed.files.sort();
        listed.folders.sort();
        Some(listed)
    }

    /// Takes the files of each character of the folder `folder` (relative), among its `files`,
    /// with the mode read in its save; a save that cannot be read is a failure.
    fn characters(&mut self, folder: &Path, files: &[String]) {
        for save in files.iter().filter(|name| is_kind(name, "d2s")) {
            let relative = folder.join(save);
            match self.store.read(&self.saves_dir.join(&relative)) {
                Ok(bytes) => {
                    if let Some(mode) = character_mode(&bytes) {
                        self.found.extend(
                            files
                                .iter()
                                .filter(|file| is_file_of(file, base_name(save)))
                                .map(|file| (mode, folder.join(file))),
                        );
                    }
                }
                Err(error) => self.failures.push(failure(&relative, &error)),
            }
        }
    }
}

/// The mode of the character saved in `bytes`, none if it cannot be read, or if its game
/// version is no supported kind of game (a Classic character, an unknown version).
pub(crate) fn character_mode(bytes: &[u8]) -> Option<GameMode> {
    let character = read_d2s_without_items(bytes).ok()?;
    GameMode::of_character(character.game_version, character.hardcore)
}

/// Whether the file `name` has the extension `kind`, regardless of case.
fn is_kind(name: &str, kind: &str) -> bool {
    eq_ignore_case(extension(name), kind)
}

/// Whether the file `name` is one of the files of the character `character` (`RG-ARC-01`).
fn is_file_of(name: &str, character: &str) -> bool {
    eq_ignore_case(base_name(name), character) && is_character_extension(extension(name))
}

/// The failure `error` on `path`, relative to the saves folder.
fn failure(path: &Path, error: &SaveStoreError) -> CopyFailure {
    CopyFailure {
        file: path.display().to_string(),
        reason: error.reason().to_owned(),
        temporary_left: None,
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use d2r_core::game_mode::GameKind::{Expansion, Warlock};
    use d2r_core::game_mode::GameMode;

    use super::{ModeFiles, files_by_mode};
    use crate::backup::CopyFailure;
    use crate::testing::disk::FakeDisk;
    use crate::testing::save_store::FakeStore;

    const LYDIA: &[u8] = include_bytes!("../../../../testdata/saves/Lydia.d2s");
    const HARDCORE: &[u8] = include_bytes!("../../../../testdata/saves/TestHardcore.d2s");
    const EXPANSION: &[u8] = include_bytes!("../../../../testdata/saves/Testexpension.d2s");
    const EXPANSION_HC: &[u8] = include_bytes!("../../../../testdata/saves/TestExpensionHC.d2s");
    const CLASSIC: &[u8] = include_bytes!("../../../../testdata/saves/TestClassic.d2s");

    const SAVES: &str = "saves";

    fn paths(files: &[&str]) -> Vec<PathBuf> {
        files.iter().map(PathBuf::from).collect()
    }

    fn mode_files(mode: GameMode, files: &[&str]) -> ModeFiles {
        ModeFiles {
            mode,
            files: paths(files),
        }
    }

    #[test]
    fn each_mode_takes_the_files_of_its_characters_and_its_shared_stashes_of_the_root() {
        let disk = FakeDisk::default()
            .with_folder(SAVES)
            .with_file("saves/Lydia.d2s", LYDIA)
            .with_file("saves/Lydia.key", "key")
            .with_file("saves/LYDIA.ma0", "map")
            .with_file("saves/Lydia.fltr", "filter")
            .with_file("saves/Lydia.d2s.bak", LYDIA)
            .with_file("saves/Lydia.d2s.tmp", LYDIA)
            .with_file("saves/ModernSharedStashSoftCoreV2.d2i", "stash")
            .with_file("saves/SharedStashHardCoreV2.d2i", "stash")
            .with_file("saves/SharedStashHardCoreV2.d2i.BAK", "stash")
            .with_file("saves/Settings.json", "{}")
            .with_folder("saves/Mules")
            .with_file("saves/Mules/Hard.d2s", HARDCORE)
            .with_file("saves/Mules/Hard.ctl", "ctl")
            .with_file("saves/Mules/Old.d2s", EXPANSION)
            .with_file("saves/Mules/ModernSharedStashSoftCoreV2.d2i", "stash")
            .with_folder("saves/Expansion")
            .with_file("saves/Expansion/Hc.d2s", EXPANSION_HC);
        let (modes, failures) = files_by_mode(&disk, SAVES.as_ref());
        assert_eq!(
            modes,
            [
                mode_files(
                    GameMode::new(Warlock, false),
                    &[
                        "LYDIA.ma0",
                        "Lydia.d2s",
                        "Lydia.key",
                        "ModernSharedStashSoftCoreV2.d2i"
                    ]
                ),
                mode_files(
                    GameMode::new(Warlock, true),
                    &["Mules/Hard.ctl", "Mules/Hard.d2s"]
                ),
                mode_files(GameMode::new(Expansion, false), &["Mules/Old.d2s"]),
                mode_files(
                    GameMode::new(Expansion, true),
                    &["Expansion/Hc.d2s", "SharedStashHardCoreV2.d2i"]
                ),
            ]
        );
        assert_eq!(failures, []);
    }

    #[test]
    fn a_character_without_a_supported_mode_and_its_files_are_not_taken() {
        let disk = FakeDisk::default()
            .with_folder(SAVES)
            .with_file("saves/Classic.d2s", CLASSIC)
            .with_file("saves/Classic.key", "key")
            .with_file("saves/Broken.d2s", "not a save")
            .with_file("saves/Broken.key", "key")
            .with_folder("saves/Folder.d2s")
            .with_folder("saves/.git")
            .with_file("saves/.git/Hidden.d2s", LYDIA)
            .with_folder("saves/Deep")
            .with_folder("saves/Deep/Deeper")
            .with_file("saves/Deep/Deeper/Lydia.d2s", LYDIA);
        assert_eq!(
            files_by_mode(&disk, SAVES.as_ref()),
            (Vec::new(), Vec::new())
        );
    }

    #[test]
    fn a_save_or_a_folder_that_cannot_be_read_is_a_failure_and_the_others_are_taken() {
        let disk = FakeDisk::default()
            .with_folder(SAVES)
            .with_file("saves/Locked.d2s", LYDIA)
            .with_unreadable("saves/Locked.d2s")
            .with_file("saves/Lydia.d2s", LYDIA)
            .with_folder("saves/Mules")
            .with_unlistable("saves/Mules");
        let (modes, failures) = files_by_mode(&disk, SAVES.as_ref());
        assert_eq!(
            modes,
            [mode_files(GameMode::new(Warlock, false), &["Lydia.d2s"])]
        );
        let failure = |file: &str, reason: &str| CopyFailure {
            file: file.to_owned(),
            reason: reason.to_owned(),
            temporary_left: None,
        };
        assert_eq!(
            failures,
            [
                failure("Locked.d2s", "unreadable"),
                failure("Mules", "unlistable")
            ]
        );
    }

    #[test]
    fn an_entry_that_is_neither_a_file_nor_a_folder_is_not_taken_nor_a_failure() {
        let store = FakeStore::new(&[], &[])
            .with_file("Lydia.d2s", Ok(LYDIA.to_vec()), 0)
            .with_broken("Ghost.d2s")
            .with_broken("Lydia.key");
        let (modes, failures) = files_by_mode(&store, SAVES.as_ref());
        assert_eq!(
            modes,
            [mode_files(GameMode::new(Warlock, false), &["Lydia.d2s"])]
        );
        assert_eq!(failures, []);
    }

    #[test]
    fn a_saves_folder_that_cannot_be_listed_is_a_failure() {
        let disk = FakeDisk::default()
            .with_folder(SAVES)
            .with_unlistable(SAVES);
        let (modes, failures) = files_by_mode(&disk, SAVES.as_ref());
        assert_eq!(modes, []);
        assert_eq!(
            failures,
            [CopyFailure {
                file: String::new(),
                reason: "unlistable".to_owned(),
                temporary_left: None,
            }]
        );
    }
}
