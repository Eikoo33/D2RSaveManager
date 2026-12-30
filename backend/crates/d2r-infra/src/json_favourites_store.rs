//! The favourite lists (`FavouritesStore` port): folder `favourites/` of the data folder, one
//! file `<list name>.json` per list holding `{"name":…,"entries":[…]}`, in a subfolder named
//! after the game mode of the list (`rotw/`, `expansion-hardcore/`). The lists of Reign of the
//! Warlock, softcore, once written at the root of the folder, are moved to their subfolder at
//! their first use.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use d2r_app::favourites::favourite_list::{FavouriteList, same_name};
use d2r_app::favourites::favourites_store::{FavouritesStore, LoadedLists, UnreadableList};
use d2r_core::game_mode::GameMode;
use d2r_game_data::game_kind::GameKind;

use crate::versioned_json;

/// Folder of the lists, in the data folder.
const FOLDER: &str = "favourites";

/// Folder of the lists of Reign of the Warlock, hardcore, named after the old key of the kind
/// (`warlock`), replaced by `<key>-hardcore` ([`GameKind::key`]).
const OLD_WARLOCK_HARDCORE: &str = "warlock-hardcore";

/// Extension added to the file of a list while it is renamed (`<list name>.json.renamed`).
const RENAMED: &str = "renamed";

/// The favourite lists of a data folder.
#[derive(Clone, Debug)]
pub struct JsonFavouritesStore {
    folder: PathBuf,
    /// The files at the root of the folder of the lists already logged as left there: each is
    /// logged once while the application runs.
    left_at_root: Arc<Mutex<HashSet<PathBuf>>>,
}

impl JsonFavouritesStore {
    /// The favourite lists of the data folder `data_dir` (`JsonSettingsStore::data_dir`).
    pub fn new(data_dir: &Path) -> Self {
        JsonFavouritesStore {
            folder: data_dir.join(FOLDER),
            left_at_root: Arc::default(),
        }
    }

    /// The folder of the lists of `mode`: the subfolder `<kind>` (softcore) or `<kind>-hardcore`,
    /// `<kind>` the key of the kind of game.
    ///
    /// The lists of Reign of the Warlock, softcore, found at the root of the folder of the lists
    /// are first moved to its subfolder (see [`JsonFavouritesStore::root_lists_moved`]).
    ///
    /// The subfolder of Reign of the Warlock, hardcore, written under the old key of the kind
    /// (`warlock-hardcore`), is first renamed to its current name when that one does not exist
    /// (left untouched otherwise); when it cannot be renamed, it stays the folder of the mode.
    fn folder_of(&self, mode: GameMode) -> PathBuf {
        match (mode.game_kind, mode.hardcore) {
            (GameKind::Warlock, false) => self.root_lists_moved(),
            (kind, false) => self.folder.join(kind.key()),
            (GameKind::Warlock, true) => moved(
                &self.folder.join(OLD_WARLOCK_HARDCORE),
                self.folder
                    .join(format!("{}-hardcore", GameKind::Warlock.key())),
            ),
            (kind, true) => self.folder.join(format!("{}-hardcore", kind.key())),
        }
    }

    /// The folder of the lists of Reign of the Warlock, softcore, into which the lists found at
    /// the root of the folder of the lists (where they were written before it) are first moved,
    /// their number logged. A list left aside there by an interrupted rename is taken back
    /// first. A file that cannot be read or moved stays at the root, logged once while the
    /// application runs, and is tried again at the next use.
    fn root_lists_moved(&self) -> PathBuf {
        let folder = self.folder.join(GameKind::Warlock.key());
        let Ok(files) = files_taken_back(&self.folder) else {
            return folder;
        };
        let mut taken: Vec<String> = list_files(&folder)
            .map(|files| files.map(|file| file.name).collect())
            .unwrap_or_default();
        let mut count = 0;
        for file in files {
            match file.read() {
                Ok(list) => match moved_list(&file, list, &folder, &taken) {
                    Ok(name) => {
                        taken.push(name);
                        count += 1;
                    }
                    Err(error) => self.left_at_root(&file, || {
                        format!(
                            "The favourite list {} at the root cannot be moved to rotw, it stays \
                             there: {error}",
                            file.file
                        )
                    }),
                },
                Err(reason) => self.left_at_root(&file, || {
                    format!(
                        "The favourite list {} at the root cannot be read, it stays there: {reason}",
                        file.file
                    )
                }),
            }
        }
        if count > 0 {
            tracing::info!("The favourite lists at the root are moved to rotw: {count}");
        }
        folder
    }

    /// Logs the WARN `message` of the file `file` left at the root of the folder of the lists,
    /// unless it was already logged for that file while the application runs.
    fn left_at_root(&self, file: &ListFile, message: impl FnOnce() -> String) {
        let mut logged = self
            .left_at_root
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if logged.insert(file.path.clone()) {
            tracing::warn!("{}", message());
        }
    }
}

/// Moves the list `list`, read from the file `file`, into the file of its name in `folder`;
/// when a list of `taken` (the names of the lists of `folder`) has its name, regardless of case,
/// it is renamed first to the first free name `<name> (2)`, `<name> (3)`… (logged). The name
/// the list has in `folder`.
fn moved_list(
    file: &ListFile,
    mut list: FavouriteList,
    folder: &Path,
    taken: &[String],
) -> io::Result<String> {
    fs::create_dir_all(folder)?;
    let is_taken = |name: &str| taken.iter().any(|taken| same_name(taken, name));
    if !is_taken(&list.name) {
        fs::rename(&file.path, folder.join(format!("{}.json", list.name)))?;
        return Ok(list.name);
    }
    let old_name = list.name.clone();
    // `taken` holds the name itself: at most `taken.len() - 1` of the numbered names are taken
    list.name = (2..)
        .take(taken.len())
        .map(|number| format!("{old_name} ({number})"))
        .find(|name| !is_taken(name))
        .expect("a free name among as many names as the taken ones");
    let moved = folder.join(format!("{}.json", list.name));
    versioned_json::save(&moved, &list)?;
    fs::remove_file(&file.path).inspect_err(|_| {
        let _ = fs::remove_file(&moved);
    })?;
    tracing::info!(
        "The favourite list {old_name} is moved to rotw as {}: its name is taken",
        list.name
    );
    Ok(list.name)
}

/// The folder `new`, into which the folder `old` is first renamed when `old` exists and `new`
/// does not; `old` when that rename fails. Logged.
fn moved(old: &Path, new: PathBuf) -> PathBuf {
    if new.exists() || !old.is_dir() {
        return new;
    }
    let (from, to) = (file_name(old), file_name(&new));
    match fs::rename(old, &new) {
        Ok(()) => {
            tracing::info!("The favourite lists of {from} are moved to {to}");
            new
        }
        Err(error) => {
            tracing::warn!("The favourite lists of {from} cannot be moved to {to}: {error}");
            old.to_owned()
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
        let files = match files_taken_back(&folder) {
            Ok(files) => files,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(loaded),
            Err(error) => return Err(format!("{}: {error}", folder.display())),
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

    fn save(&self, mode: GameMode, list: &FavouriteList) -> io::Result<()> {
        let folder = self.folder_of(mode);
        fs::create_dir_all(&folder)?;
        let file = match file_of(&folder, &list.name)? {
            Some(file) => file,
            None => folder.join(format!("{}.json", list.name)),
        };
        versioned_json::save(&file, list).map(drop)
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

/// The `.json` files of the folder `folder`, once the files of the lists left aside there by an
/// interrupted rename are taken back.
fn files_taken_back(folder: &Path) -> io::Result<Vec<ListFile>> {
    let (aside, mut paths): (Vec<_>, Vec<_>) = fs::read_dir(folder)?
        .flatten()
        .map(|entry| entry.path())
        .partition(|path| has_extension(path, RENAMED));
    for renamed in aside {
        take_back(&renamed, &mut paths);
    }
    Ok(paths.iter().filter_map(|path| ListFile::of(path)).collect())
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
    use std::path::{Path, PathBuf};

    use d2r_app::favourites::favourite_list::{FavouriteList, StoredFavourite};
    use d2r_app::favourites::favourites_store::{FavouritesStore, LoadedLists};
    use d2r_app::testing::log_capture::captured;
    use d2r_core::game_mode::GameMode;
    use d2r_game_data::game_kind::GameKind::{Expansion, Warlock};
    use d2r_test_tag::tag;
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

    #[tag(unit)]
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

    /// The folder of the favourite lists, holding a subfolder per game mode.
    fn root(dir: &TempDir) -> PathBuf {
        dir.path().join("favourites")
    }

    /// The folder of the lists of Reign of the Warlock, softcore.
    fn folder(dir: &TempDir) -> PathBuf {
        root(dir).join("rotw")
    }

    /// The names of the files of the folder of the lists of Reign of the Warlock, softcore,
    /// sorted.
    fn files(dir: &TempDir) -> Vec<String> {
        names_in(&folder(dir))
    }

    /// The names of the files of the folder of the favourite lists, sorted.
    fn root_files(dir: &TempDir) -> Vec<String> {
        names_in(&root(dir))
    }

    /// The names of the files of `folder`, sorted.
    fn names_in(folder: &Path) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(folder)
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn a_deleted_list_loses_its_file_regardless_of_case() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonFavouritesStore::new(dir.path());
        store.save(WARLOCK, &list("Tal Rasha")).expect("written");
        store.save(WARLOCK, &list("Runes")).expect("written");
        store.delete(WARLOCK, "tal rasha").expect("deleted");
        assert_eq!(files(&dir), ["Runes.json"]);
    }

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn a_folder_that_cannot_be_created_fails_the_write() {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(root(&dir), "").expect("a file in the way");
        let store = JsonFavouritesStore::new(dir.path());
        assert!(store.save(WARLOCK, &list("Tal Rasha")).is_err());
    }

    #[tag(unit)]
    #[test]
    fn a_file_that_cannot_be_replaced_fails_the_write_without_leaving_a_temporary_one() {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(folder(&dir).join("Tal Rasha.json")).expect("a folder in the way");
        let store = JsonFavouritesStore::new(dir.path());
        assert!(store.save(WARLOCK, &list("Tal Rasha")).is_err());
        assert_eq!(files(&dir), ["Tal Rasha.json"]);
        assert!(folder(&dir).join("Tal Rasha.json").is_dir());
    }

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn a_folder_that_cannot_be_listed_cannot_be_read() {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(root(&dir)).expect("folder");
        fs::write(folder(&dir), "").expect("a file in the way");
        let reason = JsonFavouritesStore::new(dir.path())
            .load(WARLOCK)
            .expect_err("not listed");
        assert!(
            reason.starts_with(&format!("{}: ", folder(&dir).display())),
            "{reason}"
        );
    }

    #[tag(unit)]
    #[test]
    fn an_absent_folder_holds_no_list() {
        let dir = TempDir::new().expect("temporary folder");
        assert_eq!(
            JsonFavouritesStore::new(dir.path()).load(WARLOCK),
            Ok(LoadedLists::default())
        );
    }

    #[tag(unit)]
    #[test]
    fn the_lists_of_reign_of_the_warlock_softcore_are_written_in_their_own_folder() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonFavouritesStore::new(dir.path());
        store.save(WARLOCK, &list("Tal Rasha")).expect("written");
        assert_eq!(root_files(&dir), ["rotw"]);
        assert_eq!(
            fs::read_to_string(folder(&dir).join("Tal Rasha.json")).expect("read"),
            WRITTEN
        );
    }

    #[tag(unit)]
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
            root_files(&dir),
            ["expansion", "expansion-hardcore", "rotw", "rotw-hardcore"]
        );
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
            fs::read_dir(root(&dir).join("expansion-hardcore"))
                .expect("listed")
                .map(|entry| entry.expect("entry").file_name())
                .collect::<Vec<_>>(),
            ["Expansion, hardcore.json"]
        );
    }

    /// The folder of the lists of Reign of the Warlock, hardcore, under the old key of the
    /// kind (`warlock`) or under its current one.
    fn hardcore_folder(dir: &TempDir, key: &str) -> PathBuf {
        root(dir).join(format!("{key}-hardcore"))
    }

    /// The folder of the lists of Reign of the Warlock, hardcore, under the old key of the
    /// kind, holding the list `name`.
    fn old_folder_with(dir: &TempDir, name: &str) -> PathBuf {
        let old = hardcore_folder(dir, "warlock");
        fs::create_dir_all(&old).expect("folder");
        fs::write(old.join(format!("{name}.json")), WRITTEN).expect("written");
        old
    }

    #[tag(unit)]
    #[test]
    fn the_lists_under_the_old_key_of_reign_of_the_warlock_are_moved_at_their_first_use() {
        let dir = TempDir::new().expect("temporary folder");
        old_folder_with(&dir, "Tal Rasha");
        let store = JsonFavouritesStore::new(dir.path());
        let hardcore = GameMode::new(Warlock, true);
        let (loaded, logs) = captured(|| store.load(hardcore));
        assert_eq!(loaded.expect("listed").lists, [list("Tal Rasha")]);
        assert_eq!(
            logs,
            [(
                Level::INFO,
                "The favourite lists of warlock-hardcore are moved to rotw-hardcore".to_owned()
            )]
        );
        assert_eq!(root_files(&dir), ["rotw-hardcore"]);
        let (loaded, logs) = captured(|| store.load(hardcore));
        assert_eq!(loaded.expect("listed").lists, [list("Tal Rasha")]);
        assert_eq!(logs, []);
    }

    #[tag(unit)]
    #[test]
    fn a_first_write_moves_the_lists_under_the_old_key_before_writing() {
        let dir = TempDir::new().expect("temporary folder");
        old_folder_with(&dir, "Tal Rasha");
        let store = JsonFavouritesStore::new(dir.path());
        let hardcore = GameMode::new(Warlock, true);
        store.save(hardcore, &list("Runes")).expect("written");
        assert_eq!(root_files(&dir), ["rotw-hardcore"]);
        assert_eq!(
            store.load(hardcore).expect("listed").lists.len(),
            2,
            "both lists"
        );
    }

    #[tag(unit)]
    #[test]
    fn the_lists_under_the_old_key_are_left_untouched_when_the_new_folder_exists() {
        let dir = TempDir::new().expect("temporary folder");
        let old = old_folder_with(&dir, "Tal Rasha");
        let store = JsonFavouritesStore::new(dir.path());
        let hardcore = GameMode::new(Warlock, true);
        fs::create_dir_all(hardcore_folder(&dir, "rotw")).expect("folder");
        let (loaded, logs) = captured(|| store.load(hardcore));
        assert_eq!(loaded, Ok(LoadedLists::default()));
        assert_eq!(logs, []);
        assert_eq!(root_files(&dir), ["rotw-hardcore", "warlock-hardcore"]);
        assert_eq!(
            fs::read_to_string(old.join("Tal Rasha.json")).expect("kept"),
            WRITTEN
        );
    }

    #[tag(unit)]
    #[test]
    fn lists_under_the_old_key_that_cannot_be_moved_stay_in_use_where_they_are() {
        let dir = TempDir::new().expect("temporary folder");
        let old = old_folder_with(&dir, "Tal Rasha");
        // a file opened without sharing: Windows refuses to rename its folder
        let held = OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(old.join("Tal Rasha.json"))
            .expect("held");
        let store = JsonFavouritesStore::new(dir.path());
        let hardcore = GameMode::new(Warlock, true);
        let (written, logs) = captured(|| store.save(hardcore, &list("Runes")));
        drop(held);
        written.expect("written");
        assert_eq!(logs.len(), 1);
        assert_eq!(logs[0].0, Level::WARN);
        assert!(
            logs[0].1.starts_with(
                "The favourite lists of warlock-hardcore cannot be moved to rotw-hardcore: "
            ),
            "{}",
            logs[0].1
        );
        assert_eq!(root_files(&dir), ["warlock-hardcore"]);
        assert!(old.join("Runes.json").is_file());
    }

    #[tag(unit)]
    #[test]
    fn a_change_of_the_lists_of_a_mode_leaves_those_of_the_other_modes_untouched() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonFavouritesStore::new(dir.path());
        let expansion = GameMode::new(Expansion, true);
        let warlock_hc = GameMode::new(Warlock, true);
        store.save(WARLOCK, &list("Tal Rasha")).expect("written");
        store.save(warlock_hc, &list("Runes")).expect("written");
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
        assert_eq!(
            store.load(warlock_hc).expect("listed").lists,
            [list("Runes")]
        );
        assert_eq!(
            fs::read_to_string(folder(&dir).join("Tal Rasha.json")).expect("kept"),
            WRITTEN
        );
    }

    /// Writes `content` in the file `file` at the root of the folder of the favourite lists,
    /// where the lists of Reign of the Warlock, softcore, were written before their folder.
    fn at_root(dir: &TempDir, file: &str, content: &str) {
        fs::create_dir_all(root(dir)).expect("folder");
        fs::write(root(dir).join(file), content).expect("written");
    }

    /// The text of a written list `name` without entry.
    fn empty_list(name: &str) -> String {
        format!(r#"{{"version":1,"name":"{name}","entries":[]}}"#)
    }

    #[tag(unit)]
    #[test]
    fn the_lists_at_the_root_are_moved_to_the_folder_of_reign_of_the_warlock_at_their_first_use() {
        let dir = TempDir::new().expect("temporary folder");
        at_root(&dir, "Tal Rasha.json", WRITTEN);
        at_root(&dir, "runes.json", &empty_list("Runes"));
        let expansion = GameMode::new(Expansion, false);
        let store = JsonFavouritesStore::new(dir.path());
        store.save(expansion, &list("Gems")).expect("written");
        let (loaded, logs) = captured(|| store.load(WARLOCK));
        let mut lists = loaded.expect("listed").lists;
        lists.sort_by(|a, b| a.name.cmp(&b.name));
        assert_eq!(
            lists,
            [FavouriteList::new("Runes".to_owned()), list("Tal Rasha")]
        );
        assert_eq!(
            logs,
            [(
                Level::INFO,
                "The favourite lists at the root are moved to rotw: 2".to_owned()
            )]
        );
        assert_eq!(root_files(&dir), ["expansion", "rotw"]);
        // each file takes the name of its list
        assert_eq!(files(&dir), ["Runes.json", "Tal Rasha.json"]);
        assert_eq!(
            fs::read_to_string(folder(&dir).join("Tal Rasha.json")).expect("read"),
            WRITTEN
        );
        assert_eq!(store.load(expansion).expect("listed").lists, [list("Gems")]);
        let (loaded, logs) = captured(|| store.load(WARLOCK));
        assert_eq!(loaded.expect("listed").lists.len(), 2);
        assert_eq!(logs, []);
    }

    #[tag(unit)]
    #[test]
    fn a_file_at_the_root_that_is_not_a_list_stays_there_and_is_logged_once() {
        let dir = TempDir::new().expect("temporary folder");
        at_root(&dir, "Broken.json", "{");
        at_root(&dir, "Tal Rasha.json", WRITTEN);
        let store = JsonFavouritesStore::new(dir.path());
        let (loaded, logs) = captured(|| store.load(WARLOCK));
        assert_eq!(
            loaded,
            Ok(LoadedLists {
                lists: vec![list("Tal Rasha")],
                unreadable: Vec::new(),
            })
        );
        assert_eq!(logs.len(), 2);
        assert_eq!(logs[0].0, Level::WARN);
        assert!(
            logs[0].1.starts_with(
                "The favourite list Broken.json at the root cannot be read, it stays there: "
            ),
            "{}",
            logs[0].1
        );
        assert_eq!(
            logs[1],
            (
                Level::INFO,
                "The favourite lists at the root are moved to rotw: 1".to_owned()
            )
        );
        // tried again at each use, logged once
        let (written, logs) = captured(|| store.save(WARLOCK, &list("Runes")));
        written.expect("written");
        assert_eq!(logs, []);
        assert_eq!(root_files(&dir), ["Broken.json", "rotw"]);
        assert_eq!(
            fs::read_to_string(root(&dir).join("Broken.json")).expect("kept"),
            "{"
        );
        // repaired by hand, it is moved at the next use
        at_root(&dir, "Broken.json", &empty_list("Broken"));
        let (loaded, logs) = captured(|| store.load(WARLOCK));
        assert_eq!(loaded.expect("listed").lists.len(), 3);
        assert_eq!(
            logs,
            [(
                Level::INFO,
                "The favourite lists at the root are moved to rotw: 1".to_owned()
            )]
        );
        assert_eq!(root_files(&dir), ["rotw"]);
    }

    /// The file `file` at the root, opened for reading only and shared for reading only:
    /// Windows lets it be read, but refuses to move it while the returned handle lives.
    fn held_at_root(dir: &TempDir, file: &str) -> fs::File {
        const FILE_SHARE_READ: u32 = 1;
        OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .open(root(dir).join(file))
            .expect("held")
    }

    #[tag(unit)]
    #[test]
    fn a_list_at_the_root_that_cannot_be_moved_stays_there_and_is_moved_at_a_later_use() {
        let dir = TempDir::new().expect("temporary folder");
        at_root(&dir, "Runes.json", &empty_list("Runes"));
        at_root(&dir, "Tal Rasha.json", WRITTEN);
        let store = JsonFavouritesStore::new(dir.path());
        let held = held_at_root(&dir, "Runes.json");
        let (loaded, logs) = captured(|| store.load(WARLOCK));
        let (loaded_again, logs_again) = captured(|| store.load(WARLOCK));
        drop(held);
        assert_eq!(loaded.expect("listed").lists, [list("Tal Rasha")]);
        assert_eq!(logs.len(), 2);
        assert_eq!(logs[0].0, Level::WARN);
        assert!(
            logs[0].1.starts_with(
                "The favourite list Runes.json at the root cannot be moved to rotw, it stays \
                 there: "
            ),
            "{}",
            logs[0].1
        );
        assert_eq!(logs[1].0, Level::INFO);
        assert_eq!(loaded_again.expect("listed").lists, [list("Tal Rasha")]);
        assert_eq!(logs_again, []);
        assert_eq!(root_files(&dir), ["Runes.json", "rotw"]);
        let (loaded, logs) = captured(|| store.load(WARLOCK));
        assert_eq!(loaded.expect("listed").lists.len(), 2);
        assert_eq!(logs.len(), 1);
        assert_eq!(root_files(&dir), ["rotw"]);
    }

    #[tag(unit)]
    #[test]
    fn a_list_at_the_root_whose_name_is_taken_is_moved_under_the_first_free_name() {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(folder(&dir)).expect("folder");
        fs::write(folder(&dir).join("tal rasha.json"), empty_list("tal rasha")).expect("written");
        // a list that cannot be read keeps its name taken
        fs::write(folder(&dir).join("Tal Rasha (2).json"), "{").expect("written");
        at_root(&dir, "Tal Rasha.json", WRITTEN);
        let store = JsonFavouritesStore::new(dir.path());
        let (loaded, logs) = captured(|| store.load(WARLOCK));
        let mut lists = loaded.expect("listed").lists;
        lists.sort_by(|a, b| a.name.cmp(&b.name));
        assert_eq!(
            lists,
            [
                list("Tal Rasha (3)"),
                FavouriteList::new("tal rasha".to_owned())
            ]
        );
        assert_eq!(
            logs,
            [
                (
                    Level::INFO,
                    "The favourite list Tal Rasha is moved to rotw as Tal Rasha (3): its name is \
                     taken"
                        .to_owned()
                ),
                (
                    Level::INFO,
                    "The favourite lists at the root are moved to rotw: 1".to_owned()
                )
            ]
        );
        assert_eq!(root_files(&dir), ["rotw"]);
        assert_eq!(
            files(&dir),
            ["Tal Rasha (2).json", "Tal Rasha (3).json", "tal rasha.json"]
        );
        assert_eq!(
            fs::read_to_string(folder(&dir).join("Tal Rasha (3).json")).expect("read"),
            WRITTEN.replace(r#""name":"Tal Rasha""#, r#""name":"Tal Rasha (3)""#)
        );
    }

    /// A data folder whose folder of Reign of the Warlock, softcore, holds the list `Tal Rasha`,
    /// and whose root holds another list `Tal Rasha`.
    fn taken_name_at_root() -> TempDir {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(folder(&dir)).expect("folder");
        fs::write(folder(&dir).join("Tal Rasha.json"), empty_list("Tal Rasha")).expect("written");
        at_root(&dir, "Tal Rasha.json", WRITTEN);
        dir
    }

    /// Checks that the list `Tal Rasha` of the root of `dir` could not be moved: logged once,
    /// left untouched, and the folder of Reign of the Warlock, softcore, holding `others`.
    fn not_moved(dir: &TempDir, logs: &[(Level, String)], others: &[&str]) {
        assert_eq!(logs.len(), 1);
        assert_eq!(logs[0].0, Level::WARN);
        assert!(
            logs[0].1.starts_with(
                "The favourite list Tal Rasha.json at the root cannot be moved to rotw, it stays \
                 there: "
            ),
            "{}",
            logs[0].1
        );
        assert_eq!(
            fs::read_to_string(root(dir).join("Tal Rasha.json")).expect("kept"),
            WRITTEN
        );
        assert_eq!(files(dir), others);
    }

    #[tag(unit)]
    #[test]
    fn a_list_at_the_root_whose_name_is_taken_and_that_cannot_be_removed_stays_there() {
        let dir = taken_name_at_root();
        let store = JsonFavouritesStore::new(dir.path());
        let held = held_at_root(&dir, "Tal Rasha.json");
        let (loaded, logs) = captured(|| store.load(WARLOCK));
        drop(held);
        assert_eq!(
            loaded.expect("listed").lists,
            [FavouriteList::new("Tal Rasha".to_owned())]
        );
        not_moved(&dir, &logs, &["Tal Rasha.json"]);
    }

    #[tag(unit)]
    #[test]
    fn a_list_at_the_root_whose_new_name_cannot_be_written_stays_there() {
        let dir = taken_name_at_root();
        fs::create_dir_all(folder(&dir).join("Tal Rasha (2).json.tmp")).expect("in the way");
        let store = JsonFavouritesStore::new(dir.path());
        let (_, logs) = captured(|| store.load(WARLOCK));
        not_moved(&dir, &logs, &["Tal Rasha (2).json.tmp", "Tal Rasha.json"]);
    }

    #[tag(unit)]
    #[test]
    fn the_lists_at_the_root_stay_there_when_their_folder_cannot_be_created() {
        let dir = TempDir::new().expect("temporary folder");
        at_root(&dir, "Tal Rasha.json", WRITTEN);
        at_root(&dir, "rotw", "");
        let store = JsonFavouritesStore::new(dir.path());
        let (written, logs) = captured(|| store.save(WARLOCK, &list("Runes")));
        assert!(written.is_err());
        assert_eq!(logs.len(), 1);
        assert!(
            logs[0].1.starts_with(
                "The favourite list Tal Rasha.json at the root cannot be moved to rotw, it stays \
                 there: "
            ),
            "{}",
            logs[0].1
        );
        assert_eq!(root_files(&dir), ["Tal Rasha.json", "rotw"]);
    }

    #[tag(unit)]
    #[test]
    fn a_list_at_the_root_left_aside_by_an_interrupted_rename_is_taken_back_and_moved() {
        let dir = TempDir::new().expect("temporary folder");
        at_root(&dir, "Tal Rasha.json.renamed", WRITTEN);
        let store = JsonFavouritesStore::new(dir.path());
        let (loaded, logs) = captured(|| store.load(WARLOCK));
        assert_eq!(loaded.expect("listed").lists, [list("Tal Rasha")]);
        assert_eq!(
            logs,
            [
                (
                    Level::WARN,
                    "The favourite list Tal Rasha.json.renamed of an interrupted rename is taken \
                     back"
                        .to_owned()
                ),
                (
                    Level::INFO,
                    "The favourite lists at the root are moved to rotw: 1".to_owned()
                )
            ]
        );
        assert_eq!(root_files(&dir), ["rotw"]);
        assert_eq!(files(&dir), ["Tal Rasha.json"]);
    }

    #[tag(unit)]
    #[test]
    fn two_lists_of_the_same_name_at_the_root_are_both_moved() {
        let dir = TempDir::new().expect("temporary folder");
        // a file named otherwise than its list
        at_root(&dir, "Copy.json", &empty_list("Runes"));
        at_root(
            &dir,
            "Runes.json",
            WRITTEN.replace("Tal Rasha\"", "Runes\"").as_str(),
        );
        let store = JsonFavouritesStore::new(dir.path());
        let mut lists: Vec<_> = store
            .load(WARLOCK)
            .expect("listed")
            .lists
            .into_iter()
            .map(|list| (list.name, list.entries.len()))
            .collect();
        lists.sort();
        assert_eq!(
            lists,
            [("Runes".to_owned(), 0), ("Runes (2)".to_owned(), 1)]
        );
        assert_eq!(files(&dir), ["Runes (2).json", "Runes.json"]);
        assert_eq!(root_files(&dir), ["rotw"]);
    }
}
