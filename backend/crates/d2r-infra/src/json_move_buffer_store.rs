//! The files of the move buffer (`MoveBufferStore` port): one file per game mode in the data
//! folder, `move-buffer-<kind>.json`, `-hardcore` before `.json` for hardcore (`<kind>` being
//! `classic`, `expansion` or `warlock`), each `{"version":1,"references":[…]}`, each reference
//! written as its folder, its file, its list (`character`, `mercenary`, or `stashTab` and its
//! `tab`), the `start` and `end` of its bytes, its identifier (`null` without one), its hash
//! (16 lower case hexadecimal digits) and the name of its item.
//!
//! `move-buffer.json`, the single buffer from before the game modes, in the same format, is
//! read as the buffer of Reign of the Warlock softcore while that mode has no file of its own;
//! the first write of that mode replaces it.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use d2r_app::item_move::buffer_store::MoveBufferStore;
use d2r_core::game_mode::GameMode;
use d2r_core::move_buffer::{ItemList, ItemPlace, ItemReference, SaveFile};
use serde::de::{self, Deserializer, Visitor};
use serde::{Deserialize, Serialize, Serializer};

use crate::versioned_json::{load, save};

/// File of the single buffer from before the game modes, in the data folder.
const LEGACY_FILE: &str = "move-buffer.json";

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
        let hardcore = if mode.hardcore { "-hardcore" } else { "" };
        self.data_dir.join(format!(
            "move-buffer-{}{hardcore}.json",
            mode.game_kind.key()
        ))
    }

    /// The file from before the game modes, when it holds the buffer of `mode`: Reign of the
    /// Warlock softcore.
    fn legacy_file(&self, mode: GameMode) -> Option<PathBuf> {
        (mode == GameMode::default()).then(|| self.data_dir.join(LEGACY_FILE))
    }
}

impl MoveBufferStore for JsonMoveBufferStore {
    fn load(&self, mode: GameMode) -> Result<Option<Vec<ItemReference>>, String> {
        let file = self.file(mode);
        let file = match self.legacy_file(mode) {
            Some(legacy) if !file.is_file() => legacy,
            _ => file,
        };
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
        save(&self.file(mode), &content)?;
        if let Some(legacy) = self.legacy_file(mode) {
            // replaced by the file just written, which is read first: an old file that
            // cannot be removed is no longer read
            let _ = fs::remove_file(legacy);
        }
        Ok(())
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
    use std::fs;
    use std::path::PathBuf;

    use d2r_app::item_move::buffer_store::MoveBufferStore;
    use d2r_core::game_mode::{GameKind, GameMode};
    use d2r_core::move_buffer::{ItemList, ItemPlace, ItemReference, SaveFile};
    use tempfile::TempDir;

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
        dir.path().join("move-buffer-warlock.json")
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

    #[test]
    fn an_absent_file_is_no_buffer() {
        let dir = TempDir::new().expect("temporary folder");
        assert_eq!(JsonMoveBufferStore::new(dir.path()).load(WARLOCK), Ok(None));
    }

    #[test]
    fn the_references_are_written_with_the_version_first_and_read_back() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonMoveBufferStore::new(dir.path());
        store.save(WARLOCK, &references()).expect("written");
        assert_eq!(fs::read_to_string(file(&dir)).expect("read"), WRITTEN);
        assert_eq!(store.load(WARLOCK), Ok(Some(references())));
        assert_eq!(names(&dir), ["move-buffer-warlock.json"]);
    }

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
                "move-buffer-classic-hardcore.json",
                "move-buffer-classic.json",
                "move-buffer-expansion-hardcore.json",
                "move-buffer-expansion.json",
                "move-buffer-warlock-hardcore.json",
                "move-buffer-warlock.json",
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

    #[test]
    fn the_buffer_from_before_the_modes_is_replaced_by_the_first_write_of_its_mode() {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(legacy(&dir), WRITTEN).expect("written");
        let store = JsonMoveBufferStore::new(dir.path());
        store.save(WARLOCK, &references()[..1]).expect("written");
        assert_eq!(names(&dir), ["move-buffer-warlock.json"]);
        assert_eq!(store.load(WARLOCK), Ok(Some(references()[..1].to_vec())));
    }

    #[test]
    fn the_file_of_the_mode_is_read_rather_than_the_buffer_from_before_the_modes() {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(legacy(&dir), WRITTEN).expect("written");
        fs::write(file(&dir), r#"{"version":1,"references":[]}"#).expect("written");
        let store = JsonMoveBufferStore::new(dir.path());
        assert_eq!(store.load(WARLOCK), Ok(Some(Vec::new())));
    }

    #[test]
    fn a_failed_write_keeps_the_buffer_from_before_the_modes() {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(legacy(&dir), WRITTEN).expect("written");
        fs::create_dir_all(file(&dir)).expect("a folder in the way");
        let store = JsonMoveBufferStore::new(dir.path());
        assert!(store.save(WARLOCK, &[]).is_err());
        assert_eq!(fs::read_to_string(legacy(&dir)).expect("read"), WRITTEN);
    }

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

    #[test]
    fn a_folder_that_cannot_be_created_fails_the_write() {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(dir.path().join("data"), "").expect("a file in the way");
        let store = JsonMoveBufferStore::new(&dir.path().join("data"));
        assert!(store.save(WARLOCK, &references()).is_err());
    }

    #[test]
    fn a_file_that_cannot_be_replaced_fails_the_write_without_leaving_a_temporary_one() {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(file(&dir)).expect("a folder in the way");
        let store = JsonMoveBufferStore::new(dir.path());
        assert!(store.save(WARLOCK, &references()).is_err());
        assert!(!dir.path().join("move-buffer-warlock.json.tmp").exists());
        assert!(file(&dir).is_dir());
    }
}
