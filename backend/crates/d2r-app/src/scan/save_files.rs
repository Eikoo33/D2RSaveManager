//! Save files and folders through the `SaveStore` port: files of a character, archive folders,
//! resolution of a folder name.

use std::path::{Path, PathBuf};

use d2r_core::save_files::{
    FolderNameError, base_name, extension, is_character_extension, is_set_aside_folder,
    may_be_archive_folder, validate_folder_name,
};

use crate::save_store::{SaveStore, SaveStoreError};

/// All the files of the character `name` in `folder`: regular files whose base name equals
/// `name` regardless of case ([`eq_ignore_case`]) and whose extension is a character's, sorted
/// by path (byte order of the names: upper case before lower case).
pub fn character_files(
    store: &dyn SaveStore,
    folder: &Path,
    name: &str,
) -> Result<Vec<PathBuf>, SaveStoreError> {
    let mut files: Vec<PathBuf> = store
        .list(folder)?
        .into_iter()
        .filter(|path| {
            let file_name = file_name(path);
            eq_ignore_case(base_name(&file_name), name)
                && is_character_extension(extension(&file_name))
                && store.is_regular_file(path)
        })
        .collect();
    files.sort();
    Ok(files)
}

/// Whether `dir` is an archive folder: a name that may be one, then a folder; the folder of
/// the set-aside versions only if it holds a character save at its top. The store is not
/// asked when the name already rules it out.
pub fn is_archive_folder(store: &dyn SaveStore, dir: &Path) -> bool {
    let name = file_name(dir);
    may_be_archive_folder(&name)
        && store.is_directory(dir)
        && (!is_set_aside_folder(&name) || holds_a_character_save(store, dir))
}

/// Whether `dir` is the folder of the versions set aside by a restore (`backup`, any case):
/// a folder without a character save at its top, otherwise it is an archive folder.
pub fn is_set_aside_versions_folder(store: &dyn SaveStore, dir: &Path) -> bool {
    is_set_aside_folder(&file_name(dir))
        && store.is_directory(dir)
        && !holds_a_character_save(store, dir)
}

/// Whether `dir` lists a regular file with the extension `d2s` (any ASCII case); an
/// unlistable folder holds none.
fn holds_a_character_save(store: &dyn SaveStore, dir: &Path) -> bool {
    store.list(dir).is_ok_and(|entries| {
        entries.iter().any(|path| {
            extension(&file_name(path)).eq_ignore_ascii_case("d2s") && store.is_regular_file(path)
        })
    })
}

/// Resolves a folder: none or blank is the root (active characters), otherwise a direct
/// sub-folder whose name is validated and trimmed.
pub fn resolve_folder(root: &Path, folder: Option<&str>) -> Result<PathBuf, FolderNameError> {
    match named(folder) {
        Some(name) => validate_folder_name(Some(name)).map(|name| root.join(name)),
        None => Ok(root.to_path_buf()),
    }
}

/// Resolves an existing folder as [`resolve_folder`] does, the name resolved by
/// [`existing_folder`].
pub(crate) fn resolve_existing_folder(
    store: &dyn SaveStore,
    root: &Path,
    folder: Option<&str>,
) -> Result<PathBuf, FolderNameError> {
    match named(folder) {
        Some(name) => existing_folder(store, root, name),
        None => Ok(root.to_path_buf()),
    }
}

/// The existing sub-folder `name` of `root`, its name validated and trimmed as a new one,
/// except that the name of the folder of the set-aside versions (`backup`, any case) is
/// accepted for an archive folder of the user ([`is_archive_folder`]: a character save at
/// its top, `RG-ARC-05`). The folder of the set-aside versions stays refused.
pub(crate) fn existing_folder(
    store: &dyn SaveStore,
    root: &Path,
    name: &str,
) -> Result<PathBuf, FolderNameError> {
    match validate_folder_name(Some(name)) {
        Err(reserved @ FolderNameError::ReservedForBackup { .. }) => {
            // the name passed the Windows rules: trimmed, it is the folder's
            Some(root.join(name.trim()))
                .filter(|dir| is_archive_folder(store, dir))
                .ok_or(reserved)
        }
        validated => validated.map(|name| root.join(name)),
    }
}

/// The name of a folder, none when it is missing or blank (the root).
fn named(folder: Option<&str>) -> Option<&str> {
    folder.filter(|folder| !folder.trim().is_empty())
}

/// Last component of a path, empty without one (`..`); invalid Unicode is replaced.
pub(crate) fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// Whether `path` exists, as a file or a folder.
pub(crate) fn exists(store: &dyn SaveStore, path: &Path) -> bool {
    store.is_regular_file(path) || store.is_directory(path)
}

/// Equality regardless of case, character by character, on the lower case of the simple upper
/// case (a simple case folding, close to the one of the Windows file names).
pub(crate) fn eq_ignore_case(a: &str, b: &str) -> bool {
    a.chars().map(case_key).eq(b.chars().map(case_key))
}

/// The lower case of the simple upper case of `c`. The simple upper case is the full one when
/// it is a single character, otherwise the character itself (`ß`); the simple lower case is
/// the first character of the full one (`İ` gives `i`).
fn case_key(c: char) -> char {
    let mut upper = c.to_uppercase();
    let simple_upper = match (upper.next(), upper.next()) {
        (Some(single), None) => single,
        _ => c,
    };
    simple_upper.to_lowercase().next().unwrap_or(simple_upper)
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use d2r_core::save_files::FolderNameError;

    use super::{
        character_files, existing_folder, exists, is_archive_folder, is_set_aside_versions_folder,
        resolve_existing_folder, resolve_folder,
    };
    use crate::save_store::SaveStoreError;
    use crate::testing::save_store::{FakeStore, SAVES, saves};

    fn all_saves(relatives: &[&str]) -> Vec<PathBuf> {
        relatives.iter().map(|r| saves(r)).collect()
    }

    #[test]
    fn the_files_of_a_character_are_its_regular_files_with_a_character_extension() {
        let store = FakeStore::new(
            &[
                "Azula.d2s",
                "Azula.key",
                "Azula.ma3",
                "Azula.MAP",
                "Azula.d2i",
                "Azula.txt",
                "Azula.fltr",
                "Azula",
                "Azula.x.d2s",
                "Azul.d2s",
                "Azulaa.d2s",
                "Mules/Azula.ctl",
            ],
            &["Azula.ctl", "Mules"],
        );
        assert_eq!(
            character_files(&store, Path::new(SAVES), "Azula"),
            Ok(all_saves(&[
                "Azula.MAP",
                "Azula.d2s",
                "Azula.key",
                "Azula.ma3"
            ]))
        );
    }

    #[test]
    fn the_name_of_a_character_is_compared_by_simple_case_folding() {
        let store = FakeStore::new(
            &[
                "AZULA.d2s",
                // Kelvin sign: lowered to an ASCII `k`
                "\u{212A}ara.d2s",
                // capital I with dot above: simply lowered to an ASCII `i`
                "\u{130}ris.d2s",
                // capital alpha with prosgegrammeni: simply lowered to the small letter
                "\u{1FBC}x.d2s",
                // long s: same upper case as `s`, but its own lower case
                "\u{17F}ora.d2s",
                // `ß` has no simple upper case: `STRASSE` is another name
                "STRASSE.d2s",
            ],
            &[],
        );
        let files = |name| character_files(&store, Path::new(SAVES), name);
        assert_eq!(files("azula"), Ok(all_saves(&["AZULA.d2s"])));
        assert_eq!(files("kara"), Ok(all_saves(&["\u{212A}ara.d2s"])));
        assert_eq!(files("iris"), Ok(all_saves(&["\u{130}ris.d2s"])));
        assert_eq!(files("\u{1FB3}x"), Ok(all_saves(&["\u{1FBC}x.d2s"])));
        assert_eq!(files("Sora"), Ok(all_saves(&["\u{17F}ora.d2s"])));
        assert_eq!(files("Stra\u{DF}e"), Ok(Vec::new()));
    }

    #[test]
    fn the_files_of_a_character_are_sorted_by_path() {
        // unsigned comparison of the encoded names: upper case before lower case
        let store = FakeStore::new(
            &[
                "azula.key",
                "Azula.d2s",
                "AZULA.ma1",
                "Azula.D2S",
                "azula.ctl",
            ],
            &[],
        );
        assert_eq!(
            character_files(&store, Path::new(SAVES), "Azula"),
            Ok(all_saves(&[
                "AZULA.ma1",
                "Azula.D2S",
                "Azula.d2s",
                "azula.ctl",
                "azula.key",
            ]))
        );
    }

    #[test]
    fn the_files_of_a_character_in_an_unlistable_folder_are_the_store_error() {
        let store = FakeStore::new(&["Azula.d2s"], &[]);
        assert_eq!(
            character_files(&store, &saves("Absent"), "Azula"),
            Err(SaveStoreError::Unlistable {
                folder: saves("Absent"),
                reason: "absent".to_string(),
            })
        );
    }

    #[test]
    fn a_regular_file_exists() {
        let store = FakeStore::new(&["Azula.d2s"], &[]);
        assert!(exists(&store, &saves("Azula.d2s")));
    }

    #[test]
    fn a_folder_exists() {
        let store = FakeStore::new(&[], &["Mules"]);
        assert!(exists(&store, &saves("Mules")));
    }

    #[test]
    fn nothing_at_a_path_does_not_exist() {
        let store = FakeStore::new(&["Azula.d2s"], &["Mules"]);
        assert!(!exists(&store, &saves("Absent")));
    }

    #[test]
    fn a_folder_with_a_plain_name_is_an_archive_folder() {
        let store = FakeStore::new(&[], &["Mules", "Mules 2", "a.b"]);
        for name in ["Mules", "Mules 2", "a.b"] {
            assert!(is_archive_folder(&store, &saves(name)), "{name}");
        }
        assert_eq!(store.queries(), all_saves(&["Mules", "Mules 2", "a.b"]));
    }

    #[test]
    fn an_entry_that_is_not_a_folder_is_not_an_archive_folder() {
        let store = FakeStore::new(&["Notes.txt"], &[]);
        assert!(!is_archive_folder(&store, &saves("Notes.txt")));
        assert!(!is_archive_folder(&store, &saves("Absent")));
        assert_eq!(store.queries(), all_saves(&["Notes.txt", "Absent"]));
    }

    #[test]
    fn a_backup_folder_holding_a_character_save_at_its_top_is_an_archive_folder() {
        for name in ["backup", "Backup", "BACKUP"] {
            let store = FakeStore::new(&[&format!("{name}/Lydia.D2S")], &[name]);
            assert!(is_archive_folder(&store, &saves(name)), "{name}");
        }
    }

    #[test]
    fn a_backup_folder_without_a_character_save_at_its_top_is_not_an_archive_folder() {
        // the folder a restore creates: its saves are two levels down
        let set_aside = FakeStore::new(
            &[
                "Backup/20261216/Lydia-143012/Lydia.d2s",
                "Backup/Notes.txt",
                "Backup/Shared.d2i",
            ],
            &[
                "Backup",
                "Backup/20261216",
                "Backup/20261216/Lydia-143012",
                "Backup/Old.d2s",
            ],
        )
        .with_broken("Backup/Gone.d2s");
        assert!(!is_archive_folder(&set_aside, &saves("Backup")));
        let unlistable =
            FakeStore::new(&["backup/Lydia.d2s"], &["backup"]).with_unlistable("backup");
        assert!(!is_archive_folder(&unlistable, &saves("backup")));
        // only the name of the set-aside folder is looked into
        let other = FakeStore::new(&[], &["Backups"]);
        assert!(is_archive_folder(&other, &saves("Backups")));
        assert_eq!(other.queries(), all_saves(&["Backups"]));
    }

    #[test]
    fn the_set_aside_versions_folder_is_a_backup_folder_without_a_character_save_at_its_top() {
        let store = FakeStore::new(
            &[
                "Backup/20261216/Lydia-143012/Lydia.d2s",
                "BACKUP/Lydia.d2s",
                "Mules/Azula.d2s",
            ],
            &[
                "Backup",
                "Backup/20261216",
                "Backup/20261216/Lydia-143012",
                "BACKUP",
                "Mules",
                "Backups",
            ],
        )
        .with_file("backup", Ok(Vec::new()), 0);
        assert!(is_set_aside_versions_folder(&store, &saves("Backup")));
        // a user archive folder of that name, a file of that name, another folder
        for name in ["BACKUP", "backup", "Mules", "Backups", "Absent"] {
            assert!(
                !is_set_aside_versions_folder(&store, &saves(name)),
                "{name}"
            );
        }
        // the store is not asked when the name already rules it out
        let other = FakeStore::new(&[], &["Mules"]);
        assert!(!is_set_aside_versions_folder(&other, &saves("Mules")));
        assert_eq!(other.queries(), Vec::<PathBuf>::new());
    }

    #[test]
    fn a_hidden_entry_or_a_save_file_is_not_an_archive_folder_without_asking_the_store() {
        let names = [
            ".git",
            "Azula.d2s",
            "Azula.KEY",
            "Coffre.d2i",
            "Filtre.fltr",
        ];
        let store = FakeStore::new(&[], &names);
        for name in names {
            assert!(!is_archive_folder(&store, &saves(name)), "{name}");
        }
        assert_eq!(store.queries(), Vec::<PathBuf>::new());
    }

    #[test]
    fn no_folder_or_a_blank_one_is_the_root() {
        let root = Path::new(SAVES);
        assert_eq!(resolve_folder(root, None), Ok(root.to_path_buf()));
        // blank: only Unicode whitespace, the non-breaking spaces and the next line included
        for folder in [
            "",
            " ",
            "\t\n\u{B}\u{C}\r",
            "\u{2003}\u{3000}\u{2028}",
            "\u{A0}\u{2007}\u{202F}\u{85}",
        ] {
            assert_eq!(
                resolve_folder(root, Some(folder)),
                Ok(root.to_path_buf()),
                "{folder:?}"
            );
        }
    }

    #[test]
    fn a_folder_is_resolved_trimmed_under_the_root() {
        assert_eq!(
            resolve_folder(Path::new(SAVES), Some(" Mules 2 ")),
            Ok(saves("Mules 2"))
        );
    }

    #[test]
    fn control_characters_are_not_blank_and_make_an_invalid_name() {
        let folder = "\u{1C}\u{1F}";
        assert_eq!(
            resolve_folder(Path::new(SAVES), Some(folder)),
            Err(FolderNameError::Invalid {
                name: folder.to_string()
            })
        );
    }

    #[test]
    fn an_invalid_or_reserved_folder_name_is_refused() {
        let root = Path::new(SAVES);
        for folder in ["a/b", "..", " fin. "] {
            assert_eq!(
                resolve_folder(root, Some(folder)),
                Err(FolderNameError::Invalid {
                    name: folder.to_string()
                }),
                "{folder:?}"
            );
        }
        assert_eq!(
            resolve_folder(root, Some(" con ")),
            Err(FolderNameError::Reserved {
                name: " con ".to_string()
            })
        );
    }

    /// The refusal of the name `name`, reserved for the folder of the set-aside versions.
    fn reserved_for_backup(name: &str) -> Result<PathBuf, FolderNameError> {
        Err(FolderNameError::ReservedForBackup {
            name: name.to_string(),
        })
    }

    /// An archive folder `Backup` of the user (a save at its top), the folder of the
    /// set-aside versions `backup` of another saves folder `other` (its save deeper), and
    /// `Mules`.
    fn backup_folders() -> FakeStore {
        FakeStore::new(
            &[
                "Backup/Lydia.d2s",
                "other/backup/20261216/Lydia-143012/Lydia.d2s",
            ],
            &[
                "Backup",
                "Mules",
                "other",
                "other/backup",
                "other/backup/20261216",
                "other/backup/20261216/Lydia-143012",
            ],
        )
    }

    #[test]
    fn an_existing_folder_is_validated_and_trimmed_without_asking_the_store() {
        let store = backup_folders();
        let root = Path::new(SAVES);
        assert_eq!(existing_folder(&store, root, " Mules "), Ok(saves("Mules")));
        assert_eq!(
            existing_folder(&store, root, "a|b"),
            Err(FolderNameError::Invalid {
                name: "a|b".to_string()
            })
        );
        assert_eq!(
            existing_folder(&store, root, ""),
            Err(FolderNameError::Empty)
        );
        assert_eq!(store.queries(), Vec::<PathBuf>::new());
    }

    #[test]
    fn an_existing_backup_folder_is_resolved_only_when_it_is_an_archive_folder() {
        let store = backup_folders();
        assert_eq!(
            existing_folder(&store, Path::new(SAVES), " Backup "),
            Ok(saves("Backup"))
        );
        // the folder of the set-aside versions, or none of that name
        assert_eq!(
            existing_folder(&store, &saves("other"), "backup"),
            reserved_for_backup("backup")
        );
        assert_eq!(
            existing_folder(&store, &saves("Mules"), "BACKUP"),
            reserved_for_backup("BACKUP")
        );
    }

    #[test]
    fn an_existing_folder_none_or_blank_is_the_root() {
        let store = backup_folders();
        let root = Path::new(SAVES);
        for folder in [None, Some(""), Some(" \u{A0}")] {
            assert_eq!(
                resolve_existing_folder(&store, root, folder),
                Ok(root.to_path_buf()),
                "{folder:?}"
            );
        }
        assert_eq!(store.queries(), Vec::<PathBuf>::new());
        assert_eq!(
            resolve_existing_folder(&store, root, Some(" Backup ")),
            Ok(saves("Backup"))
        );
        assert_eq!(
            resolve_existing_folder(&store, &saves("other"), Some("backup")),
            reserved_for_backup("backup")
        );
    }
}
