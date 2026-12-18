//! The favourite lists (`FavouritesStore` port): folder `favourites/` of the data folder, one
//! file `<list name>.json` per list holding `{"name":…,"entries":[…]}`. The lists of Reign of
//! the Warlock, softcore, are at the root of the folder (where every list was before the game
//! modes), those of each other mode in a subfolder named after it (`expansion-hardcore/`).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use d2r_app::favourites::favourite_list::{FavouriteList, same_name};
use d2r_app::favourites::favourites_store::{FavouritesStore, LoadedLists, UnreadableList};
use d2r_core::game_mode::{GameKind, GameMode};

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

    /// The folder of the lists of `mode`: the folder of the lists itself for Reign of the
    /// Warlock, softcore (the lists written before the game modes are its lists), otherwise its
    /// subfolder `<kind>` (softcore) or `<kind>-hardcore`, `<kind>` the key of the kind of game.
    fn folder_of(&self, mode: GameMode) -> PathBuf {
        match (mode.game_kind, mode.hardcore) {
            (GameKind::Warlock, false) => self.folder.clone(),
            (kind, false) => self.folder.join(kind.key()),
            (kind, true) => self.folder.join(format!("{}-hardcore", kind.key())),
        }
    }
}

/// The `.json` files of the folder `folder` (extension regardless of case).
fn list_files(folder: &Path) -> io::Result<impl Iterator<Item = ListFile>> {
    let entries = fs::read_dir(folder)?;
    Ok(entries
        .flatten()
        .filter_map(|entry| ListFile::of(&entry.path())))
}

/// The file of the list `name` in `folder`, regardless of case, if there is one.
fn file_of(folder: &Path, name: &str) -> io::Result<Option<PathBuf>> {
    let mut files = list_files(folder)?;
    Ok(files
        .find(|file| same_name(&file.name, name))
        .map(|file| file.path))
}

/// The file of the list `name` in `folder`, regardless of case; `NotFound` if there is none.
fn existing_file_of(folder: &Path, name: &str) -> io::Result<PathBuf> {
    file_of(folder, name)?
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, format!("no list {name}")))
}

impl FavouritesStore for JsonFavouritesStore {
    fn load(&self, mode: GameMode) -> Result<LoadedLists, String> {
        let mut loaded = LoadedLists::default();
        let folder = self.folder_of(mode);
        let entries = match fs::read_dir(&folder) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(loaded),
            Err(error) => return Err(format!("{}: {error}", folder.display())),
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

    fn save(&self, mode: GameMode, list: &FavouriteList) -> io::Result<()> {
        let folder = self.folder_of(mode);
        fs::create_dir_all(&folder)?;
        let file = match file_of(&folder, &list.name)? {
            Some(file) => file,
            None => folder.join(format!("{}.json", list.name)),
        };
        versioned_json::save(&file, list)
    }

    fn rename(&self, mode: GameMode, old_name: &str, list: &FavouriteList) -> io::Result<()> {
        // the old file is moved aside first: on Windows, the new name may be the old one in
        // another case, and writing the new file would then replace the old one, deleted next
        let old = existing_file_of(&self.folder_of(mode), old_name)?;
        let mut aside = old.as_os_str().to_owned();
        aside.push(".");
        aside.push(RENAMED);
        fs::rename(&old, &aside)?;
        if let Err(error) = self.save(mode, list) {
            let _ = fs::rename(&aside, &old);
            return Err(error);
        }
        fs::remove_file(aside)
    }

    fn delete(&self, mode: GameMode, name: &str) -> io::Result<()> {
        fs::remove_file(existing_file_of(&self.folder_of(mode), name)?)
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
    use d2r_core::game_mode::GameKind::{Classic, Expansion, Warlock};
    use d2r_core::game_mode::GameMode;
    use tempfile::TempDir;
    use tracing::Level;

    use super::JsonFavouritesStore;

    /// Reign of the Warlock, softcore: the mode of the lists written before the game modes.
    const WARLOCK: GameMode = GameMode::new(Warlock, false);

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
            JsonFavouritesStore::new(dir.path()).load(WARLOCK),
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
        store.save(WARLOCK, &list("Tal Rasha")).expect("written");
        assert_eq!(files(&dir), ["Tal Rasha.json"]);
        assert_eq!(
            fs::read_to_string(folder(&dir).join("Tal Rasha.json")).expect("read"),
            WRITTEN
        );
        assert_eq!(
            store.load(WARLOCK),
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
            .save(WARLOCK, &FavouriteList::new("tal rasha".to_owned()))
            .expect("written");
        store.save(WARLOCK, &list("Tal Rasha")).expect("replaced");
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
        store.save(WARLOCK, &list("Runes")).expect("written");
        store
            .rename(WARLOCK, "runes", &list("Tal Rasha"))
            .expect("renamed");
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
        store.save(WARLOCK, &list("tal rasha")).expect("written");
        store
            .rename(WARLOCK, "tal rasha", &list("Tal Rasha"))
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
        store.save(WARLOCK, &list("runes")).expect("written");
        fs::create_dir_all(folder(&dir).join("Tal Rasha.json.tmp")).expect("a folder in the way");
        assert!(store.rename(WARLOCK, "runes", &list("Tal Rasha")).is_err());
        assert_eq!(files(&dir), ["Tal Rasha.json.tmp", "runes.json"]);
        assert_eq!(store.load(WARLOCK).expect("listed").lists, [list("runes")]);
    }

    #[test]
    fn a_list_without_file_is_neither_renamed_nor_deleted() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonFavouritesStore::new(dir.path());
        store.save(WARLOCK, &list("Runes")).expect("written");
        let not_found = |result: std::io::Result<()>| {
            result.expect_err("no list").kind() == std::io::ErrorKind::NotFound
        };
        assert!(not_found(store.rename(WARLOCK, "Gems", &list("Tal Rasha"))));
        assert!(not_found(store.delete(WARLOCK, "Gems")));
        assert_eq!(files(&dir), ["Runes.json"]);
    }

    #[test]
    fn a_deleted_list_loses_its_file_regardless_of_case() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonFavouritesStore::new(dir.path());
        store.save(WARLOCK, &list("Tal Rasha")).expect("written");
        store.save(WARLOCK, &list("Runes")).expect("written");
        store.delete(WARLOCK, "tal rasha").expect("deleted");
        assert_eq!(files(&dir), ["Runes.json"]);
    }

    #[test]
    fn a_list_left_aside_by_an_interrupted_rename_is_taken_back() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonFavouritesStore::new(dir.path());
        store.save(WARLOCK, &list("Tal Rasha")).expect("written");
        fs::rename(
            folder(&dir).join("Tal Rasha.json"),
            folder(&dir).join("Tal Rasha.json.renamed"),
        )
        .expect("set aside");
        let (loaded, logs) = captured(|| store.load(WARLOCK));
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
        store.save(WARLOCK, &list("Tal Rasha")).expect("written");
        fs::write(folder(&dir).join("tal rasha.json.renamed"), "{").expect("written");
        let (loaded, logs) = captured(|| store.load(WARLOCK));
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
        store.save(WARLOCK, &list("Tal Rasha")).expect("written");
        let renamed = folder(&dir).join("Tal Rasha.json.renamed");
        fs::rename(folder(&dir).join("Tal Rasha.json"), &renamed).expect("set aside");
        // opened without sharing: Windows refuses to rename it
        let held = OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&renamed)
            .expect("held");
        let (loaded, logs) = captured(|| store.load(WARLOCK));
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
        assert!(store.save(WARLOCK, &list("Tal Rasha")).is_err());
    }

    #[test]
    fn a_file_that_cannot_be_replaced_fails_the_write_without_leaving_a_temporary_one() {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(folder(&dir).join("Tal Rasha.json")).expect("a folder in the way");
        let store = JsonFavouritesStore::new(dir.path());
        assert!(store.save(WARLOCK, &list("Tal Rasha")).is_err());
        assert_eq!(files(&dir), ["Tal Rasha.json"]);
        assert!(folder(&dir).join("Tal Rasha.json").is_dir());
    }

    #[test]
    fn a_file_that_is_not_a_list_is_reported_and_kept_and_other_files_are_ignored() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonFavouritesStore::new(dir.path());
        store.save(WARLOCK, &list("Tal Rasha")).expect("written");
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
        let mut loaded = store.load(WARLOCK).expect("listed");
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
            .load(WARLOCK)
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
            JsonFavouritesStore::new(dir.path()).load(WARLOCK),
            Ok(LoadedLists::default())
        );
    }

    #[test]
    fn each_mode_keeps_its_lists_in_its_own_folder() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonFavouritesStore::new(dir.path());
        for mode in GameMode::ALL {
            store
                .save(mode, &FavouriteList::new(format!("{mode}")))
                .expect("written");
        }
        assert_eq!(
            files(&dir),
            [
                "Reign of the Warlock, softcore.json",
                "classic",
                "classic-hardcore",
                "expansion",
                "expansion-hardcore",
                "warlock-hardcore"
            ]
        );
        // the folders of the other modes are no lists of Reign of the Warlock, softcore
        for mode in GameMode::ALL {
            assert_eq!(
                store.load(mode),
                Ok(LoadedLists {
                    lists: vec![FavouriteList::new(format!("{mode}"))],
                    unreadable: Vec::new(),
                }),
                "{mode}"
            );
        }
        assert_eq!(
            fs::read_dir(folder(&dir).join("expansion-hardcore"))
                .expect("listed")
                .map(|entry| entry.expect("entry").file_name())
                .collect::<Vec<_>>(),
            ["Expansion, hardcore.json"]
        );
    }

    #[test]
    fn a_change_of_the_lists_of_a_mode_leaves_those_of_the_other_modes_untouched() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonFavouritesStore::new(dir.path());
        let expansion = GameMode::new(Expansion, true);
        let classic = GameMode::new(Classic, false);
        store.save(WARLOCK, &list("Tal Rasha")).expect("written");
        store.save(classic, &list("Runes")).expect("written");
        // the same name in another mode
        store.save(expansion, &list("Tal Rasha")).expect("written");
        store
            .rename(expansion, "tal rasha", &list("Runes"))
            .expect("renamed");
        assert!(store.rename(expansion, "Tal Rasha", &list("Gems")).is_err());
        store.delete(expansion, "runes").expect("deleted");
        assert!(store.delete(expansion, "Tal Rasha").is_err());
        assert_eq!(store.load(expansion), Ok(LoadedLists::default()));
        assert_eq!(
            store.load(WARLOCK).expect("listed").lists,
            [list("Tal Rasha")]
        );
        assert_eq!(store.load(classic).expect("listed").lists, [list("Runes")]);
        assert_eq!(
            fs::read_to_string(folder(&dir).join("Tal Rasha.json")).expect("kept"),
            WRITTEN
        );
    }
}
