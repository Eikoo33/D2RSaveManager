//! Save files and folders through the `SaveStore` port: files of a character, archive folders,
//! resolution of a folder name.

use std::path::{Path, PathBuf};

use d2r_core::save_files::{
    FolderNameError, base_name, extension, is_character_extension, may_be_archive_folder,
    validate_folder_name,
};
use d2r_core::text::not_blank;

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

/// Whether `dir` is an archive folder: a name that may be one, then a folder. The store is not
/// asked when the name already rules it out.
pub fn is_archive_folder(store: &dyn SaveStore, dir: &Path) -> bool {
    may_be_archive_folder(&file_name(dir)) && store.is_directory(dir)
}

/// Resolves a folder: none or blank is the root (active characters), otherwise a direct
/// sub-folder whose name is validated and trimmed.
pub fn resolve_folder(root: &Path, folder: Option<&str>) -> Result<PathBuf, FolderNameError> {
    match not_blank(folder) {
        Some(name) => validate_folder_name(Some(name)).map(|name| root.join(name)),
        None => Ok(root.to_path_buf()),
    }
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
pub fn case_key(c: char) -> char {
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
    use d2r_test_tag::tag;

    use super::{character_files, exists, is_archive_folder, resolve_folder};
    use crate::save_store::SaveStoreError;
    use crate::testing::save_store::{FakeStore, SAVES, saves};

    fn all_saves(relatives: &[&str]) -> Vec<PathBuf> {
        relatives.iter().map(|r| saves(r)).collect()
    }

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn a_regular_file_exists() {
        let store = FakeStore::new(&["Azula.d2s"], &[]);
        assert!(exists(&store, &saves("Azula.d2s")));
    }

    #[tag(unit)]
    #[test]
    fn a_folder_exists() {
        let store = FakeStore::new(&[], &["Mules"]);
        assert!(exists(&store, &saves("Mules")));
    }

    #[tag(unit)]
    #[test]
    fn nothing_at_a_path_does_not_exist() {
        let store = FakeStore::new(&["Azula.d2s"], &["Mules"]);
        assert!(!exists(&store, &saves("Absent")));
    }

    #[tag(unit)]
    #[test]
    fn a_folder_with_a_plain_name_is_an_archive_folder() {
        let store = FakeStore::new(&[], &["Mules", "Mules 2", "a.b"]);
        for name in ["Mules", "Mules 2", "a.b"] {
            assert!(is_archive_folder(&store, &saves(name)), "{name}");
        }
        assert_eq!(store.queries(), all_saves(&["Mules", "Mules 2", "a.b"]));
    }

    #[tag(unit)]
    #[test]
    fn an_entry_that_is_not_a_folder_is_not_an_archive_folder() {
        let store = FakeStore::new(&["Notes.txt"], &[]);
        assert!(!is_archive_folder(&store, &saves("Notes.txt")));
        assert!(!is_archive_folder(&store, &saves("Absent")));
        assert_eq!(store.queries(), all_saves(&["Notes.txt", "Absent"]));
    }

    #[tag(unit)]
    #[test]
    fn a_backup_folder_is_an_archive_folder_with_or_without_a_save_at_its_top() {
        let store = FakeStore::new(
            &["Backup/20261216/Lydia-143012/Lydia.d2s", "Backup/Notes.txt"],
            &["Backup", "Backup/20261216", "Backup/20261216/Lydia-143012"],
        );
        assert!(is_archive_folder(&store, &saves("Backup")));
        // like any other folder, only the folder itself is looked at
        assert_eq!(store.queries(), all_saves(&["Backup"]));
    }

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn a_folder_is_resolved_trimmed_under_the_root() {
        assert_eq!(
            resolve_folder(Path::new(SAVES), Some(" Mules 2 ")),
            Ok(saves("Mules 2"))
        );
    }

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn a_folder_named_backup_is_resolved_like_any_other() {
        assert_eq!(
            resolve_folder(Path::new(SAVES), Some(" Backup ")),
            Ok(saves("Backup"))
        );
        assert_eq!(
            resolve_folder(&saves("other"), Some("backup")),
            Ok(saves("other").join("backup"))
        );
    }
}
