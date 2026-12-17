//! The favourite lists (`FavouritesStore` port): folder `favourites/` of the data folder, one
//! file `<list name>.json` per list holding `{"name":…,"entries":[…]}`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use d2r_app::favourites::favourite_list::{FavouriteList, same_name};
use d2r_app::favourites::favourites_store::{FavouritesStore, LoadedLists, UnreadableList};

use crate::versioned_json;

/// Folder of the lists, in the data folder.
const FOLDER: &str = "favourites";

/// Extension added to the file of a list while it is renamed (`<list name>.json.renamed`).
const RENAMED: &str = "renamed";

/// The favourite lists of a data folder.
#[derive(Clone, Debug)]
pub struct JsonFavouritesStore {
    folder: PathBuf,
}

impl JsonFavouritesStore {
    /// The favourite lists of the data folder `data_dir` (`JsonSettingsStore::data_dir`).
    pub fn new(data_dir: &Path) -> Self {
        JsonFavouritesStore {
            folder: data_dir.join(FOLDER),
        }
    }

    /// The `.json` files of the folder of the lists (extension regardless of case).
    fn list_files(&self) -> io::Result<impl Iterator<Item = ListFile>> {
        let entries = fs::read_dir(&self.folder)?;
        Ok(entries
            .flatten()
            .filter_map(|entry| ListFile::of(&entry.path())))
    }

    /// The file of the list `name`, regardless of case, if there is one.
    fn file_of(&self, name: &str) -> io::Result<Option<PathBuf>> {
        let mut files = self.list_files()?;
        Ok(files
            .find(|file| same_name(&file.name, name))
            .map(|file| file.path))
    }

    /// The file of the list `name`, regardless of case; `NotFound` if there is none.
    fn existing_file_of(&self, name: &str) -> io::Result<PathBuf> {
        self.file_of(name)?
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, format!("no list {name}")))
    }
}

impl FavouritesStore for JsonFavouritesStore {
    fn load(&self) -> Result<LoadedLists, String> {
        let mut loaded = LoadedLists::default();
        let entries = match fs::read_dir(&self.folder) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(loaded),
            Err(error) => return Err(format!("{}: {error}", self.folder.display())),
        };
        let (aside, mut paths): (Vec<_>, Vec<_>) = entries
            .flatten()
            .map(|entry| entry.path())
            .partition(|path| has_extension(path, RENAMED));
        for renamed in aside {
            take_back(&renamed, &mut paths);
        }
        for file in paths.iter().filter_map(|path| ListFile::of(path)) {
            match file.read() {
                Ok(list) => loaded.lists.push(list),
                Err(reason) => loaded.unreadable.push(UnreadableList {
                    file: file.file,
                    name: file.name,
                    reason,
                }),
            }
        }
        Ok(loaded)
    }

    fn save(&self, list: &FavouriteList) -> io::Result<()> {
        fs::create_dir_all(&self.folder)?;
        let file = match self.file_of(&list.name)? {
            Some(file) => file,
            None => self.folder.join(format!("{}.json", list.name)),
        };
        versioned_json::save(&file, list)
    }

    fn rename(&self, old_name: &str, list: &FavouriteList) -> io::Result<()> {
        // the old file is moved aside first: on Windows, the new name may be the old one in
        // another case, and writing the new file would then replace the old one, deleted next
        let old = self.existing_file_of(old_name)?;
        let mut aside = old.as_os_str().to_owned();
        aside.push(".");
        aside.push(RENAMED);
        fs::rename(&old, &aside)?;
        if let Err(error) = self.save(list) {
            let _ = fs::rename(&aside, &old);
            return Err(error);
        }
        fs::remove_file(aside)
    }

    fn delete(&self, name: &str) -> io::Result<()> {
        fs::remove_file(self.existing_file_of(name)?)
    }
}

/// The file `renamed` of a list left aside by an interrupted rename, taken back to its
/// `.json` name and added to `paths` (the other files of the folder) when no file of `paths`
/// stands for its list; left untouched otherwise. Logged either way.
fn take_back(renamed: &Path, paths: &mut Vec<PathBuf>) {
    let json = renamed.with_extension("");
    let Some(list) = ListFile::of(&json) else {
        return;
    };
    let file = file_name(renamed);
    let exists = paths
        .iter()
        .filter_map(|path| ListFile::of(path))
        .any(|other| same_name(&other.name, &list.name));
    if exists {
        tracing::warn!(
            "The favourite list {file} of an interrupted rename is ignored: the list exists"
        );
        return;
    }
    match fs::rename(renamed, &json) {
        Ok(()) => {
            tracing::warn!("The favourite list {file} of an interrupted rename is taken back");
            paths.push(json);
        }
        Err(error) => tracing::warn!(
            "The favourite list {file} of an interrupted rename cannot be taken back: {error}"
        ),
    }
}

/// Whether the file `path` has the extension `extension`, regardless of case.
fn has_extension(path: &Path, extension: &str) -> bool {
    path.extension()
        .is_some_and(|actual| actual.eq_ignore_ascii_case(extension))
}

/// The name of the file `path`.
fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// A `.json` file of the folder of the lists.
struct ListFile {
    path: PathBuf,
    /// Name of the file, for the logs.
    file: String,
    /// Name of the list it stands for: the name of the file without its extension.
    name: String,
}

impl ListFile {
    /// The file `path`, if it is a `.json` file (extension regardless of case).
    fn of(path: &Path) -> Option<Self> {
        has_extension(path, "json").then(|| ListFile {
            path: path.to_owned(),
            file: file_name(path),
            name: path
                .file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
                .unwrap_or_default(),
        })
    }

    /// The list of the file; why it cannot be read otherwise.
    fn read(&self) -> Result<FavouriteList, String> {
        versioned_json::load(&self.path)?.ok_or_else(|| "not a file".to_owned())
    }
}

#[cfg(test)]
mod tests {
    use std::fs::{self, OpenOptions};
    use std::os::windows::fs::OpenOptionsExt;
    use std::path::PathBuf;

    use d2r_app::favourites::favourite_list::{FavouriteList, StoredFavourite};
    use d2r_app::favourites::favourites_store::{FavouritesStore, LoadedLists};
    use d2r_app::testing::log_capture::captured;
    use tempfile::TempDir;
    use tracing::Level;

    use super::JsonFavouritesStore;

    fn list(name: &str) -> FavouriteList {
        FavouriteList {
            name: name.to_owned(),
            entries: vec![StoredFavourite {
                id: "0a1b2c3d".to_owned(),
                name: "Tal Rasha's Guardianship".to_owned(),
                base_name: "Lacquered Plate".to_owned(),
                quality: "set".to_owned(),
                code: "uth".to_owned(),
                category: "tors".to_owned(),
                graphic: None,
                unique_id: None,
                set_item_id: Some(81),
                inv_width: 2,
                inv_height: 3,
                last_seen: None,
            }],
        }
    }

    const WRITTEN: &str = concat!(
        r#"{"version":1,"name":"Tal Rasha","entries":[{"id":"0a1b2c3d","name":"Tal Rasha's Guardianship","#,
        r#""baseName":"Lacquered Plate","quality":"set","code":"uth","category":"tors","#,
        r#""graphic":null,"uniqueId":null,"setItemId":81,"invWidth":2,"invHeight":3,"#,
        r#""lastSeen":null}]}"#
    );

    #[test]
    fn a_list_written_before_the_last_location_of_its_entries_is_read() {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(folder(&dir)).expect("folder");
        let before = WRITTEN.replace(r#","lastSeen":null"#, "");
        fs::write(folder(&dir).join("Tal Rasha.json"), before).expect("written");
        assert_eq!(
            JsonFavouritesStore::new(dir.path()).load(),
            Ok(LoadedLists {
                lists: vec![list("Tal Rasha")],
                unreadable: Vec::new(),
            })
        );
    }

    fn folder(dir: &TempDir) -> PathBuf {
        dir.path().join("favourites")
    }

    /// The names of the files of the folder of the lists, sorted.
    fn files(dir: &TempDir) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(folder(dir))
            .expect("listed")
            .map(|entry| {
                entry
                    .expect("entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        names.sort();
        names
    }

    #[test]
    fn a_list_is_written_in_its_own_file_and_read_back() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonFavouritesStore::new(dir.path());
        store.save(&list("Tal Rasha")).expect("written");
        assert_eq!(files(&dir), ["Tal Rasha.json"]);
        assert_eq!(
            fs::read_to_string(folder(&dir).join("Tal Rasha.json")).expect("read"),
            WRITTEN
        );
        assert_eq!(
            store.load(),
            Ok(LoadedLists {
                lists: vec![list("Tal Rasha")],
                unreadable: Vec::new(),
            })
        );
    }

    #[test]
    fn a_list_replaces_the_file_of_its_name_regardless_of_case() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonFavouritesStore::new(dir.path());
        store
            .save(&FavouriteList::new("tal rasha".to_owned()))
            .expect("written");
        store.save(&list("Tal Rasha")).expect("replaced");
        assert_eq!(files(&dir), ["tal rasha.json"]);
        assert_eq!(
            fs::read_to_string(folder(&dir).join("tal rasha.json")).expect("read"),
            WRITTEN
        );
    }

    #[test]
    fn a_renamed_list_is_written_under_its_new_name_and_its_old_file_removed() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonFavouritesStore::new(dir.path());
        store.save(&list("Runes")).expect("written");
        store.rename("runes", &list("Tal Rasha")).expect("renamed");
        assert_eq!(files(&dir), ["Tal Rasha.json"]);
        assert_eq!(
            fs::read_to_string(folder(&dir).join("Tal Rasha.json")).expect("read"),
            WRITTEN
        );
    }

    #[test]
    fn a_list_renamed_by_its_case_only_takes_the_new_case() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonFavouritesStore::new(dir.path());
        store.save(&list("tal rasha")).expect("written");
        store
            .rename("tal rasha", &list("Tal Rasha"))
            .expect("renamed");
        assert_eq!(files(&dir), ["Tal Rasha.json"]);
        assert_eq!(
            fs::read_to_string(folder(&dir).join("Tal Rasha.json")).expect("read"),
            WRITTEN
        );
    }

    #[test]
    fn a_rename_that_cannot_be_written_keeps_the_old_list() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonFavouritesStore::new(dir.path());
        store.save(&list("runes")).expect("written");
        fs::create_dir_all(folder(&dir).join("Tal Rasha.json.tmp")).expect("a folder in the way");
        assert!(store.rename("runes", &list("Tal Rasha")).is_err());
        assert_eq!(files(&dir), ["Tal Rasha.json.tmp", "runes.json"]);
        assert_eq!(store.load().expect("listed").lists, [list("runes")]);
    }

    #[test]
    fn a_list_without_file_is_neither_renamed_nor_deleted() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonFavouritesStore::new(dir.path());
        store.save(&list("Runes")).expect("written");
        let not_found = |result: std::io::Result<()>| {
            result.expect_err("no list").kind() == std::io::ErrorKind::NotFound
        };
        assert!(not_found(store.rename("Gems", &list("Tal Rasha"))));
        assert!(not_found(store.delete("Gems")));
        assert_eq!(files(&dir), ["Runes.json"]);
    }

    #[test]
    fn a_deleted_list_loses_its_file_regardless_of_case() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonFavouritesStore::new(dir.path());
        store.save(&list("Tal Rasha")).expect("written");
        store.save(&list("Runes")).expect("written");
        store.delete("tal rasha").expect("deleted");
        assert_eq!(files(&dir), ["Runes.json"]);
    }

    #[test]
    fn a_list_left_aside_by_an_interrupted_rename_is_taken_back() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonFavouritesStore::new(dir.path());
        store.save(&list("Tal Rasha")).expect("written");
        fs::rename(
            folder(&dir).join("Tal Rasha.json"),
            folder(&dir).join("Tal Rasha.json.renamed"),
        )
        .expect("set aside");
        let (loaded, logs) = captured(|| store.load());
        assert_eq!(loaded.expect("listed").lists, [list("Tal Rasha")]);
        assert_eq!(files(&dir), ["Tal Rasha.json"]);
        assert_eq!(
            fs::read_to_string(folder(&dir).join("Tal Rasha.json")).expect("read"),
            WRITTEN
        );
        assert_eq!(
            logs,
            [(
                Level::WARN,
                "The favourite list Tal Rasha.json.renamed of an interrupted rename is taken back"
                    .to_owned()
            )]
        );
    }

    #[test]
    fn a_list_left_aside_whose_list_exists_is_left_untouched_and_ignored() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonFavouritesStore::new(dir.path());
        store.save(&list("Tal Rasha")).expect("written");
        fs::write(folder(&dir).join("tal rasha.json.renamed"), "{").expect("written");
        let (loaded, logs) = captured(|| store.load());
        assert_eq!(loaded.expect("listed").lists, [list("Tal Rasha")]);
        assert_eq!(files(&dir), ["Tal Rasha.json", "tal rasha.json.renamed"]);
        assert_eq!(
            fs::read_to_string(folder(&dir).join("tal rasha.json.renamed")).expect("kept"),
            "{"
        );
        assert_eq!(
            logs,
            [(
                Level::WARN,
                "The favourite list tal rasha.json.renamed of an interrupted rename is ignored: \
                 the list exists"
                    .to_owned()
            )]
        );
    }

    #[test]
    fn a_list_left_aside_that_cannot_be_taken_back_is_kept_and_logged() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonFavouritesStore::new(dir.path());
        store.save(&list("Tal Rasha")).expect("written");
        let renamed = folder(&dir).join("Tal Rasha.json.renamed");
        fs::rename(folder(&dir).join("Tal Rasha.json"), &renamed).expect("set aside");
        // opened without sharing: Windows refuses to rename it
        let held = OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&renamed)
            .expect("held");
        let (loaded, logs) = captured(|| store.load());
        drop(held);
        assert_eq!(loaded, Ok(LoadedLists::default()));
        assert_eq!(files(&dir), ["Tal Rasha.json.renamed"]);
        assert_eq!(logs.len(), 1);
        assert_eq!(logs[0].0, Level::WARN);
        assert!(
            logs[0].1.starts_with(
                "The favourite list Tal Rasha.json.renamed of an interrupted rename cannot be \
                 taken back: "
            ),
            "{}",
            logs[0].1
        );
    }

    #[test]
    fn a_folder_that_cannot_be_created_fails_the_write() {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(folder(&dir), "").expect("a file in the way");
        let store = JsonFavouritesStore::new(dir.path());
        assert!(store.save(&list("Tal Rasha")).is_err());
    }

    #[test]
    fn a_file_that_cannot_be_replaced_fails_the_write_without_leaving_a_temporary_one() {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(folder(&dir).join("Tal Rasha.json")).expect("a folder in the way");
        let store = JsonFavouritesStore::new(dir.path());
        assert!(store.save(&list("Tal Rasha")).is_err());
        assert_eq!(files(&dir), ["Tal Rasha.json"]);
        assert!(folder(&dir).join("Tal Rasha.json").is_dir());
    }

    #[test]
    fn a_file_that_is_not_a_list_is_reported_and_kept_and_other_files_are_ignored() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonFavouritesStore::new(dir.path());
        store.save(&list("Tal Rasha")).expect("written");
        fs::write(folder(&dir).join("Broken.json"), "{").expect("written");
        fs::write(folder(&dir).join("Gems.JSON"), [0xff, 0xfe]).expect("written");
        fs::write(
            folder(&dir).join("Next.json"),
            r#"{"version":2,"name":"Next","entries":[]}"#,
        )
        .expect("written");
        fs::create_dir_all(folder(&dir).join("Runes.json")).expect("a folder named as a list");
        fs::write(folder(&dir).join("Runes.json.tmp"), "{").expect("written");
        fs::write(folder(&dir).join("notes.txt"), "{").expect("written");
        fs::write(folder(&dir).join("notes.txt.renamed"), "{").expect("written");
        fs::write(folder(&dir).join("json"), "{").expect("written");
        let mut loaded = store.load().expect("listed");
        loaded.unreadable.sort_by(|a, b| a.file.cmp(&b.file));
        assert_eq!(loaded.lists, [list("Tal Rasha")]);
        assert!(folder(&dir).join("notes.txt.renamed").is_file());
        let unreadable: Vec<_> = loaded
            .unreadable
            .iter()
            .map(|file| (file.file.as_str(), file.name.as_str()))
            .collect();
        assert_eq!(
            unreadable,
            [
                ("Broken.json", "Broken"),
                ("Gems.JSON", "Gems"),
                ("Next.json", "Next"),
                ("Runes.json", "Runes")
            ]
        );
        assert!(loaded.unreadable[0].reason.contains("EOF"));
        assert!(loaded.unreadable[1].reason.contains("UTF-8"));
        assert!(
            loaded.unreadable[2]
                .reason
                .ends_with(": unsupported version 2")
        );
        assert_eq!(loaded.unreadable[3].reason, "not a file");
        assert_eq!(
            fs::read_to_string(folder(&dir).join("Broken.json")).expect("kept"),
            "{"
        );
    }

    #[test]
    fn a_folder_that_cannot_be_listed_cannot_be_read() {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(folder(&dir), "").expect("a file in the way");
        let reason = JsonFavouritesStore::new(dir.path())
            .load()
            .expect_err("not listed");
        assert!(
            reason.starts_with(&format!("{}: ", folder(&dir).display())),
            "{reason}"
        );
    }

    #[test]
    fn an_absent_folder_holds_no_list() {
        let dir = TempDir::new().expect("temporary folder");
        assert_eq!(
            JsonFavouritesStore::new(dir.path()).load(),
            Ok(LoadedLists::default())
        );
    }
}
