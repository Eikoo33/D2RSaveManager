//! The favourite lists (`FavouritesStore` port): folder `favourites/` of the data folder, one
//! file `<list name>.json` per list holding `{"name":…,"entries":[…]}`.

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use d2r_app::favourites::favourite_list::{FavouriteList, same_name};
use d2r_app::favourites::favourites_store::{FavouritesStore, LoadedLists, UnreadableList};

use crate::versioned_json::write_through_temporary;

/// Folder of the lists, in the data folder.
const FOLDER: &str = "favourites";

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
        let files = match self.list_files() {
            Ok(files) => files,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(loaded),
            Err(error) => return Err(format!("{}: {error}", self.folder.display())),
        };
        for file in files {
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
        write_through_temporary(&file, &serde_json::to_string(list)?)
    }

    fn rename(&self, old_name: &str, list: &FavouriteList) -> io::Result<()> {
        // the old file is moved aside first: on Windows, the new name may be the old one in
        // another case, and writing the new file would then replace the old one, deleted next
        let old = self.existing_file_of(old_name)?;
        let mut aside = old.as_os_str().to_owned();
        aside.push(".renamed");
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
        let is_json = path.extension()?.eq_ignore_ascii_case("json");
        let lossy = |name: Option<&OsStr>| name.map(|name| name.to_string_lossy().into_owned());
        is_json.then(|| ListFile {
            path: path.to_owned(),
            file: lossy(path.file_name()).unwrap_or_default(),
            name: lossy(path.file_stem()).unwrap_or_default(),
        })
    }

    /// The list of the file; why it cannot be read otherwise.
    fn read(&self) -> Result<FavouriteList, String> {
        let text = fs::read_to_string(&self.path).map_err(|error| error.to_string())?;
        serde_json::from_str(&text).map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use d2r_app::favourites::favourite_list::{FavouriteList, StoredFavourite};
    use d2r_app::favourites::favourites_store::{FavouritesStore, LoadedLists};
    use tempfile::TempDir;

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
            }],
        }
    }

    const WRITTEN: &str = concat!(
        r#"{"name":"Tal Rasha","entries":[{"id":"0a1b2c3d","name":"Tal Rasha's Guardianship","#,
        r#""baseName":"Lacquered Plate","quality":"set","code":"uth","category":"tors","#,
        r#""graphic":null,"uniqueId":null,"setItemId":81,"invWidth":2,"invHeight":3}]}"#
    );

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
        fs::write(folder(&dir).join("Runes.json.tmp"), "{").expect("written");
        fs::write(folder(&dir).join("notes.txt"), "{").expect("written");
        fs::write(folder(&dir).join("json"), "{").expect("written");
        let mut loaded = store.load().expect("listed");
        loaded.unreadable.sort_by(|a, b| a.file.cmp(&b.file));
        assert_eq!(loaded.lists, [list("Tal Rasha")]);
        let unreadable: Vec<_> = loaded
            .unreadable
            .iter()
            .map(|file| (file.file.as_str(), file.name.as_str()))
            .collect();
        assert_eq!(
            unreadable,
            [("Broken.json", "Broken"), ("Gems.JSON", "Gems")]
        );
        assert!(loaded.unreadable[0].reason.contains("EOF"));
        assert!(loaded.unreadable[1].reason.contains("UTF-8"));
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
