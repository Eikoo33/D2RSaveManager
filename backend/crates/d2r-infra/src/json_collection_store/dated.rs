//! The dated collections and the trophies (`DatedCollectionStore` port), next to the global
//! collections in the folder `collection/`, two files per game mode:
//!
//! - `<mode>-dated.json`: the dated collection in progress (or complete, until it becomes a
//!   trophy): `{"version":1,"startedAt":…,"endedAt":…,"finds":[…],"runeCounts":{…},
//!   "snapshot":{"items":[…],"runeCounts":{…}},"pauses":[{"from":…,"to":…}]}`, `endedAt` only
//!   once complete; the finds and the numbers of runes as in the file of the global
//!   collection; the items of the snapshot each written as its identity (`id:0000cafe`,
//!   `content:…`), sorted, each once; `pauses` only once paused, in order, `to` only once
//!   resumed;
//! - `<mode>-trophies.json`: the trophies, `{"version":1,"trophies":[…]}`, sorted by start
//!   date, each `{"startedAt":…,"endedAt":…,"finds":[…]}`.
//!
//! `<mode>` is the name of the file of the global collection (`rotw`, `expansion-hardcore`).
//! A file that cannot be read is logged and left untouched.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use d2r_app::collection::dated_collection::{DatedCollection, Pause};
use d2r_app::collection::dated_store::{DatedCollectionStore, LoadedDatedCollection};
use d2r_app::collection::mode_collection::Collection;
use d2r_app::collection::rune_counts::RuneCounts;
use d2r_app::collection::start_snapshot::StartSnapshot;
use d2r_app::collection::trophy::Trophy;
use d2r_app::scan::item_identity::ItemIdentity;
use d2r_app::time::timestamp::Timestamp;
use d2r_core::game_mode::GameMode;
use serde::{Deserialize, Serialize};

use super::{
    JsonCollectionStore, StoredFind, finds_of, read_versioned, set_aside, stored_finds,
    stored_runes,
};
use crate::versioned_json;

impl JsonCollectionStore {
    /// The file of the dated collection of `mode`.
    fn dated_file(&self, mode: GameMode) -> PathBuf {
        self.mode_file(mode, "-dated")
    }

    /// The file of the trophies of `mode`.
    fn trophies_file(&self, mode: GameMode) -> PathBuf {
        self.mode_file(mode, "-trophies")
    }
}

impl DatedCollectionStore for JsonCollectionStore {
    fn load_dated(&self, mode: GameMode) -> LoadedDatedCollection {
        let loaded = load_dated_file(&self.dated_file(mode));
        if let LoadedDatedCollection::Unreadable { reason } = &loaded {
            tracing::warn!("The dated collection of {mode} cannot be read: {reason}");
        }
        loaded
    }

    fn save_dated(&self, mode: GameMode, dated: &DatedCollection) -> io::Result<()> {
        save_dated_file(&self.dated_file(mode), dated).map(drop)
    }

    fn delete_dated(&self, mode: GameMode) -> io::Result<bool> {
        match fs::remove_file(self.dated_file(mode)) {
            Ok(()) => Ok(true),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error),
        }
    }

    /// A partial file set aside is removed after a failure.
    fn set_aside_dated(&self, mode: GameMode, to: &Path) -> io::Result<bool> {
        set_aside(&self.dated_file(mode), to)
    }

    fn trophies(&self, mode: GameMode) -> Result<Vec<Trophy>, String> {
        read_trophies(&self.trophies_file(mode))
            .map(|trophies| trophies.into_values().collect())
            .inspect_err(|reason| {
                tracing::warn!("The trophies of {mode} cannot be read: {reason}");
            })
    }

    fn save_trophies(&self, mode: GameMode, trophies: &[Trophy]) -> io::Result<()> {
        save_trophies_file(&self.trophies_file(mode), trophies).map(drop)
    }

    fn add_trophy(&self, mode: GameMode, trophy: &Trophy) -> io::Result<()> {
        let file = self.trophies_file(mode);
        let mut trophies = read_trophies(&file)
            .map_err(|reason| io::Error::other(format!("the trophies cannot be read: {reason}")))?;
        trophies.insert(trophy.started_at(), trophy.clone());
        let trophies: Vec<Trophy> = trophies.into_values().collect();
        self.save_trophies(mode, &trophies)
    }
}

/// The dated collection of the file text `text`; why it cannot be read otherwise (not JSON,
/// another version, other fields, a find written twice, an item that is not an identity).
pub(crate) fn dated_of(text: &str) -> Result<DatedCollection, String> {
    versioned_json::parse::<StoredDated>(text)?.into_dated()
}

/// The trophies of the file text `text`, sorted by start date; why they cannot be read
/// otherwise (not JSON, another version, other fields, a start date or a find written twice).
pub(crate) fn trophies_of(text: &str) -> Result<Vec<Trophy>, String> {
    let trophies = versioned_json::parse::<StoredTrophies>(text)?.into_trophies()?;
    Ok(trophies.into_values().collect())
}

/// The dated collection kept in `file`, as the store holds it. Logs nothing.
pub(super) fn load_dated_file(file: &Path) -> LoadedDatedCollection {
    match read_versioned(file, StoredDated::into_dated) {
        Ok(Some(dated)) => LoadedDatedCollection::Kept(dated),
        Ok(None) => LoadedDatedCollection::Absent,
        Err(reason) => LoadedDatedCollection::Unreadable { reason },
    }
}

/// Writes `dated` into `file`; the size of the file written, in bytes.
pub(super) fn save_dated_file(file: &Path, dated: &DatedCollection) -> io::Result<u64> {
    versioned_json::save(file, &StoredDated::of(dated))
}

/// The trophies kept in `file`, by start date, none when there is no file; why they cannot be
/// read otherwise.
pub(super) fn read_trophies(file: &Path) -> Result<BTreeMap<Timestamp, Trophy>, String> {
    read_versioned(file, StoredTrophies::into_trophies).map(Option::unwrap_or_default)
}

/// Writes `trophies` into `file`, sorted by start date; the size of the file written, in bytes.
pub(super) fn save_trophies_file(file: &Path, trophies: &[Trophy]) -> io::Result<u64> {
    let mut trophies: Vec<&Trophy> = trophies.iter().collect();
    trophies.sort_by_key(|trophy| trophy.started_at());
    let stored = StoredTrophies {
        trophies: trophies.into_iter().map(StoredTrophy::of).collect(),
    };
    versioned_json::save(file, &stored)
}

/// A dated collection as its file holds it.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoredDated {
    started_at: Timestamp,
    /// Only once complete.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ended_at: Option<Timestamp>,
    /// Sorted by key.
    finds: Vec<StoredFind>,
    /// The number of each rune the last recorded scan saw, by code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rune_counts: Option<BTreeMap<String, u64>>,
    snapshot: StoredSnapshot,
    /// In order; only when the collection was paused.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pauses: Vec<StoredPause>,
}

/// A pause of a dated collection as its file holds it.
#[derive(Serialize, Deserialize)]
struct StoredPause {
    from: Timestamp,
    /// Only once the collection was resumed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    to: Option<Timestamp>,
}

/// The start snapshot of a dated collection as its file holds it.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoredSnapshot {
    /// The identity of each item, sorted, each once.
    items: Vec<String>,
    /// The number of each rune, by code.
    rune_counts: BTreeMap<String, u64>,
}

impl StoredDated {
    /// The file content of `dated`.
    fn of(dated: &DatedCollection) -> Self {
        let collection = dated.collection();
        let snapshot = dated.snapshot();
        StoredDated {
            started_at: dated.started_at(),
            ended_at: dated.ended_at(),
            finds: stored_finds(collection),
            rune_counts: collection.rune_counts().map(stored_runes),
            snapshot: StoredSnapshot {
                items: snapshot
                    .identities()
                    .map(|identity| identity.to_string())
                    .collect(),
                rune_counts: stored_runes(snapshot.runes()),
            },
            pauses: dated
                .pauses()
                .iter()
                .map(|pause| StoredPause {
                    from: pause.from,
                    to: pause.to,
                })
                .collect(),
        }
    }

    /// The dated collection of the file; why it cannot be one otherwise (a find written twice,
    /// an item that is not an identity).
    fn into_dated(self) -> Result<DatedCollection, String> {
        let identities = self
            .snapshot
            .items
            .iter()
            .map(|text| {
                text.parse::<ItemIdentity>()
                    .map_err(|_| format!("not an item identity: {text}"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(DatedCollection::restore(
            Collection::restore(
                self.started_at,
                finds_of(self.finds)?,
                self.rune_counts.map(RuneCounts::restore),
            ),
            StartSnapshot::new(identities, RuneCounts::restore(self.snapshot.rune_counts)),
            self.ended_at,
            self.pauses
                .into_iter()
                .map(|pause| Pause {
                    from: pause.from,
                    to: pause.to,
                })
                .collect(),
        ))
    }
}

/// The trophies of a game mode as their file holds them.
#[derive(Serialize, Deserialize)]
struct StoredTrophies {
    /// Sorted by start date.
    trophies: Vec<StoredTrophy>,
}

/// A trophy as its file holds it.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoredTrophy {
    started_at: Timestamp,
    ended_at: Timestamp,
    /// Sorted by key.
    finds: Vec<StoredFind>,
}

impl StoredTrophy {
    /// The file content of `trophy`.
    fn of(trophy: &Trophy) -> Self {
        StoredTrophy {
            started_at: trophy.started_at(),
            ended_at: trophy.ended_at(),
            finds: stored_finds(trophy.collection()),
        }
    }
}

impl StoredTrophies {
    /// The trophies of the file, by start date; why they cannot be read otherwise (a start
    /// date or a find written twice).
    fn into_trophies(self) -> Result<BTreeMap<Timestamp, Trophy>, String> {
        let mut trophies = BTreeMap::new();
        for stored in self.trophies {
            let trophy =
                Trophy::restore(stored.started_at, stored.ended_at, finds_of(stored.finds)?);
            match trophies.entry(stored.started_at) {
                Entry::Vacant(entry) => {
                    entry.insert(trophy);
                }
                Entry::Occupied(entry) => {
                    return Err(format!(
                        "the trophy started at {} is written twice",
                        entry.key().as_millis()
                    ));
                }
            }
        }
        Ok(trophies)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fs;
    use std::io;
    use std::num::NonZeroU32;
    use std::path::PathBuf;

    use d2r_app::collection::collection_store::{CollectionStore, LoadedCollection};
    use d2r_app::collection::copy_store::CollectionCopyStore;
    use d2r_app::collection::dated_collection::DatedCollection;
    use d2r_app::collection::dated_store::{
        DatedCollectionStore, LoadedDatedCollection, keep_as_trophy,
    };
    use d2r_app::collection::mode_collection::{Collection, Find, Origin};
    use d2r_app::collection::rune_counts::RuneCounts;
    use d2r_app::collection::start_snapshot::StartSnapshot;
    use d2r_app::collection::trophy::Trophy;
    use d2r_app::scan::item_identity::ItemIdentity;
    use d2r_app::testing::log_capture::captured;
    use d2r_app::time::timestamp::Timestamp;
    use d2r_core::game_mode::GameMode;
    use d2r_game_data::game_kind::GameKind::Warlock;
    use d2r_test_tag::tag;
    use tempfile::TempDir;
    use tracing::Level;

    use super::super::JsonCollectionStore;

    /// Reign of the Warlock, softcore.
    const WARLOCK: GameMode = GameMode::new(Warlock, false);

    /// 2026-01-01T00:00:00Z.
    const NEW_YEAR: i64 = 1_767_225_600_000;

    fn at(minutes: i64) -> Timestamp {
        Timestamp::from_millis(NEW_YEAR + minutes * 60_000)
    }

    fn id(identifier: u32) -> ItemIdentity {
        ItemIdentity::Id(NonZeroU32::new(identifier).expect("not zero"))
    }

    fn runes(held: &[(&str, u64)]) -> RuneCounts {
        RuneCounts::restore(
            held.iter()
                .map(|(code, count)| ((*code).to_owned(), *count))
                .collect(),
        )
    }

    fn scan_find(at: Timestamp) -> Find {
        Find {
            found_at: at,
            origin: Origin::Scan,
            novelty: true,
        }
    }

    /// A dated collection started at `at(0)` over a snapshot of three items and two Ist, with
    /// a find of a scan and one more Ist since, complete at `ended_at` when there is one.
    fn dated(ended_at: Option<Timestamp>) -> DatedCollection {
        let finds = BTreeMap::from([("set:7".to_owned(), scan_find(at(4)))]);
        DatedCollection::restore(
            Collection::restore(at(0), finds, Some(runes(&[("r24", 3)]))),
            StartSnapshot::new(
                [ItemIdentity::Content(0xAB), id(0xCAFE), id(0x12)],
                runes(&[("r24", 2)]),
            ),
            ended_at,
            Vec::new(),
        )
    }

    const WRITTEN: &str = concat!(
        r#"{"version":1,"startedAt":1767225600000,"finds":["#,
        r#"{"key":"set:7","foundAt":1767225840000,"origin":"scan","novelty":true}],"#,
        r#""runeCounts":{"r24":3},"#,
        r#""snapshot":{"items":["id:00000012","id:0000cafe","content:00000000000000ab"],"#,
        r#""runeCounts":{"r24":2}}}"#
    );

    fn folder(dir: &TempDir) -> PathBuf {
        dir.path().join("collection")
    }

    /// The file of the dated collection of Reign of the Warlock, softcore.
    fn dated_file(dir: &TempDir) -> PathBuf {
        folder(dir).join("rotw-dated.json")
    }

    /// The file of the trophies of Reign of the Warlock, softcore.
    fn trophies_file(dir: &TempDir) -> PathBuf {
        folder(dir).join("rotw-trophies.json")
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
    fn a_dated_collection_is_written_with_its_snapshot_sorted_and_read_back() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonCollectionStore::new(dir.path());
        store.save_dated(WARLOCK, &dated(None)).expect("written");
        assert_eq!(files(&dir), ["rotw-dated.json"]);
        assert_eq!(fs::read_to_string(dated_file(&dir)).expect("read"), WRITTEN);
        let (loaded, logs) = captured(|| store.load_dated(WARLOCK));
        assert_eq!(loaded, LoadedDatedCollection::Kept(dated(None)));
        assert_eq!(logs, []);
    }

    #[tag(unit)]
    #[test]
    fn a_complete_dated_collection_keeps_its_end_date() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonCollectionStore::new(dir.path());
        store
            .save_dated(WARLOCK, &dated(Some(at(9))))
            .expect("written");
        assert_eq!(
            fs::read_to_string(dated_file(&dir)).expect("read"),
            WRITTEN.replace(
                r#""startedAt":1767225600000,"#,
                r#""startedAt":1767225600000,"endedAt":1767226140000,"#
            )
        );
        assert_eq!(
            store.load_dated(WARLOCK),
            LoadedDatedCollection::Kept(dated(Some(at(9))))
        );
    }

    #[tag(unit)]
    #[test]
    fn a_paused_dated_collection_keeps_its_pauses_in_order() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonCollectionStore::new(dir.path());
        let mut paused = dated(None);
        paused.pause(at(5));
        paused.resume(at(6), [], runes(&[("r24", 3)]));
        paused.pause(at(9));
        store.save_dated(WARLOCK, &paused).expect("written");
        assert_eq!(
            fs::read_to_string(dated_file(&dir)).expect("read"),
            WRITTEN.replace(
                r#""runeCounts":{"r24":2}}}"#,
                r#""runeCounts":{"r24":2}},"pauses":[{"from":1767225900000,"to":1767225960000},{"from":1767226140000}]}"#
            )
        );
        assert_eq!(
            store.load_dated(WARLOCK),
            LoadedDatedCollection::Kept(paused)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_dated_collection_without_rune_counts_is_read_back_without_them() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonCollectionStore::new(dir.path());
        let uncounted = DatedCollection::restore(
            Collection::restore(at(0), BTreeMap::new(), None),
            StartSnapshot::new([], RuneCounts::default()),
            None,
            Vec::new(),
        );
        store.save_dated(WARLOCK, &uncounted).expect("written");
        assert_eq!(
            fs::read_to_string(dated_file(&dir)).expect("read"),
            r#"{"version":1,"startedAt":1767225600000,"finds":[],"snapshot":{"items":[],"runeCounts":{}}}"#
        );
        assert_eq!(
            store.load_dated(WARLOCK),
            LoadedDatedCollection::Kept(uncounted)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_mode_without_a_dated_collection_has_none() {
        let dir = TempDir::new().expect("temporary folder");
        let (loaded, logs) = captured(|| JsonCollectionStore::new(dir.path()).load_dated(WARLOCK));
        assert_eq!(loaded, LoadedDatedCollection::Absent);
        assert_eq!(logs, []);
    }

    /// The reason the dated collection of Reign of the Warlock, softcore, of `dir` cannot be
    /// read, after checking that it is logged once as a warning.
    fn logged_dated_reason(dir: &TempDir) -> String {
        let (loaded, logs) = captured(|| JsonCollectionStore::new(dir.path()).load_dated(WARLOCK));
        assert_eq!(logs.len(), 1, "{logs:?}");
        assert_eq!(logs[0].0, Level::WARN);
        let reason = logs[0]
            .1
            .strip_prefix("The dated collection of Reign of the Warlock, softcore cannot be read: ")
            .expect("the warning")
            .to_owned();
        assert_eq!(
            loaded,
            LoadedDatedCollection::Unreadable {
                reason: reason.clone()
            }
        );
        reason
    }

    /// The reason the dated collection written as `content` cannot be read, after checking
    /// that it is logged and that the file is left untouched.
    fn unreadable_dated_reason(content: &str) -> String {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(folder(&dir)).expect("folder");
        fs::write(dated_file(&dir), content).expect("written");
        let reason = logged_dated_reason(&dir);
        assert_eq!(fs::read_to_string(dated_file(&dir)).expect("kept"), content);
        assert!(
            reason.starts_with(&format!("{}: ", dated_file(&dir).display())),
            "{reason}"
        );
        reason
    }

    #[tag(unit)]
    #[test]
    fn a_file_that_is_not_a_dated_collection_is_reported_logged_and_kept() {
        assert!(unreadable_dated_reason("{").contains("EOF"));
        assert!(
            unreadable_dated_reason(&WRITTEN.replace(r#""version":1"#, r#""version":2"#))
                .ends_with(": unsupported version 2")
        );
        assert!(
            unreadable_dated_reason(&WRITTEN.replace(r#""id:00000012""#, r#""key:12""#))
                .ends_with(": not an item identity: key:12")
        );
        assert!(
            unreadable_dated_reason(&WRITTEN.replace(r#","snapshot":"#, r#","shot":"#))
                .contains("missing field `snapshot`")
        );
        assert!(
            unreadable_dated_reason(&WRITTEN.replace(
                r#""novelty":true}]"#,
                r#""novelty":true},{"key":"set:7","foundAt":1,"origin":"scan","novelty":true}]"#
            ))
            .ends_with(": the find set:7 is written twice")
        );
    }

    #[tag(unit)]
    #[test]
    fn a_folder_in_place_of_the_dated_collection_is_reported_and_kept() {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(dated_file(&dir)).expect("a folder in the way");
        assert_eq!(
            logged_dated_reason(&dir),
            format!("{}: not a file", dated_file(&dir).display())
        );
        assert!(dated_file(&dir).is_dir());
    }

    #[tag(unit)]
    #[test]
    fn a_dated_collection_is_deleted_readable_or_not() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonCollectionStore::new(dir.path());
        assert!(!store.delete_dated(WARLOCK).expect("nothing to delete"));
        store.save_dated(WARLOCK, &dated(None)).expect("written");
        assert!(store.delete_dated(WARLOCK).expect("deleted"));
        assert_eq!(files(&dir), Vec::<String>::new());
        fs::write(dated_file(&dir), "{").expect("written");
        assert!(store.delete_dated(WARLOCK).expect("deleted"));
        assert_eq!(store.load_dated(WARLOCK), LoadedDatedCollection::Absent);
    }

    #[tag(unit)]
    #[test]
    fn the_file_of_a_dated_collection_is_set_aside_as_it_is() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonCollectionStore::new(dir.path());
        let to = dir.path().join("set-aside").join("20261220").join("a.json");
        // no file: nothing set aside
        assert!(!store.set_aside_dated(WARLOCK, &to).expect("nothing"));
        assert!(!to.exists());
        // an unreadable file is set aside as it is, and kept
        fs::create_dir_all(folder(&dir)).expect("folder");
        fs::write(dated_file(&dir), "{").expect("written");
        assert!(store.set_aside_dated(WARLOCK, &to).expect("set aside"));
        assert_eq!(fs::read_to_string(&to).expect("read"), "{");
        assert_eq!(fs::read_to_string(dated_file(&dir)).expect("kept"), "{");
        // a file already there is never replaced: the copy is refused as existing
        fs::write(dated_file(&dir), "[").expect("written");
        let error = store.set_aside_dated(WARLOCK, &to).expect_err("exists");
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read_to_string(&to).expect("read"), "{");
    }

    #[tag(unit)]
    #[test]
    fn a_dated_collection_that_cannot_be_deleted_is_refused_and_kept() {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(dated_file(&dir)).expect("a folder in the way");
        let store = JsonCollectionStore::new(dir.path());
        assert!(store.delete_dated(WARLOCK).is_err());
        assert!(dated_file(&dir).is_dir());
    }

    #[tag(unit)]
    #[test]
    fn a_complete_dated_collection_waits_for_its_trophies_to_be_repaired() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonCollectionStore::new(dir.path());
        let complete = dated(Some(at(9)));
        store.save_dated(WARLOCK, &complete).expect("written");
        fs::write(trophies_file(&dir), "not json").expect("written");
        // the trophies cannot be read: nothing is lost, nothing is replaced
        let (kept, _) = captured(|| keep_as_trophy(&store, WARLOCK, &complete, false));
        assert!(kept.is_err());
        assert_eq!(
            store.load_dated(WARLOCK),
            LoadedDatedCollection::Kept(complete.clone())
        );
        assert_eq!(
            fs::read_to_string(trophies_file(&dir)).expect("read"),
            "not json"
        );
        // repaired: it becomes a trophy
        fs::write(trophies_file(&dir), r#"{"version":1,"trophies":[]}"#).expect("written");
        assert_eq!(
            keep_as_trophy(&store, WARLOCK, &complete, true).ok(),
            Some(true)
        );
        assert_eq!(store.load_dated(WARLOCK), LoadedDatedCollection::Absent);
        assert_eq!(
            store.trophies(WARLOCK),
            Ok(vec![Trophy::of(&complete).expect("complete")])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_dated_collection_that_cannot_be_written_is_refused() {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(folder(&dir), "").expect("a file in the way");
        let store = JsonCollectionStore::new(dir.path());
        assert!(store.save_dated(WARLOCK, &dated(None)).is_err());
    }

    fn trophy(start: i64) -> Trophy {
        Trophy::restore(
            at(start),
            at(start + 9),
            BTreeMap::from([("set:7".to_owned(), scan_find(at(start + 4)))]),
        )
    }

    /// The trophy started at `at(0)`, as its file holds it.
    const TROPHY_0: &str = concat!(
        r#"{"startedAt":1767225600000,"endedAt":1767226140000,"finds":["#,
        r#"{"key":"set:7","foundAt":1767225840000,"origin":"scan","novelty":true}]}"#
    );

    /// The trophy started at `at(10)`, as its file holds it.
    const TROPHY_10: &str = concat!(
        r#"{"startedAt":1767226200000,"endedAt":1767226740000,"finds":["#,
        r#"{"key":"set:7","foundAt":1767226440000,"origin":"scan","novelty":true}]}"#
    );

    /// The file of the trophies `trophies`, in that order.
    fn trophies_text(trophies: [&str; 2]) -> String {
        format!(r#"{{"version":1,"trophies":[{}]}}"#, trophies.join(","))
    }

    #[tag(unit)]
    #[test]
    fn trophies_are_added_sorted_by_start_date_once_each() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonCollectionStore::new(dir.path());
        assert_eq!(store.trophies(WARLOCK), Ok(vec![]));
        store.add_trophy(WARLOCK, &trophy(10)).expect("added");
        store.add_trophy(WARLOCK, &trophy(0)).expect("added");
        store.add_trophy(WARLOCK, &trophy(10)).expect("added again");
        assert_eq!(files(&dir), ["rotw-trophies.json"]);
        assert_eq!(
            fs::read_to_string(trophies_file(&dir)).expect("read"),
            trophies_text([TROPHY_0, TROPHY_10])
        );
        let (trophies, logs) = captured(|| store.trophies(WARLOCK));
        assert_eq!(trophies, Ok(vec![trophy(0), trophy(10)]));
        assert_eq!(logs, []);
    }

    #[tag(unit)]
    #[test]
    fn trophies_saved_replace_those_kept_sorted_by_start_date() {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(folder(&dir)).expect("folder");
        fs::write(trophies_file(&dir), "{").expect("an unreadable file");
        let store = JsonCollectionStore::new(dir.path());
        store
            .save_trophies(WARLOCK, &[trophy(10), trophy(0)])
            .expect("written");
        assert_eq!(
            fs::read_to_string(trophies_file(&dir)).expect("read"),
            trophies_text([TROPHY_0, TROPHY_10])
        );
        store.save_trophies(WARLOCK, &[]).expect("written");
        assert_eq!(store.trophies(WARLOCK), Ok(vec![]));
        fs::remove_dir_all(folder(&dir)).expect("removed");
        fs::write(folder(&dir), "").expect("a file in the way");
        assert!(store.save_trophies(WARLOCK, &[trophy(0)]).is_err());
    }

    #[tag(unit)]
    #[test]
    fn trophies_written_out_of_order_are_read_sorted() {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(folder(&dir)).expect("folder");
        fs::write(trophies_file(&dir), trophies_text([TROPHY_10, TROPHY_0])).expect("written");
        assert_eq!(
            JsonCollectionStore::new(dir.path()).trophies(WARLOCK),
            Ok(vec![trophy(0), trophy(10)])
        );
    }

    /// The reason the trophies written as `content` cannot be read, after checking that it is
    /// logged once as a warning, that adding a trophy is refused, and that the file is left
    /// untouched.
    fn unreadable_trophies_reason(content: &str) -> String {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(folder(&dir)).expect("folder");
        fs::write(trophies_file(&dir), content).expect("written");
        let store = JsonCollectionStore::new(dir.path());
        let (trophies, logs) = captured(|| store.trophies(WARLOCK));
        let reason = trophies.expect_err("unreadable");
        assert_eq!(
            logs,
            [(
                Level::WARN,
                format!("The trophies of Reign of the Warlock, softcore cannot be read: {reason}")
            )]
        );
        let (added, logs) = captured(|| store.add_trophy(WARLOCK, &trophy(20)));
        assert_eq!(
            added.expect_err("refused").to_string(),
            format!("the trophies cannot be read: {reason}")
        );
        assert_eq!(logs, []);
        assert_eq!(
            fs::read_to_string(trophies_file(&dir)).expect("kept"),
            content
        );
        assert_eq!(files(&dir), ["rotw-trophies.json"]);
        assert!(
            reason.starts_with(&format!("{}: ", trophies_file(&dir).display())),
            "{reason}"
        );
        reason
    }

    #[tag(unit)]
    #[test]
    fn a_file_that_is_not_trophies_is_reported_logged_and_kept() {
        assert!(unreadable_trophies_reason("[]").contains("not a JSON object"));
        let same_start = TROPHY_10.replace("1767226200000", "1767225600000");
        assert!(
            unreadable_trophies_reason(&trophies_text([TROPHY_0, &same_start]))
                .ends_with(": the trophy started at 1767225600000 is written twice")
        );
        let found_twice = TROPHY_10.replace(
            r#"}]}"#,
            r#"},{"key":"set:7","foundAt":1,"origin":"scan","novelty":true}]}"#,
        );
        assert!(
            unreadable_trophies_reason(&trophies_text([TROPHY_0, &found_twice]))
                .ends_with(": the find set:7 is written twice")
        );
    }

    #[tag(unit)]
    #[test]
    fn a_folder_in_place_of_the_trophies_is_reported_and_kept() {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(trophies_file(&dir)).expect("a folder in the way");
        let store = JsonCollectionStore::new(dir.path());
        assert_eq!(
            store.trophies(WARLOCK),
            Err(format!("{}: not a file", trophies_file(&dir).display()))
        );
        assert!(store.add_trophy(WARLOCK, &trophy(0)).is_err());
        assert!(trophies_file(&dir).is_dir());
    }

    #[tag(unit)]
    #[test]
    fn trophies_that_cannot_be_written_are_refused() {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(folder(&dir), "").expect("a file in the way");
        let store = JsonCollectionStore::new(dir.path());
        assert!(store.add_trophy(WARLOCK, &trophy(0)).is_err());
    }

    #[tag(unit)]
    #[test]
    fn a_copy_of_a_dated_collection_is_written_in_its_format_and_read_back() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonCollectionStore::new(dir.path());
        let file = dir
            .path()
            .join("20261210-ROTW")
            .join("collection-dated.json");
        let (loaded, logs) = captured(|| store.load_dated_copy(&file));
        assert_eq!(loaded, LoadedDatedCollection::Absent);
        let size = store.save_dated_copy(&file, &dated(None)).expect("written");
        assert_eq!(fs::read_to_string(&file).expect("read"), WRITTEN);
        assert_eq!(size, u64::try_from(WRITTEN.len()).expect("small"));
        assert_eq!(
            store.load_dated_copy(&file),
            LoadedDatedCollection::Kept(dated(None))
        );
        // a copy is not the dated collection of a mode
        assert_eq!(store.load_dated(WARLOCK), LoadedDatedCollection::Absent);
        assert_eq!(logs, []);
    }

    #[tag(unit)]
    #[test]
    fn a_copy_of_a_dated_collection_that_cannot_be_read_is_reported_without_a_log() {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(folder(&dir)).expect("folder");
        fs::write(dated_file(&dir), "{").expect("written");
        let store = JsonCollectionStore::new(dir.path());
        let (loaded, logs) = captured(|| store.load_dated_copy(&dated_file(&dir)));
        assert_eq!(logs, []);
        // the reason the dated collection of the mode, in the same file, gives
        assert_eq!(loaded, store.load_dated(WARLOCK));
        assert_ne!(loaded, LoadedDatedCollection::Absent);
    }

    #[tag(unit)]
    #[test]
    fn a_copy_of_trophies_is_written_in_their_format_and_read_back() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonCollectionStore::new(dir.path());
        let file = dir
            .path()
            .join("20261210-ROTW")
            .join("collection-trophies.json");
        assert_eq!(store.load_trophies_copy(&file), Ok(vec![]));
        let size = store
            .save_trophies_copy(&file, &[trophy(10), trophy(0)])
            .expect("written");
        let text = trophies_text([TROPHY_0, TROPHY_10]);
        assert_eq!(fs::read_to_string(&file).expect("read"), text);
        assert_eq!(size, u64::try_from(text.len()).expect("small"));
        let (loaded, logs) = captured(|| store.load_trophies_copy(&file));
        assert_eq!(loaded, Ok(vec![trophy(0), trophy(10)]));
        assert_eq!(logs, []);
        assert_eq!(store.trophies(WARLOCK), Ok(vec![]));
    }

    #[tag(unit)]
    #[test]
    fn a_copy_of_trophies_that_cannot_be_read_is_reported_without_a_log() {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(folder(&dir)).expect("folder");
        fs::write(trophies_file(&dir), "[]").expect("written");
        let store = JsonCollectionStore::new(dir.path());
        let (loaded, logs) = captured(|| store.load_trophies_copy(&trophies_file(&dir)));
        assert_eq!(logs, []);
        // the reason the trophies of the mode, in the same file, give
        assert_eq!(loaded, store.trophies(WARLOCK));
        assert!(loaded.is_err());
    }

    #[tag(unit)]
    #[test]
    fn copies_of_a_dated_collection_and_of_trophies_that_cannot_be_written_are_refused() {
        let dir = TempDir::new().expect("temporary folder");
        let blocked = dir.path().join("blocked");
        fs::write(&blocked, "").expect("a file in the way");
        let store = JsonCollectionStore::new(dir.path());
        assert!(
            store
                .save_dated_copy(&blocked.join("collection-dated.json"), &dated(None))
                .is_err()
        );
        assert!(
            store
                .save_trophies_copy(&blocked.join("collection-trophies.json"), &[trophy(0)])
                .is_err()
        );
    }

    #[tag(unit)]
    #[test]
    fn each_mode_keeps_its_global_dated_collection_and_trophies_apart() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonCollectionStore::new(dir.path());
        let hardcore = GameMode::new(Warlock, true);
        store
            .save(WARLOCK, &Collection::start(at(1)))
            .expect("written");
        store.save_dated(WARLOCK, &dated(None)).expect("written");
        store.add_trophy(WARLOCK, &trophy(0)).expect("added");
        store
            .save_dated(hardcore, &dated(Some(at(9))))
            .expect("written");
        assert_eq!(
            files(&dir),
            [
                "rotw-dated.json",
                "rotw-hardcore-dated.json",
                "rotw-trophies.json",
                "rotw.json"
            ]
        );
        assert_eq!(
            store.load(WARLOCK),
            LoadedCollection::Started(Collection::start(at(1)))
        );
        assert_eq!(
            store.load_dated(WARLOCK),
            LoadedDatedCollection::Kept(dated(None))
        );
        assert_eq!(store.trophies(hardcore), Ok(vec![]));
        assert!(store.delete_dated(hardcore).expect("deleted"));
        assert_eq!(
            store.load_dated(WARLOCK),
            LoadedDatedCollection::Kept(dated(None))
        );
    }
}
