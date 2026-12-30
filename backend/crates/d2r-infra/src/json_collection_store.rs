//! The collections (`CollectionStore` port): folder `collection/` of the data folder, one file
//! per game mode, `<kind>.json`, `-hardcore` before `.json` for hardcore (`<kind>` being
//! `expansion` or `rotw`), each `{"version":1,"startedAt":…,"finds":[…]}`, the finds sorted
//! by key, each written as its key, the date it was found (`foundAt`), its origin
//! (`chronicle`, `scan` or `foundBefore`), the source of a Chronicle find when there is one,
//! and whether it is a novelty; then, once a scan was recorded with them, `runeCounts`: the
//! number of each rune that scan saw, by code. A file that cannot be read is logged and left
//! untouched. The submodule `dated` keeps the dated collections and the trophies in the same
//! folder.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::num::NonZeroU16;
use std::path::{Path, PathBuf};

use d2r_app::collection::collection_store::{CollectionStore, LoadedCollection};
use d2r_app::collection::copy_store::CollectionCopyStore;
use d2r_app::collection::dated_collection::DatedCollection;
use d2r_app::collection::dated_store::LoadedDatedCollection;
use d2r_app::collection::mode_collection::{Collection, Find, Origin};
use d2r_app::collection::rune_counts::RuneCounts;
use d2r_app::collection::trophy::Trophy;
use d2r_app::time::timestamp::Timestamp;
use d2r_core::game_mode::GameMode;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::versioned_json;

mod dated;

pub(crate) use dated::{dated_of, trophies_of};

/// Folder of the collections, in the data folder.
const FOLDER: &str = "collection";

/// The collections of a data folder, one per game mode.
#[derive(Clone, Debug)]
pub struct JsonCollectionStore {
    folder: PathBuf,
}

impl JsonCollectionStore {
    /// The collections of the data folder `data_dir` (`JsonSettingsStore::data_dir`).
    pub fn new(data_dir: &Path) -> Self {
        JsonCollectionStore {
            folder: data_dir.join(FOLDER),
        }
    }

    /// The file of the collection of `mode`.
    fn file(&self, mode: GameMode) -> PathBuf {
        self.mode_file(mode, "")
    }

    /// The file of `mode` in the folder of the collections: the name of its kind of game,
    /// `-hardcore` for hardcore, then `suffix` and `.json`.
    fn mode_file(&self, mode: GameMode, suffix: &str) -> PathBuf {
        let hardcore = if mode.hardcore { "-hardcore" } else { "" };
        self.folder
            .join(format!("{}{hardcore}{suffix}.json", mode.game_kind.key()))
    }

    /// The collection kept in `file`, none when there is no file; why it cannot be read
    /// otherwise.
    fn read(file: &Path) -> Result<Option<Collection>, String> {
        read_versioned(file, StoredCollection::into_collection)
    }

    /// The collection kept in `file`, as the store holds it.
    fn load_file(file: &Path) -> LoadedCollection {
        match Self::read(file) {
            Ok(Some(collection)) => LoadedCollection::Started(collection),
            Ok(None) => LoadedCollection::NotStarted,
            Err(reason) => LoadedCollection::Unreadable { reason },
        }
    }

    /// Writes `collection` into `file`; the size of the file written, in bytes.
    fn save_file(file: &Path, collection: &Collection) -> io::Result<u64> {
        versioned_json::save(file, &StoredCollection::of(collection))
    }
}

/// The content of the versioned file `file`, as `stored` reads it, none when there is no
/// file; why it cannot be read otherwise, after the path of the file.
fn read_versioned<S: DeserializeOwned, T>(
    file: &Path,
    stored: impl FnOnce(S) -> Result<T, String>,
) -> Result<Option<T>, String> {
    match versioned_json::load::<S>(file)? {
        Some(content) => stored(content)
            .map(Some)
            .map_err(|reason| format!("{}: {reason}", file.display())),
        None if file.exists() => Err(format!("{}: not a file", file.display())),
        None => Ok(None),
    }
}

/// The collection of the file text `text`; why it cannot be read otherwise (not JSON, another
/// version, other fields, a find written twice).
pub(crate) fn collection_of(text: &str) -> Result<Collection, String> {
    versioned_json::parse::<StoredCollection>(text)?.into_collection()
}

impl CollectionStore for JsonCollectionStore {
    fn load(&self, mode: GameMode) -> LoadedCollection {
        let loaded = Self::load_file(&self.file(mode));
        if let LoadedCollection::Unreadable { reason } = &loaded {
            tracing::warn!("The collection of {mode} cannot be read: {reason}");
        }
        loaded
    }

    fn save(&self, mode: GameMode, collection: &Collection) -> io::Result<()> {
        Self::save_file(&self.file(mode), collection).map(drop)
    }
}

/// A copy is a file in the format of the collections, wherever it is.
impl CollectionCopyStore for JsonCollectionStore {
    fn load_copy(&self, file: &Path) -> LoadedCollection {
        Self::load_file(file)
    }

    fn save_copy(&self, file: &Path, collection: &Collection) -> io::Result<u64> {
        Self::save_file(file, collection)
    }

    fn load_dated_copy(&self, file: &Path) -> LoadedDatedCollection {
        dated::load_dated_file(file)
    }

    fn save_dated_copy(&self, file: &Path, dated: &DatedCollection) -> io::Result<u64> {
        dated::save_dated_file(file, dated)
    }

    fn load_trophies_copy(&self, file: &Path) -> Result<Vec<Trophy>, String> {
        dated::read_trophies(file).map(|trophies| trophies.into_values().collect())
    }

    fn save_trophies_copy(&self, file: &Path, trophies: &[Trophy]) -> io::Result<u64> {
        dated::save_trophies_file(file, trophies)
    }

    /// A partial file set aside is removed after a failure.
    fn set_aside(&self, mode: GameMode, to: &Path) -> io::Result<bool> {
        set_aside(&self.file(mode), to)
    }
}

/// Copies `file`, as it is, to the new file `to`, creating its folders; refused when `to`
/// exists. Whether there was a file to copy. A partial copy is removed after a failure.
fn set_aside(file: &Path, to: &Path) -> io::Result<bool> {
    if !file.exists() {
        return Ok(false);
    }
    fs::create_dir_all(to.parent().unwrap_or(Path::new("")))?;
    let mut target = OpenOptions::new().write(true).create_new(true).open(to)?;
    File::open(file)
        .and_then(|mut source| io::copy(&mut source, &mut target))
        .inspect_err(|_| {
            drop(target);
            let _ = fs::remove_file(to);
        })?;
    Ok(true)
}

/// A collection as its file holds it.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoredCollection {
    started_at: Timestamp,
    /// Sorted by key.
    finds: Vec<StoredFind>,
    /// The number of each rune the last recorded scan saw, by code; absent before the first
    /// one, and in a file written before the numbers were kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rune_counts: Option<BTreeMap<String, u64>>,
}

/// A find as its file holds it.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoredFind {
    key: String,
    found_at: Timestamp,
    #[serde(flatten)]
    origin: StoredOrigin,
    novelty: bool,
}

/// The origin of a find, field `origin` of its object, with the field `source` of a Chronicle
/// find that has one.
#[derive(Serialize, Deserialize)]
#[serde(tag = "origin", rename_all = "camelCase")]
enum StoredOrigin {
    Chronicle {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source: Option<NonZeroU16>,
    },
    Scan,
    FoundBefore,
}

impl StoredCollection {
    /// The file content of `collection`.
    fn of(collection: &Collection) -> Self {
        StoredCollection {
            started_at: collection.started_at(),
            finds: stored_finds(collection),
            rune_counts: collection.rune_counts().map(stored_runes),
        }
    }

    /// The collection of the file; why it cannot be one otherwise (a key written twice).
    fn into_collection(self) -> Result<Collection, String> {
        Ok(Collection::restore(
            self.started_at,
            finds_of(self.finds)?,
            self.rune_counts.map(RuneCounts::restore),
        ))
    }
}

/// The finds of `collection` as its file holds them, sorted by key.
fn stored_finds(collection: &Collection) -> Vec<StoredFind> {
    collection
        .finds()
        .map(|(key, find)| StoredFind {
            key: key.to_owned(),
            found_at: find.found_at,
            origin: match find.origin {
                Origin::Chronicle { source } => StoredOrigin::Chronicle { source },
                Origin::Scan => StoredOrigin::Scan,
                Origin::FoundBefore => StoredOrigin::FoundBefore,
            },
            novelty: find.novelty,
        })
        .collect()
}

/// The number of each rune of `counts`, by code, as a file holds them.
fn stored_runes(counts: &RuneCounts) -> BTreeMap<String, u64> {
    counts
        .counts()
        .map(|(code, count)| (code.to_owned(), count))
        .collect()
}

/// The finds of a file, by key; why they cannot be read otherwise (a key written twice).
fn finds_of(stored: Vec<StoredFind>) -> Result<BTreeMap<String, Find>, String> {
    let mut finds = BTreeMap::new();
    for stored in stored {
        let find = Find {
            found_at: stored.found_at,
            origin: match stored.origin {
                StoredOrigin::Chronicle { source } => Origin::Chronicle { source },
                StoredOrigin::Scan => Origin::Scan,
                StoredOrigin::FoundBefore => Origin::FoundBefore,
            },
            novelty: stored.novelty,
        };
        match finds.entry(stored.key) {
            Entry::Vacant(entry) => {
                entry.insert(find);
            }
            Entry::Occupied(entry) => {
                return Err(format!("the find {} is written twice", entry.key()));
            }
        }
    }
    Ok(finds)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fs::{self, OpenOptions};
    use std::io;
    use std::os::windows::fs::OpenOptionsExt;
    use std::path::PathBuf;

    use d2r_app::collection::collection_store::{CollectionStore, LoadedCollection};
    use d2r_app::collection::copy_store::CollectionCopyStore;
    use d2r_app::collection::mode_collection::{Collection, Recording, Sighting};
    use d2r_app::collection::rune_counts::RuneCounts;
    use d2r_app::testing::log_capture::captured;
    use d2r_app::time::timestamp::Timestamp;
    use d2r_core::game_mode::GameMode;
    use d2r_game_data::game_kind::GameKind::Warlock;
    use d2r_test_tag::tag;
    use tempfile::TempDir;
    use tracing::Level;

    use super::JsonCollectionStore;

    /// Reign of the Warlock, softcore.
    const WARLOCK: GameMode = GameMode::new(Warlock, false);

    /// 2026-01-01T00:00:00Z.
    const NEW_YEAR: i64 = 1_767_225_600_000;

    fn at(minutes: i64) -> Timestamp {
        Timestamp::from_millis(NEW_YEAR + minutes * 60_000)
    }

    /// A collection with a find of each origin, a Chronicle find with and without source, and
    /// novelties or not.
    fn collection() -> Collection {
        let mut collection = Collection::start(at(0));
        collection.record(Sighting::scan("set:7", at(4)), Recording::AfterStart);
        collection.record(
            Sighting::chronicle("unique:122", 517, 29_453_760 + 90),
            Recording::AfterStart,
        );
        collection.record(
            Sighting::chronicle("unique:3", 0, 29_453_760 - 60),
            Recording::TakeOver,
        );
        collection.record(
            Sighting::found_before("rune:r01", at(0)),
            Recording::TakeOver,
        );
        collection.keep_rune_counts(RuneCounts::restore(BTreeMap::from([
            ("r25".to_owned(), 1),
            ("r01".to_owned(), 2),
        ])));
        collection
    }

    const WRITTEN: &str = concat!(
        r#"{"version":1,"startedAt":1767225600000,"finds":["#,
        r#"{"key":"rune:r01","foundAt":1767225600000,"origin":"foundBefore","novelty":false},"#,
        r#"{"key":"set:7","foundAt":1767225840000,"origin":"scan","novelty":true},"#,
        r#"{"key":"unique:122","foundAt":1767231000000,"origin":"chronicle","source":517,"novelty":true},"#,
        r#"{"key":"unique:3","foundAt":1767222000000,"origin":"chronicle","novelty":false}],"#,
        r#""runeCounts":{"r01":2,"r25":1}}"#
    );

    fn folder(dir: &TempDir) -> PathBuf {
        dir.path().join("collection")
    }

    /// The file of the collection of Reign of the Warlock, softcore.
    fn warlock_file(dir: &TempDir) -> PathBuf {
        folder(dir).join("rotw.json")
    }

    /// The names of the files of the folder of the collections, sorted.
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

    #[tag(unit)]
    #[test]
    fn a_collection_is_written_sorted_by_key_and_read_back() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonCollectionStore::new(dir.path());
        store.save(WARLOCK, &collection()).expect("written");
        assert_eq!(files(&dir), ["rotw.json"]);
        assert_eq!(
            fs::read_to_string(warlock_file(&dir)).expect("read"),
            WRITTEN
        );
        let (loaded, logs) = captured(|| store.load(WARLOCK));
        assert_eq!(loaded, LoadedCollection::Started(collection()));
        assert_eq!(logs, []);
    }

    #[tag(unit)]
    #[test]
    fn a_collection_with_nothing_found_is_read_back_started() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonCollectionStore::new(dir.path());
        store
            .save(WARLOCK, &Collection::start(at(3)))
            .expect("written");
        assert_eq!(
            fs::read_to_string(warlock_file(&dir)).expect("read"),
            r#"{"version":1,"startedAt":1767225780000,"finds":[]}"#
        );
        assert_eq!(
            store.load(WARLOCK),
            LoadedCollection::Started(Collection::start(at(3)))
        );
    }

    #[tag(unit)]
    #[test]
    fn a_collection_kept_without_rune_counts_is_read_without_them() {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(folder(&dir)).expect("folder");
        let without = WRITTEN.replace(r#","runeCounts":{"r01":2,"r25":1}"#, "");
        fs::write(warlock_file(&dir), &without).expect("written");
        let store = JsonCollectionStore::new(dir.path());
        let finds = collection()
            .finds()
            .map(|(key, find)| (key.to_owned(), *find))
            .collect();
        let uncounted = Collection::restore(at(0), finds, None);
        assert_eq!(
            store.load(WARLOCK),
            LoadedCollection::Started(uncounted.clone())
        );
        store.save(WARLOCK, &uncounted).expect("written");
        assert_eq!(
            fs::read_to_string(warlock_file(&dir)).expect("read"),
            without
        );
    }

    #[tag(unit)]
    #[test]
    fn a_collection_without_file_is_not_started() {
        let dir = TempDir::new().expect("temporary folder");
        let (loaded, logs) = captured(|| JsonCollectionStore::new(dir.path()).load(WARLOCK));
        assert_eq!(loaded, LoadedCollection::NotStarted);
        assert_eq!(logs, []);
    }

    #[tag(unit)]
    #[test]
    fn each_mode_keeps_its_collection_in_its_own_file() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonCollectionStore::new(dir.path());
        let collection_of = |index: i64| Collection::start(at(index));
        for (index, mode) in (0..).zip(GameMode::ALL) {
            store.save(mode, &collection_of(index)).expect("written");
        }
        assert_eq!(
            files(&dir),
            [
                "expansion-hardcore.json",
                "expansion.json",
                "rotw-hardcore.json",
                "rotw.json"
            ]
        );
        for (index, mode) in (0..).zip(GameMode::ALL) {
            assert_eq!(
                store.load(mode),
                LoadedCollection::Started(collection_of(index)),
                "{mode}"
            );
        }
    }

    /// The reason the collection of Reign of the Warlock, softcore, written as `content`,
    /// cannot be read, after checking that it is logged and that the file is left untouched.
    fn unreadable_reason(content: &str) -> String {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(folder(&dir)).expect("folder");
        fs::write(warlock_file(&dir), content).expect("written");
        let reason = logged_reason(&dir);
        assert_eq!(
            fs::read_to_string(warlock_file(&dir)).expect("kept"),
            content
        );
        assert_eq!(files(&dir), ["rotw.json"]);
        assert!(
            reason.starts_with(&format!("{}: ", warlock_file(&dir).display())),
            "{reason}"
        );
        reason
    }

    /// The reason the collection of Reign of the Warlock, softcore, of `dir` cannot be read,
    /// after checking that it is logged once as a warning.
    fn logged_reason(dir: &TempDir) -> String {
        let (loaded, logs) = captured(|| JsonCollectionStore::new(dir.path()).load(WARLOCK));
        assert_eq!(logs.len(), 1, "{logs:?}");
        assert_eq!(logs[0].0, Level::WARN);
        let reason = logs[0]
            .1
            .strip_prefix("The collection of Reign of the Warlock, softcore cannot be read: ")
            .expect("the warning")
            .to_owned();
        assert_eq!(
            loaded,
            LoadedCollection::Unreadable {
                reason: reason.clone()
            }
        );
        reason
    }

    #[tag(unit)]
    #[test]
    fn a_file_that_is_not_a_collection_is_reported_logged_and_kept() {
        assert!(unreadable_reason("{").contains("EOF"));
        assert!(
            unreadable_reason(&WRITTEN.replace(r#""version":1"#, r#""version":2"#))
                .ends_with(": unsupported version 2")
        );
        assert!(
            unreadable_reason(&WRITTEN.replace(r#""scan""#, r#""trade""#))
                .contains("unknown variant `trade`")
        );
        assert!(
            unreadable_reason(&WRITTEN.replace(r#""source":517"#, r#""source":0"#))
                .contains("nonzero")
        );
        assert!(
            unreadable_reason(&WRITTEN.replace(r#""key":"set:7""#, r#""key":"rune:r01""#))
                .ends_with(": the find rune:r01 is written twice")
        );
        assert!(
            unreadable_reason(&WRITTEN.replace(r#""r01":2"#, r#""r01":-2"#))
                .contains("invalid value")
        );
    }

    #[tag(unit)]
    #[test]
    fn a_folder_in_place_of_the_file_is_reported_and_kept() {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(warlock_file(&dir)).expect("a folder in the way");
        let reason = logged_reason(&dir);
        assert_eq!(
            reason,
            format!("{}: not a file", warlock_file(&dir).display())
        );
        assert!(warlock_file(&dir).is_dir());
    }

    #[tag(unit)]
    #[test]
    fn a_file_that_cannot_be_opened_is_reported_and_kept() {
        let dir = TempDir::new().expect("temporary folder");
        JsonCollectionStore::new(dir.path())
            .save(WARLOCK, &collection())
            .expect("written");
        // opened without sharing: Windows refuses to read it
        let held = OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(warlock_file(&dir))
            .expect("held");
        let reason = logged_reason(&dir);
        drop(held);
        assert!(
            reason.starts_with(&format!("{}: ", warlock_file(&dir).display())),
            "{reason}"
        );
        assert_eq!(
            fs::read_to_string(warlock_file(&dir)).expect("kept"),
            WRITTEN
        );
    }

    #[tag(unit)]
    #[test]
    fn a_folder_that_cannot_be_created_fails_the_write() {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(folder(&dir), "").expect("a file in the way");
        let store = JsonCollectionStore::new(dir.path());
        assert!(store.save(WARLOCK, &collection()).is_err());
    }

    #[tag(unit)]
    #[test]
    fn a_file_that_cannot_be_replaced_fails_the_write_without_leaving_a_temporary_one() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonCollectionStore::new(dir.path());
        store.save(WARLOCK, &collection()).expect("written");
        let held = OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(warlock_file(&dir))
            .expect("held");
        let written = store.save(WARLOCK, &Collection::start(at(9)));
        drop(held);
        assert!(written.is_err());
        assert_eq!(files(&dir), ["rotw.json"]);
        assert_eq!(
            fs::read_to_string(warlock_file(&dir)).expect("kept"),
            WRITTEN
        );
    }

    #[tag(unit)]
    #[test]
    fn a_copy_is_written_in_the_format_of_the_collections_and_read_back() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonCollectionStore::new(dir.path());
        let copy = dir
            .path()
            .join("copies")
            .join("20261210-ROTW")
            .join("collection.json");
        assert_eq!(store.load_copy(&copy), LoadedCollection::NotStarted);
        let size = store.save_copy(&copy, &collection()).expect("written");
        assert_eq!(fs::read_to_string(&copy).expect("read"), WRITTEN);
        assert_eq!(size, u64::try_from(WRITTEN.len()).expect("a size"));
        let (loaded, logs) = captured(|| store.load_copy(&copy));
        assert_eq!(loaded, LoadedCollection::Started(collection()));
        assert_eq!(logs, []);
        // a copy is no collection of a mode
        assert!(!folder(&dir).exists());
        // and the collection of a mode is read back as a copy
        store.save(WARLOCK, &collection()).expect("written");
        assert_eq!(
            store.load_copy(&warlock_file(&dir)),
            LoadedCollection::Started(collection())
        );
    }

    #[tag(unit)]
    #[test]
    fn a_copy_that_cannot_be_read_is_reported_without_a_log() {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(folder(&dir)).expect("folder");
        fs::write(warlock_file(&dir), "{").expect("written");
        let store = JsonCollectionStore::new(dir.path());
        let (loaded, logs) = captured(|| store.load_copy(&warlock_file(&dir)));
        assert_eq!(logs, []);
        // the reason the collection of the mode, in the same file, gives
        let (expected, logged) = captured(|| store.load(WARLOCK));
        assert_eq!(logged.len(), 1);
        assert!(matches!(expected, LoadedCollection::Unreadable { .. }));
        assert_eq!(loaded, expected);
        // a folder in place of the copy
        assert_eq!(
            store.load_copy(dir.path()),
            LoadedCollection::Unreadable {
                reason: format!("{}: not a file", dir.path().display())
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn a_copy_that_cannot_be_written_is_refused() {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(dir.path().join("blocked"), "a file in the way").expect("written");
        let copy = dir.path().join("blocked").join("collection.json");
        assert!(
            JsonCollectionStore::new(dir.path())
                .save_copy(&copy, &collection())
                .is_err()
        );
    }

    #[tag(unit)]
    #[test]
    fn the_file_of_a_collection_is_set_aside_as_it_is() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonCollectionStore::new(dir.path());
        let to = dir.path().join("set-aside").join("20261210").join("a.json");
        // no file: nothing set aside
        assert!(!store.set_aside(WARLOCK, &to).expect("nothing"));
        assert!(!to.exists());
        // an unreadable file is set aside as it is
        fs::create_dir_all(folder(&dir)).expect("folder");
        fs::write(warlock_file(&dir), "{").expect("written");
        assert!(store.set_aside(WARLOCK, &to).expect("set aside"));
        assert_eq!(fs::read_to_string(&to).expect("read"), "{");
        assert_eq!(fs::read_to_string(warlock_file(&dir)).expect("kept"), "{");
        // a file already there is never replaced: the copy is refused as existing
        fs::write(warlock_file(&dir), "[").expect("written");
        let error = store.set_aside(WARLOCK, &to).expect_err("exists");
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read_to_string(&to).expect("read"), "{");
    }

    #[tag(unit)]
    #[test]
    fn a_collection_that_cannot_be_read_leaves_no_file_set_aside() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonCollectionStore::new(dir.path());
        store.save(WARLOCK, &collection()).expect("written");
        let held = OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(warlock_file(&dir))
            .expect("held");
        let to = dir.path().join("set-aside").join("a.json");
        assert!(store.set_aside(WARLOCK, &to).is_err());
        drop(held);
        assert!(!to.exists());
        // a set-aside folder that cannot be created
        fs::write(dir.path().join("blocked"), "a file in the way").expect("written");
        assert!(
            store
                .set_aside(WARLOCK, &dir.path().join("blocked").join("a.json"))
                .is_err()
        );
    }
}
