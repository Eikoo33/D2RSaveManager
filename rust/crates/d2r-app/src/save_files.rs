//! Save files and folders through the `SaveStore` port (port of the input-output part of the
//! Java `SaveFiles`): files of a character, archive folders, resolution of a folder name.

use std::path::{Path, PathBuf};

use d2r_core::save_files::{
    FolderNameError, base_name, extension, is_character_extension, may_be_archive_folder,
    validate_folder_name,
};

use crate::save_store::{SaveStore, SaveStoreError};

/// All the files of the character `name` in `folder`: regular files whose base name equals
/// `name` regardless of case (like `equalsIgnoreCase` in Java) and whose extension is a
/// character's, sorted like Java paths (unsigned comparison of the encoded names).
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
            equals_ignore_case(base_name(&file_name), name)
                && is_character_extension(extension(&file_name))
                && store.is_regular_file(path)
        })
        .collect();
    files.sort();
    Ok(files)
}

/// Whether `dir` is an archive folder: a name that may be one, then a folder. The store is
/// not asked when the name already rules it out.
pub fn is_archive_folder(store: &dyn SaveStore, dir: &Path) -> bool {
    may_be_archive_folder(&file_name(dir)) && store.is_directory(dir)
}

/// Resolves a folder: none or blank is the root (active characters), otherwise a direct
/// sub-folder whose name is validated and trimmed.
pub fn resolve_folder(root: &Path, folder: Option<&str>) -> Result<PathBuf, FolderNameError> {
    match folder {
        Some(folder) if !is_blank(folder) => {
            validate_folder_name(Some(folder)).map(|name| root.join(name))
        }
        _ => Ok(root.to_path_buf()),
    }
}

/// Last component of a path, empty without one (`..`); invalid Unicode is replaced.
fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// Equality regardless of case, like `String.equalsIgnoreCase` in Java: character by
/// character, on the lower case of the simple upper case.
fn equals_ignore_case(a: &str, b: &str) -> bool {
    a.chars().map(case_key).eq(b.chars().map(case_key))
}

/// `Character.toLowerCase(Character.toUpperCase(c))` in Java. The simple upper case is the
/// full one when it is a single character, otherwise the character itself (`ß`); the simple
/// lower case is the first character of the full one (`İ` gives `i`).
fn case_key(c: char) -> char {
    let mut upper = c.to_uppercase();
    let simple_upper = match (upper.next(), upper.next()) {
        (Some(single), None) => single,
        _ => c,
    };
    simple_upper.to_lowercase().next().unwrap_or(simple_upper)
}

/// Whether a text is empty or only whitespace, like `String.isBlank` in Java.
fn is_blank(text: &str) -> bool {
    text.chars().all(is_java_whitespace)
}

/// Whitespace like `Character.isWhitespace` in Java: the Unicode separators except the
/// non-breaking ones, the controls `\t` to `\r` and `\u{1C}` to `\u{1F}`, but not `\u{85}`.
fn is_java_whitespace(c: char) -> bool {
    matches!(c, '\u{1C}'..='\u{1F}')
        || (c.is_whitespace() && !matches!(c, '\u{85}' | '\u{A0}' | '\u{2007}' | '\u{202F}'))
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::path::{Path, PathBuf};

    use d2r_core::save_files::FolderNameError;

    use super::{character_files, is_archive_folder, resolve_folder};
    use crate::save_store::{SaveStore, SaveStoreError};

    const SAVES: &str = "saves";

    /// Hand-written store: regular files and folders, and the paths whose kind was asked.
    struct FakeStore {
        files: Vec<PathBuf>,
        directories: Vec<PathBuf>,
        queries: RefCell<Vec<PathBuf>>,
    }

    impl FakeStore {
        /// Paths relative to `saves`, which is always a folder.
        fn new(files: &[&str], directories: &[&str]) -> Self {
            let mut all_directories = vec![PathBuf::from(SAVES)];
            all_directories.extend(directories.iter().map(|d| saves(d)));
            FakeStore {
                files: files.iter().map(|f| saves(f)).collect(),
                directories: all_directories,
                queries: RefCell::new(Vec::new()),
            }
        }

        fn queries(&self) -> Vec<PathBuf> {
            self.queries.borrow().clone()
        }
    }

    impl SaveStore for FakeStore {
        fn list(&self, folder: &Path) -> Result<Vec<PathBuf>, SaveStoreError> {
            if !self.directories.iter().any(|d| d == folder) {
                return Err(SaveStoreError::Unlistable {
                    folder: folder.to_path_buf(),
                    reason: "absent".to_string(),
                });
            }
            Ok(self
                .files
                .iter()
                .chain(&self.directories)
                .filter(|p| p.parent() == Some(folder))
                .cloned()
                .collect())
        }

        fn is_regular_file(&self, path: &Path) -> bool {
            self.queries.borrow_mut().push(path.to_path_buf());
            self.files.iter().any(|f| f == path)
        }

        fn is_directory(&self, path: &Path) -> bool {
            self.queries.borrow_mut().push(path.to_path_buf());
            self.directories.iter().any(|d| d == path)
        }
    }

    fn saves(relative: &str) -> PathBuf {
        Path::new(SAVES).join(relative)
    }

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
    fn the_name_of_a_character_is_compared_like_java_equals_ignore_case() {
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
    fn the_files_of_a_character_are_sorted_like_java_paths() {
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
        // blank like `isBlank` in Java (`Character.isWhitespace`): separators `\u{1C}` to
        // `\u{1F}` included, the line and paragraph separators too
        for folder in [
            "",
            " ",
            "\t\n\u{B}\u{C}\r",
            "\u{1C}\u{1F}",
            "\u{2003}\u{3000}\u{2028}",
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
    fn a_space_that_java_does_not_count_as_blank_is_a_folder_name() {
        // non-breaking spaces and the next line control are not whitespace in Java
        for folder in ["\u{A0}", "\u{2007}", "\u{202F}", "\u{85}"] {
            assert_eq!(
                resolve_folder(Path::new(SAVES), Some(folder)),
                Ok(saves(folder)),
                "{folder:?}"
            );
        }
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
}
