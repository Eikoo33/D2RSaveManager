//! The files of the saves folder that a copy takes, mode by mode: the files of each readable
//! character of a mode (`RG-ARC-01`), at the root and in the archive folders, and the shared
//! stashes of the mode at the root. Nothing else is copied: a Classic character, a save that
//! cannot be read or of an unknown game version (and its files), a shared stash of an archive
//! folder, any other file. Of these, only a save that cannot be read is a failure. A name found
//! in several folders of the saves in the same mode (the same name regardless of case) is taken
//! once: the character whose save was modified last.

use std::path::{Path, PathBuf};

use d2r_core::game_mode::GameMode;
use d2r_core::save_files::{base_name, extension, is_character_extension, may_be_archive_folder};
use d2r_game_data::language::Language;
use d2r_save::character::read_d2s_without_items;
use d2r_save::error::ReadError;

use crate::backup::CopyFailure;
use crate::error_messages::read_error_message;
use crate::save_files::{eq_ignore_case, file_name};
use crate::save_store::{EntryKind, SaveStore};
use crate::time::timestamp::Timestamp;

/// The files of one mode, relative to the saves folder.
#[derive(Clone, Debug, PartialEq)]
pub struct ModeFiles {
    /// The mode.
    pub mode: GameMode,
    /// Its files, relative to the saves folder, sorted.
    pub files: Vec<PathBuf>,
    /// Its characters taken, one per name regardless of case, in the order they were found.
    pub characters: Vec<KeptCharacter>,
}

/// A character whose files a copy takes.
#[derive(Clone, Debug, PartialEq)]
pub struct KeptCharacter {
    /// Its name: the base name of its save.
    pub name: String,
    /// Its folder, relative to the saves folder: empty for the active characters.
    pub folder: PathBuf,
    /// Its files, relative to the saves folder, sorted.
    pub files: Vec<PathBuf>,
}

/// What a copy takes from a saves folder, and what could not be read there.
#[derive(Clone, Debug, PartialEq)]
pub struct SelectedFiles {
    /// The files of each mode that has some.
    pub modes: Vec<ModeFiles>,
    /// The folders and saves that could not be listed or read.
    pub failures: Vec<CopyFailure>,
    /// The names of the characters whose save opens but whose content cannot be read: each one
    /// is also one of the failures.
    pub undecoded: Vec<String>,
}

/// The files of `saves_dir` of each mode that has some, in the order of [`GameMode::ALL`], and
/// the folders and saves that could not be listed or read, relative to `saves_dir`: a save whose
/// file cannot be opened has the reason of the system, one whose content cannot be read the
/// message of the scan ([`read_error_message`]) in `language`.
///
/// The mode of a character is read from its save without its items
/// ([`read_d2s_without_items`]): the game version and the hardcore flag lie before them, and
/// that reading refuses exactly the saves the scan cannot read. Of the characters of a mode
/// with the same name, the one whose save has the latest modification date is taken; at the
/// same date, the first one found: the active character, then the archive folders in the
/// order of their names.
pub fn files_by_mode(store: &dyn SaveStore, saves_dir: &Path, language: Language) -> SelectedFiles {
    let mut selection = Selection {
        store,
        saves_dir,
        language,
        found: Vec::new(),
        characters: Vec::new(),
        failures: Vec::new(),
        undecoded: Vec::new(),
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
        found,
        characters,
        failures,
        undecoded,
        ..
    } = selection;
    let modes = GameMode::ALL
        .into_iter()
        .filter_map(|mode| {
            let kept = newest_by_name(characters.iter().filter(|found| found.mode == mode));
            let mut files: Vec<PathBuf> = found
                .iter()
                .filter(|(of, _)| *of == mode)
                .map(|(_, file)| file.clone())
                .chain(kept.iter().flat_map(|character| character.files.clone()))
                .collect();
            files.sort();
            (!files.is_empty()).then_some(ModeFiles {
                mode,
                files,
                characters: kept,
            })
        })
        .collect();
    SelectedFiles {
        modes,
        failures,
        undecoded,
    }
}

/// Of `characters`, in the order they were found, the one of each name regardless of case
/// whose save was modified last, the first one found at the same date; in the order of the
/// first character found of each name.
fn newest_by_name<'a>(characters: impl Iterator<Item = &'a FoundCharacter>) -> Vec<KeptCharacter> {
    let mut newest: Vec<&FoundCharacter> = Vec::new();
    for character in characters {
        match newest
            .iter_mut()
            .find(|kept| eq_ignore_case(&kept.kept.name, &character.kept.name))
        {
            Some(kept) if character.modified > kept.modified => *kept = character,
            Some(_) => {}
            None => newest.push(character),
        }
    }
    newest.into_iter().map(|found| found.kept.clone()).collect()
}

/// A readable character of a supported mode found in the saves folder.
struct FoundCharacter {
    /// Its mode.
    mode: GameMode,
    /// Modification date of its save.
    modified: Timestamp,
    /// Its name, folder and files.
    kept: KeptCharacter,
}

/// A selection of the files of a saves folder in progress.
struct Selection<'a> {
    store: &'a dyn SaveStore,
    saves_dir: &'a Path,
    /// The language of the reasons of the failures.
    language: Language,
    /// The shared stashes taken so far, relative to the saves folder, each with its mode.
    found: Vec<(GameMode, PathBuf)>,
    /// The characters found so far, in order.
    characters: Vec<FoundCharacter>,
    /// The folders and saves that could not be listed or read.
    failures: Vec<CopyFailure>,
    /// The names of the characters whose save opens but whose content cannot be read.
    undecoded: Vec<String>,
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
                self.failures
                    .push(failure(folder, error.reason().to_owned()));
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

    /// Finds each character of the folder `folder` (relative), its files among `files`, with
    /// the mode read in its save and the modification date of its save; a save whose file,
    /// date or content cannot be read is a failure, and one read without a supported mode
    /// ([`character_mode`]) is ignored.
    fn characters(&mut self, folder: &Path, files: &[String]) {
        for save in files.iter().filter(|name| is_kind(name, "d2s")) {
            let relative = folder.join(save);
            let path = self.saves_dir.join(&relative);
            let read = self.store.read(&path).and_then(|bytes| {
                let modified = self.store.metadata(&path)?.modified;
                Ok((bytes, modified))
            });
            match read {
                Ok((bytes, modified)) => match character_mode(&bytes) {
                    Ok(Some(mode)) => {
                        let name = base_name(save);
                        self.characters.push(FoundCharacter {
                            mode,
                            modified,
                            kept: KeptCharacter {
                                name: name.to_owned(),
                                folder: folder.to_path_buf(),
                                files: files
                                    .iter()
                                    .filter(|file| is_file_of(file, name))
                                    .map(|file| folder.join(file))
                                    .collect(),
                            },
                        });
                    }
                    Ok(None) => {}
                    Err(error) => {
                        let reason = read_error_message(&error, self.language);
                        self.failures.push(failure(&relative, reason));
                        self.undecoded.push(base_name(save).to_owned());
                    }
                },
                Err(error) => self
                    .failures
                    .push(failure(&relative, error.reason().to_owned())),
            }
        }
    }
}

/// The mode of the character saved in `bytes`, none if its game version is no supported kind of
/// game (a Classic character, an unknown version); an error if its content cannot be read.
pub(crate) fn character_mode(bytes: &[u8]) -> Result<Option<GameMode>, ReadError> {
    let character = read_d2s_without_items(bytes)?;
    Ok(GameMode::of_character(
        character.game_version,
        character.hardcore,
    ))
}

/// Whether the file `name` has the extension `kind`, regardless of case.
fn is_kind(name: &str, kind: &str) -> bool {
    eq_ignore_case(extension(name), kind)
}

/// Whether the file `name` is one of the files of the character `character` (`RG-ARC-01`).
pub(crate) fn is_file_of(name: &str, character: &str) -> bool {
    eq_ignore_case(base_name(name), character) && is_character_extension(extension(name))
}

/// The failure on `path`, relative to the saves folder, for the reason `reason`.
fn failure(path: &Path, reason: String) -> CopyFailure {
    CopyFailure {
        file: path.display().to_string(),
        reason,
        temporary_left: None,
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use d2r_core::game_mode::GameMode;
    use d2r_game_data::game_kind::GameKind::{Expansion, Warlock};
    use d2r_game_data::language::Language;
    use d2r_test_tag::tag;

    use super::{KeptCharacter, ModeFiles, SelectedFiles, character_mode, files_by_mode};
    use crate::backup::CopyFailure;
    use crate::testing::disk::FakeDisk;
    use crate::testing::save_store::FakeStore;

    const LYDIA: &[u8] = include_bytes!("../../../../testdata/saves/Lydia.d2s");
    const HARDCORE: &[u8] = include_bytes!("../../../../testdata/saves/TestHardcore.d2s");
    const EXPANSION: &[u8] = include_bytes!("../../../../testdata/saves/Testexpension.d2s");
    const EXPANSION_HC: &[u8] = include_bytes!("../../../../testdata/saves/TestExpensionHC.d2s");
    const CLASSIC: &[u8] = include_bytes!("../../../../testdata/saves/TestClassic.d2s");

    const SAVES: &str = "saves";
    /// Position of the game version in a save of format 104 or later.
    const GAME_VERSION_OFFSET: usize = 248;

    fn paths(files: &[&str]) -> Vec<PathBuf> {
        files.iter().map(PathBuf::from).collect()
    }

    /// The files of the mode `mode` and its characters `characters`.
    fn mode_files(mode: GameMode, files: &[&str], characters: Vec<KeptCharacter>) -> ModeFiles {
        ModeFiles {
            mode,
            files: paths(files),
            characters,
        }
    }

    /// The character `name` of the folder `folder` and its files.
    fn kept(name: &str, folder: &str, files: &[&str]) -> KeptCharacter {
        KeptCharacter {
            name: name.to_owned(),
            folder: PathBuf::from(folder),
            files: paths(files),
        }
    }

    /// The files of Reign of the Warlock, softcore: those of the active character Lydia alone.
    fn lydia_alone() -> ModeFiles {
        mode_files(
            GameMode::new(Warlock, false),
            &["Lydia.d2s"],
            vec![kept("Lydia", "", &["Lydia.d2s"])],
        )
    }

    #[tag(integration)]
    #[test]
    fn of_a_name_in_several_folders_of_a_mode_only_the_most_recently_saved_character_is_taken() {
        let store = FakeStore::new(&[], &["Mules", "Old", "Hc"])
            .with_file("Lydia.d2s", Ok(LYDIA.to_vec()), 100)
            .with_file("Lydia.key", Ok(b"key".to_vec()), 900)
            .with_file("Mules/lydia.d2s", Ok(LYDIA.to_vec()), 200)
            .with_file("Mules/lydia.ma0", Ok(b"map".to_vec()), 0)
            .with_file("Old/LYDIA.d2s", Ok(LYDIA.to_vec()), 150)
            .with_file("Hc/Lydia.d2s", Ok(HARDCORE.to_vec()), 50);
        let SelectedFiles {
            modes, failures, ..
        } = files_by_mode(&store, SAVES.as_ref(), Language::En);
        let newest = ["Mules\\lydia.d2s", "Mules\\lydia.ma0"];
        assert_eq!(
            modes,
            [
                mode_files(
                    GameMode::new(Warlock, false),
                    &newest,
                    vec![kept("lydia", "Mules", &newest)]
                ),
                mode_files(
                    GameMode::new(Warlock, true),
                    &["Hc\\Lydia.d2s"],
                    vec![kept("Lydia", "Hc", &["Hc\\Lydia.d2s"])]
                ),
            ]
        );
        assert_eq!(failures, []);
    }

    #[tag(integration)]
    #[test]
    fn at_the_same_date_the_active_character_then_the_first_archive_folder_by_name_is_taken() {
        let store = FakeStore::new(&[], &["B", "A"])
            .with_file("B/Lydia.d2s", Ok(LYDIA.to_vec()), 100)
            .with_file("A/Lydia.d2s", Ok(LYDIA.to_vec()), 100);
        let SelectedFiles { modes, .. } = files_by_mode(&store, SAVES.as_ref(), Language::En);
        assert_eq!(modes[0].characters, [kept("Lydia", "A", &["A/Lydia.d2s"])]);
        let store = store.with_file("Lydia.d2s", Ok(LYDIA.to_vec()), 100);
        let SelectedFiles { modes, .. } = files_by_mode(&store, SAVES.as_ref(), Language::En);
        assert_eq!(modes, [lydia_alone()]);
    }

    #[tag(integration)]
    #[test]
    fn a_save_without_a_modification_date_is_a_failure_and_its_homonyms_are_taken() {
        let store = FakeStore::new(&[], &["Mules"])
            .with_file("Lydia.d2s", Ok(LYDIA.to_vec()), 900)
            .with_broken("Lydia.d2s")
            .with_file("Mules/Lydia.d2s", Ok(LYDIA.to_vec()), 100);
        let SelectedFiles {
            modes, failures, ..
        } = files_by_mode(&store, SAVES.as_ref(), Language::En);
        assert_eq!(
            modes[0].characters,
            [kept("Lydia", "Mules", &["Mules/Lydia.d2s"])]
        );
        assert_eq!(
            failures,
            [CopyFailure {
                file: "Lydia.d2s".to_owned(),
                reason: "vanished".to_owned(),
                temporary_left: None,
            }]
        );
    }

    #[tag(integration)]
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
        let SelectedFiles {
            modes, failures, ..
        } = files_by_mode(&disk, SAVES.as_ref(), Language::En);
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
                    ],
                    vec![kept("Lydia", "", &["LYDIA.ma0", "Lydia.d2s", "Lydia.key"])]
                ),
                mode_files(
                    GameMode::new(Warlock, true),
                    &["Mules/Hard.ctl", "Mules/Hard.d2s"],
                    vec![kept("Hard", "Mules", &["Mules/Hard.ctl", "Mules/Hard.d2s"])]
                ),
                mode_files(
                    GameMode::new(Expansion, false),
                    &["Mules/Old.d2s"],
                    vec![kept("Old", "Mules", &["Mules/Old.d2s"])]
                ),
                mode_files(
                    GameMode::new(Expansion, true),
                    &["Expansion/Hc.d2s", "SharedStashHardCoreV2.d2i"],
                    vec![kept("Hc", "Expansion", &["Expansion/Hc.d2s"])]
                ),
            ]
        );
        assert_eq!(failures, []);
    }

    #[tag(integration)]
    #[test]
    fn a_character_without_a_supported_mode_and_its_files_are_not_taken_nor_a_failure() {
        let mut unknown = LYDIA.to_vec();
        unknown[GAME_VERSION_OFFSET] = 7;
        assert_eq!(character_mode(&unknown), Ok(None));
        let disk = FakeDisk::default()
            .with_folder(SAVES)
            .with_file("saves/Classic.d2s", CLASSIC)
            .with_file("saves/Classic.key", "key")
            .with_file("saves/Unknown.d2s", unknown)
            .with_file("saves/Unknown.key", "key")
            .with_folder("saves/Folder.d2s")
            .with_folder("saves/.git")
            .with_file("saves/.git/Hidden.d2s", LYDIA)
            .with_folder("saves/Deep")
            .with_folder("saves/Deep/Deeper")
            .with_file("saves/Deep/Deeper/Lydia.d2s", LYDIA);
        assert_eq!(
            files_by_mode(&disk, SAVES.as_ref(), Language::En),
            SelectedFiles {
                modes: Vec::new(),
                failures: Vec::new(),
                undecoded: Vec::new(),
            }
        );
    }

    #[tag(integration)]
    #[test]
    fn a_save_whose_content_cannot_be_read_is_a_failure_and_its_files_are_not_taken() {
        let disk = FakeDisk::default()
            .with_folder(SAVES)
            .with_file("saves/Lydia.d2s", LYDIA)
            .with_folder("saves/Mules")
            .with_file("saves/Mules/Broken.d2s", "not a save")
            .with_file("saves/Mules/Broken.key", "key");
        let SelectedFiles {
            modes,
            failures,
            undecoded,
        } = files_by_mode(&disk, SAVES.as_ref(), Language::En);
        assert_eq!(
            failures,
            [CopyFailure {
                file: "Mules\\Broken.d2s".to_owned(),
                reason: "Not a valid .d2s file".to_owned(),
                temporary_left: None,
            }]
        );
        assert_eq!(undecoded, ["Broken"]);
        assert_eq!(modes, [lydia_alone()]);
    }

    #[tag(integration)]
    #[test]
    fn a_save_or_a_folder_that_cannot_be_read_is_a_failure_and_the_others_are_taken() {
        let disk = FakeDisk::default()
            .with_folder(SAVES)
            .with_file("saves/Locked.d2s", LYDIA)
            .with_unreadable("saves/Locked.d2s")
            .with_file("saves/Lydia.d2s", LYDIA)
            .with_folder("saves/Mules")
            .with_unlistable("saves/Mules");
        let SelectedFiles {
            modes,
            failures,
            undecoded,
        } = files_by_mode(&disk, SAVES.as_ref(), Language::En);
        assert_eq!(undecoded, Vec::<String>::new());
        assert_eq!(modes, [lydia_alone()]);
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

    #[tag(integration)]
    #[test]
    fn an_entry_that_is_neither_a_file_nor_a_folder_is_not_taken_nor_a_failure() {
        let store = FakeStore::new(&[], &[])
            .with_file("Lydia.d2s", Ok(LYDIA.to_vec()), 0)
            .with_broken("Ghost.d2s")
            .with_broken("Lydia.key");
        let SelectedFiles {
            modes, failures, ..
        } = files_by_mode(&store, SAVES.as_ref(), Language::En);
        assert_eq!(modes, [lydia_alone()]);
        assert_eq!(failures, []);
    }

    #[tag(unit)]
    #[test]
    fn a_saves_folder_that_cannot_be_listed_is_a_failure() {
        let disk = FakeDisk::default()
            .with_folder(SAVES)
            .with_unlistable(SAVES);
        let SelectedFiles {
            modes, failures, ..
        } = files_by_mode(&disk, SAVES.as_ref(), Language::En);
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
