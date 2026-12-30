//! The files of the move buffer (`MoveBufferStore` port): one file per game mode in the data
//! folder, `move-buffer-<kind>.json`, `-hardcore` before `.json` for hardcore (`<kind>` being
//! `expansion` or `rotw`), each `{"version":1,"references":[…]}`, each reference
//! written as its folder, its file, its list (`character`, `mercenary`, or `stashTab` and its
//! `tab`), the `start` and `end` of its bytes, its identifier (`null` without one), its hash
//! (16 lower case hexadecimal digits) and the name of its item.
//!
//! Older files in the same format are read while a mode has no file of its own, and replaced
//! by its first write: `move-buffer-warlock.json` and `move-buffer-warlock-hardcore.json`, the
//! buffers of Reign of the Warlock written under the old key of the kind (`warlock`), then
//! `move-buffer.json`, the single buffer from before the game modes, that of Reign of the
//! Warlock softcore.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use d2r_app::item_move::buffer_store::MoveBufferStore;
use d2r_core::game_mode::GameMode;
use d2r_core::move_buffer::{ItemList, ItemPlace, ItemReference, SaveFile};
use d2r_game_data::game_kind::GameKind;
use serde::de::{self, Deserializer, Visitor};
use serde::{Deserialize, Serialize, Serializer};

use crate::versioned_json::{load, save};

/// File of the single buffer from before the game modes, in the data folder.
const LEGACY_FILE: &str = "move-buffer.json";

/// Old key of Reign of the Warlock in the names of the files, replaced by [`GameKind::key`].
const OLD_WARLOCK_KEY: &str = "warlock";

/// The move buffers of a data folder, one per game mode.
#[derive(Clone, Debug)]
pub struct JsonMoveBufferStore {
    data_dir: PathBuf,
}

impl JsonMoveBufferStore {
    /// The move buffers of the data folder `data_dir` (`JsonSettingsStore::data_dir`).
    pub fn new(data_dir: &Path) -> Self {
        JsonMoveBufferStore {
            data_dir: data_dir.to_owned(),
        }
    }

    /// The file of the buffer of `mode`.
    fn file(&self, mode: GameMode) -> PathBuf {
        self.file_of_key(mode.game_kind.key(), mode)
    }

    /// The file of the buffer of `mode` named after the key `key` of its kind.
    fn file_of_key(&self, key: &str, mode: GameMode) -> PathBuf {
        let hardcore = if mode.hardcore { "-hardcore" } else { "" };
        self.data_dir
            .join(format!("move-buffer-{key}{hardcore}.json"))
    }

    /// The older files that hold the buffer of `mode` while it has no file of its own, in the
    /// order they are read: for Reign of the Warlock, its file under the old key of the kind,
    /// then, softcore only, the file from before the game modes.
    fn old_files(&self, mode: GameMode) -> Vec<PathBuf> {
        let mut files = Vec::new();
        if mode.game_kind == GameKind::Warlock {
            files.push(self.file_of_key(OLD_WARLOCK_KEY, mode));
        }
        if mode == GameMode::default() {
            files.push(self.data_dir.join(LEGACY_FILE));
        }
        files
    }
}

impl MoveBufferStore for JsonMoveBufferStore {
    fn load(&self, mode: GameMode) -> Result<Option<Vec<ItemReference>>, String> {
        let file = self.file(mode);
        let file = std::iter::once(file.clone())
            .chain(self.old_files(mode))
            .find(|candidate| candidate.is_file())
            .unwrap_or(file);
        let content: Option<Content> = load(&file)?;
        Ok(content.map(|content| {
            content
                .references
                .into_iter()
                .map(ItemReference::from)
                .collect()
        }))
    }

    fn save(&self, mode: GameMode, references: &[ItemReference]) -> io::Result<()> {
        let content = Content {
            references: references.iter().map(StoredReference::from).collect(),
        };
        let file = self.file(mode);
        save(&file, &content)?;
        for old in self.old_files(mode) {
            remove_replaced(&old, &file);
        }
        Ok(())
    }
}

/// Removes the old file `old` of a buffer, replaced by the file `file` just written, and logs
/// it; nothing when there is no such file. An old file that cannot be removed is no longer
/// read (the file of the mode is read first): logged as a warning.
fn remove_replaced(old: &Path, file: &Path) {
    let name = |path: &Path| {
        path.file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    match fs::remove_file(old) {
        Ok(()) => tracing::info!(
            "The old move buffer {} is replaced by {}",
            name(old),
            name(file)
        ),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => tracing::warn!(
            "The old move buffer {} cannot be removed: {error}",
            name(old)
        ),
    }
}

/// The content of the file, without its version.
#[derive(Serialize, Deserialize)]
struct Content {
    references: Vec<StoredReference>,
}

/// A reference, as written in the file.
#[derive(Serialize, Deserialize)]
struct StoredReference {
    folder: String,
    file: String,
    #[serde(flatten)]
    list: StoredList,
    start: usize,
    end: usize,
    identifier: Option<u32>,
    hash: Hash,
    name: String,
}

/// The list of a reference: `"list"`, and `"tab"` for a tab of a shared stash.
#[derive(Serialize, Deserialize)]
#[serde(tag = "list", content = "tab", rename_all = "camelCase")]
enum StoredList {
    Character,
    Mercenary,
    StashTab(usize),
}

/// A hash, written as 16 lower case hexadecimal digits.
struct Hash(u64);

impl Serialize for Hash {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&format!("{:016x}", self.0))
    }
}

impl<'de> Deserialize<'de> for Hash {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_str(HashVisitor)
    }
}

/// Reads a [`Hash`] from its 16 hexadecimal digits.
struct HashVisitor;

impl Visitor<'_> for HashVisitor {
    type Value = Hash;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a hash of 16 hexadecimal digits")
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<Hash, E> {
        let digits = text.len() == 16 && text.bytes().all(|byte| byte.is_ascii_hexdigit());
        digits
            .then(|| u64::from_str_radix(text, 16).ok())
            .flatten()
            .map(Hash)
            .ok_or_else(|| E::invalid_value(de::Unexpected::Str(text), &self))
    }
}

impl From<&ItemReference> for StoredReference {
    fn from(reference: &ItemReference) -> Self {
        StoredReference {
            folder: reference.file.folder.clone(),
            file: reference.file.name.clone(),
            list: match reference.place.list {
                ItemList::Character => StoredList::Character,
                ItemList::Mercenary => StoredList::Mercenary,
                ItemList::StashTab(tab) => StoredList::StashTab(tab),
            },
            start: reference.place.byte_range.start,
            end: reference.place.byte_range.end,
            identifier: reference.identifier,
            hash: Hash(reference.hash),
            name: reference.name.clone(),
        }
    }
}

impl From<StoredReference> for ItemReference {
    fn from(stored: StoredReference) -> Self {
        ItemReference {
            file: SaveFile {
                folder: stored.folder,
                name: stored.file,
            },
            place: ItemPlace {
                list: match stored.list {
                    StoredList::Character => ItemList::Character,
                    StoredList::Mercenary => ItemList::Mercenary,
                    StoredList::StashTab(tab) => ItemList::StashTab(tab),
                },
                byte_range: stored.start..stored.end,
            },
            identifier: stored.identifier,
            hash: stored.hash.0,
            name: stored.name,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs::{self, OpenOptions};
    use std::os::windows::fs::OpenOptionsExt;
    use std::path::PathBuf;

    use d2r_app::item_move::buffer_store::MoveBufferStore;
    use d2r_app::testing::log_capture::captured;
    use d2r_core::game_mode::GameMode;
    use d2r_core::move_buffer::{ItemList, ItemPlace, ItemReference, SaveFile};
    use d2r_game_data::game_kind::GameKind;
    use d2r_test_tag::tag;
    use tempfile::TempDir;
    use tracing::Level;

    use super::JsonMoveBufferStore;

    fn reference(
        folder: &str,
        name: &str,
        list: ItemList,
        identifier: Option<u32>,
        hash: u64,
        item: &str,
    ) -> ItemReference {
        ItemReference {
            file: SaveFile {
                folder: folder.to_owned(),
                name: name.to_owned(),
            },
            place: ItemPlace {
                list,
                byte_range: 765..812,
            },
            identifier,
            hash,
            name: item.to_owned(),
        }
    }

    /// One reference of each list: with an identifier, with the largest hash, without an
    /// identifier.
    fn references() -> Vec<ItemReference> {
        vec![
            reference(
                "",
                "Lydia.d2s",
                ItemList::Character,
                Some(4_294_967_295),
                0x0123_4567_89ab_cdef,
                "Venom Grip",
            ),
            reference(
                "Archive",
                "Eikar.d2s",
                ItemList::Mercenary,
                Some(7),
                u64::MAX,
                "Andariel's Visage",
            ),
            reference(
                "Mules à part",
                "Shared.d2i",
                ItemList::StashTab(2),
                None,
                0x0a,
                "Rune Ist",
            ),
        ]
    }

    const WRITTEN: &str = concat!(
        r#"{"version":1,"references":["#,
        r#"{"folder":"","file":"Lydia.d2s","list":"character","start":765,"end":812,"#,
        r#""identifier":4294967295,"hash":"0123456789abcdef","name":"Venom Grip"},"#,
        r#"{"folder":"Archive","file":"Eikar.d2s","list":"mercenary","start":765,"end":812,"#,
        r#""identifier":7,"hash":"ffffffffffffffff","name":"Andariel's Visage"},"#,
        r#"{"folder":"Mules à part","file":"Shared.d2i","list":"stashTab","tab":2,"#,
        r#""start":765,"end":812,"identifier":null,"hash":"000000000000000a","name":"Rune Ist"}"#,
        r#"]}"#
    );

    /// Reign of the Warlock, softcore: the mode of the buffer of the tests.
    const WARLOCK: GameMode = GameMode::new(GameKind::Warlock, false);

    /// The file of the buffer of Reign of the Warlock softcore.
    fn file(dir: &TempDir) -> PathBuf {
        dir.path().join("move-buffer-rotw.json")
    }

    /// The file of the buffer from before the game modes.
    fn legacy(dir: &TempDir) -> PathBuf {
        dir.path().join("move-buffer.json")
    }

    /// The names of the files of `dir`, sorted.
    fn names(dir: &TempDir) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir.path())
            .expect("listed")
            .map(|entry| {
                entry
                    .expect("entry")
                    .file_name()
                    .into_string()
                    .expect("a name")
            })
            .collect();
        names.sort();
        names
    }

    #[tag(unit)]
    #[test]
    fn an_absent_file_is_no_buffer() {
        let dir = TempDir::new().expect("temporary folder");
        assert_eq!(JsonMoveBufferStore::new(dir.path()).load(WARLOCK), Ok(None));
    }

    #[tag(unit)]
    #[test]
    fn the_references_are_written_with_the_version_first_and_read_back() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonMoveBufferStore::new(dir.path());
        store.save(WARLOCK, &references()).expect("written");
        assert_eq!(fs::read_to_string(file(&dir)).expect("read"), WRITTEN);
        assert_eq!(store.load(WARLOCK), Ok(Some(references())));
        assert_eq!(names(&dir), ["move-buffer-rotw.json"]);
    }

    #[tag(unit)]
    #[test]
    fn each_mode_has_its_own_file_written_without_touching_the_others() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonMoveBufferStore::new(dir.path());
        for (index, mode) in GameMode::ALL.into_iter().enumerate() {
            store
                .save(mode, &references()[..index % 4])
                .expect("written");
        }
        assert_eq!(
            names(&dir),
            [
                "move-buffer-expansion-hardcore.json",
                "move-buffer-expansion.json",
                "move-buffer-rotw-hardcore.json",
                "move-buffer-rotw.json",
            ]
        );
        for (index, mode) in GameMode::ALL.into_iter().enumerate() {
            let expected = references()[..index % 4].to_vec();
            assert_eq!(store.load(mode), Ok(Some(expected)), "{mode}");
        }
        let hardcore = GameMode::new(GameKind::Expansion, true);
        store.save(hardcore, &[]).expect("written");
        assert_eq!(store.load(hardcore), Ok(Some(Vec::new())));
        let warlock_hardcore = GameMode::new(GameKind::Warlock, true);
        assert_eq!(
            store.load(warlock_hardcore),
            Ok(Some(references()[..1].to_vec()))
        );
        let softcore = GameMode::new(GameKind::Expansion, false);
        assert_eq!(store.load(softcore), Ok(Some(references()[..2].to_vec())));
    }

    #[tag(unit)]
    #[test]
    fn the_buffer_from_before_the_modes_is_that_of_reign_of_the_warlock_softcore() {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(legacy(&dir), WRITTEN).expect("written");
        let store = JsonMoveBufferStore::new(dir.path());
        assert_eq!(store.load(WARLOCK), Ok(Some(references())));
        for mode in GameMode::ALL.into_iter().filter(|mode| *mode != WARLOCK) {
            assert_eq!(store.load(mode), Ok(None), "{mode}");
            store.save(mode, &[]).expect("written");
        }
        // the writes of the other modes leave it in place
        assert_eq!(store.load(WARLOCK), Ok(Some(references())));
        assert!(legacy(&dir).is_file());
    }

    #[tag(unit)]
    #[test]
    fn the_buffer_from_before_the_modes_is_replaced_by_the_first_write_of_its_mode() {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(legacy(&dir), WRITTEN).expect("written");
        let store = JsonMoveBufferStore::new(dir.path());
        store.save(WARLOCK, &references()[..1]).expect("written");
        assert_eq!(names(&dir), ["move-buffer-rotw.json"]);
        assert_eq!(store.load(WARLOCK), Ok(Some(references()[..1].to_vec())));
    }

    #[tag(unit)]
    #[test]
    fn the_file_of_the_mode_is_read_rather_than_the_buffer_from_before_the_modes() {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(legacy(&dir), WRITTEN).expect("written");
        fs::write(file(&dir), r#"{"version":1,"references":[]}"#).expect("written");
        let store = JsonMoveBufferStore::new(dir.path());
        assert_eq!(store.load(WARLOCK), Ok(Some(Vec::new())));
    }

    #[tag(unit)]
    #[test]
    fn a_failed_write_keeps_the_buffer_from_before_the_modes() {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(legacy(&dir), WRITTEN).expect("written");
        fs::create_dir_all(file(&dir)).expect("a folder in the way");
        let store = JsonMoveBufferStore::new(dir.path());
        assert!(store.save(WARLOCK, &[]).is_err());
        assert_eq!(fs::read_to_string(legacy(&dir)).expect("read"), WRITTEN);
    }

    /// Reign of the Warlock, hardcore.
    const WARLOCK_HARDCORE: GameMode = GameMode::new(GameKind::Warlock, true);

    /// The file of the buffer of Reign of the Warlock written under its old key, `warlock`,
    /// hardcore or not.
    fn old_key(dir: &TempDir, hardcore: bool) -> PathBuf {
        let suffix = if hardcore { "-hardcore" } else { "" };
        dir.path().join(format!("move-buffer-warlock{suffix}.json"))
    }

    #[tag(unit)]
    #[test]
    fn the_buffer_written_under_the_old_key_of_reign_of_the_warlock_is_read_before_any_other() {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(legacy(&dir), r#"{"version":1,"references":[]}"#).expect("written");
        fs::write(old_key(&dir, false), WRITTEN).expect("written");
        fs::write(old_key(&dir, true), WRITTEN).expect("written");
        let store = JsonMoveBufferStore::new(dir.path());
        assert_eq!(store.load(WARLOCK), Ok(Some(references())));
        assert_eq!(store.load(WARLOCK_HARDCORE), Ok(Some(references())));
        let expansion = GameMode::new(GameKind::Expansion, true);
        assert_eq!(store.load(expansion), Ok(None));
        // the file under the current key comes first
        fs::write(file(&dir), r#"{"version":1,"references":[]}"#).expect("written");
        assert_eq!(store.load(WARLOCK), Ok(Some(Vec::new())));
    }

    #[tag(unit)]
    #[test]
    fn the_first_write_of_reign_of_the_warlock_replaces_its_old_files_and_logs_it() {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(legacy(&dir), WRITTEN).expect("written");
        fs::write(old_key(&dir, false), WRITTEN).expect("written");
        fs::write(old_key(&dir, true), WRITTEN).expect("written");
        let store = JsonMoveBufferStore::new(dir.path());
        let (written, logs) = captured(|| store.save(WARLOCK_HARDCORE, &[]));
        written.expect("written");
        assert_eq!(
            logs,
            [(
                Level::INFO,
                "The old move buffer move-buffer-warlock-hardcore.json is replaced by \
                 move-buffer-rotw-hardcore.json"
                    .to_owned()
            )]
        );
        let (written, logs) = captured(|| store.save(WARLOCK, &references()[..1]));
        written.expect("written");
        assert_eq!(
            logs,
            [
                (
                    Level::INFO,
                    "The old move buffer move-buffer-warlock.json is replaced by \
                     move-buffer-rotw.json"
                        .to_owned()
                ),
                (
                    Level::INFO,
                    "The old move buffer move-buffer.json is replaced by move-buffer-rotw.json"
                        .to_owned()
                )
            ]
        );
        assert_eq!(
            names(&dir),
            ["move-buffer-rotw-hardcore.json", "move-buffer-rotw.json"]
        );
        assert_eq!(store.load(WARLOCK), Ok(Some(references()[..1].to_vec())));
        // nothing is left to replace
        let (_, logs) = captured(|| store.save(WARLOCK, &[]));
        assert_eq!(logs, []);
    }

    #[tag(unit)]
    #[test]
    fn a_failed_write_keeps_the_buffer_written_under_the_old_key() {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(old_key(&dir, true), WRITTEN).expect("written");
        fs::create_dir_all(dir.path().join("move-buffer-rotw-hardcore.json"))
            .expect("a folder in the way");
        let store = JsonMoveBufferStore::new(dir.path());
        assert!(store.save(WARLOCK_HARDCORE, &[]).is_err());
        assert_eq!(
            fs::read_to_string(old_key(&dir, true)).expect("read"),
            WRITTEN
        );
    }

    #[tag(unit)]
    #[test]
    fn an_old_buffer_that_cannot_be_removed_is_logged_and_no_longer_read() {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(old_key(&dir, false), WRITTEN).expect("written");
        // opened without sharing: Windows refuses to remove it
        let held = OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(old_key(&dir, false))
            .expect("held");
        let store = JsonMoveBufferStore::new(dir.path());
        let (written, logs) = captured(|| store.save(WARLOCK, &[]));
        drop(held);
        written.expect("written");
        assert_eq!(logs.len(), 1);
        assert_eq!(logs[0].0, Level::WARN);
        assert!(
            logs[0]
                .1
                .starts_with("The old move buffer move-buffer-warlock.json cannot be removed: "),
            "{}",
            logs[0].1
        );
        assert_eq!(store.load(WARLOCK), Ok(Some(Vec::new())));
    }

    #[tag(unit)]
    #[test]
    fn an_unreadable_buffer_from_before_the_modes_says_so_with_its_path() {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(legacy(&dir), "[1]").expect("written");
        let store = JsonMoveBufferStore::new(dir.path());
        assert_eq!(
            store.load(WARLOCK),
            Err(format!("{}: not a JSON object", legacy(&dir).display()))
        );
    }

    #[tag(unit)]
    #[test]
    fn an_empty_buffer_replaces_the_file() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonMoveBufferStore::new(dir.path());
        store.save(WARLOCK, &references()).expect("written");
        store.save(WARLOCK, &[]).expect("written");
        assert_eq!(
            fs::read_to_string(file(&dir)).expect("read"),
            r#"{"version":1,"references":[]}"#
        );
        assert_eq!(store.load(WARLOCK), Ok(Some(Vec::new())));
    }

    #[tag(unit)]
    #[test]
    fn the_data_folder_is_created_when_absent() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonMoveBufferStore::new(&dir.path().join("data"));
        store.save(WARLOCK, &references()).expect("written");
        assert_eq!(store.load(WARLOCK), Ok(Some(references())));
    }

    /// The reason why a buffer holding `content` cannot be read, without its path.
    fn unreadable(content: &[u8]) -> String {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(file(&dir), content).expect("written");
        let reason = JsonMoveBufferStore::new(dir.path())
            .load(WARLOCK)
            .expect_err("unreadable");
        let prefix = format!("{}: ", file(&dir).display());
        assert!(reason.starts_with(&prefix), "{reason}");
        reason[prefix.len()..].to_owned()
    }

    /// A buffer of one reference written as `reference`.
    fn with_reference(reference: &str) -> Vec<u8> {
        format!(r#"{{"version":1,"references":[{reference}]}}"#).into_bytes()
    }

    #[tag(unit)]
    #[test]
    fn a_file_that_is_not_a_buffer_of_version_1_cannot_be_read() {
        assert!(unreadable(b"{\"version\":1,").contains("EOF"));
        assert!(unreadable(&[0xff, 0xfe]).contains("UTF-8"));
        assert_eq!(unreadable(b"[1]"), "not a JSON object");
        assert_eq!(
            unreadable(b"{\"references\":[]}"),
            "unsupported version null"
        );
        assert_eq!(
            unreadable(b"{\"version\":2,\"references\":[]}"),
            "unsupported version 2"
        );
        assert!(unreadable(b"{\"version\":1,\"references\":7}").contains("invalid type"));
    }

    #[tag(unit)]
    #[test]
    fn a_reference_with_an_unknown_list_or_a_stash_tab_without_tab_cannot_be_read() {
        let golem = with_reference(
            r#"{"folder":"","file":"Lydia.d2s","list":"golem","start":1,"end":2,"identifier":null,"hash":"0000000000000000","name":"x"}"#,
        );
        assert!(unreadable(&golem).contains("golem"));
        let no_tab = with_reference(
            r#"{"folder":"","file":"Shared.d2i","list":"stashTab","start":1,"end":2,"identifier":null,"hash":"0000000000000000","name":"x"}"#,
        );
        assert!(unreadable(&no_tab).contains("tab"));
    }

    #[tag(unit)]
    #[test]
    fn a_hash_that_is_not_16_hexadecimal_digits_cannot_be_read() {
        for hash in [
            "zz",
            "000000000000000g",
            "00000000000000001",
            "000000000000000",
            "+00000000000000f",
        ] {
            let content = with_reference(&format!(
                r#"{{"folder":"","file":"Lydia.d2s","list":"character","start":1,"end":2,"identifier":null,"hash":"{hash}","name":"x"}}"#
            ));
            assert!(unreadable(&content).contains("hash"), "{hash}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_folder_that_cannot_be_created_fails_the_write() {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(dir.path().join("data"), "").expect("a file in the way");
        let store = JsonMoveBufferStore::new(&dir.path().join("data"));
        assert!(store.save(WARLOCK, &references()).is_err());
    }

    #[tag(unit)]
    #[test]
    fn a_file_that_cannot_be_replaced_fails_the_write_without_leaving_a_temporary_one() {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(file(&dir)).expect("a folder in the way");
        let store = JsonMoveBufferStore::new(dir.path());
        assert!(store.save(WARLOCK, &references()).is_err());
        assert!(!dir.path().join("move-buffer-rotw.json.tmp").exists());
        assert!(file(&dir).is_dir());
    }
}
