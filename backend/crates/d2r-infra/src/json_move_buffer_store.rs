//! The file of the move buffer (`MoveBufferStore` port): `move-buffer.json` of the data
//! folder, `{"version":1,"references":[…]}`, each reference written as its folder, its file,
//! its list (`character`, `mercenary`, or `stashTab` and its `tab`), the `start` and `end` of
//! its bytes, its identifier (`null` without one), its hash (16 lower case hexadecimal digits)
//! and the name of its item.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use d2r_app::item_move::buffer_store::MoveBufferStore;
use d2r_core::move_buffer::{ItemList, ItemPlace, ItemReference, SaveFile};
use serde::de::{self, Deserializer, Visitor};
use serde::{Deserialize, Serialize, Serializer};

use crate::versioned_json::{load, save};

/// File of the move buffer, in the data folder.
const FILE: &str = "move-buffer.json";

/// The move buffer of a data folder.
#[derive(Clone, Debug)]
pub struct JsonMoveBufferStore {
    file: PathBuf,
}

impl JsonMoveBufferStore {
    /// The move buffer of the data folder `data_dir` (`JsonSettingsStore::data_dir`).
    pub fn new(data_dir: &Path) -> Self {
        JsonMoveBufferStore {
            file: data_dir.join(FILE),
        }
    }
}

impl MoveBufferStore for JsonMoveBufferStore {
    fn load(&self) -> Result<Option<Vec<ItemReference>>, String> {
        let content: Option<Content> = load(&self.file)?;
        Ok(content.map(|content| {
            content
                .references
                .into_iter()
                .map(ItemReference::from)
                .collect()
        }))
    }

    fn save(&self, references: &[ItemReference]) -> io::Result<()> {
        let content = Content {
            references: references.iter().map(StoredReference::from).collect(),
        };
        save(&self.file, &content)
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

    fn file(dir: &TempDir) -> PathBuf {
        dir.path().join("move-buffer.json")
    }

    #[test]
    fn an_absent_file_is_no_buffer() {
        let dir = TempDir::new().expect("temporary folder");
        assert_eq!(JsonMoveBufferStore::new(dir.path()).load(), Ok(None));
    }

    #[test]
    fn the_references_are_written_with_the_version_first_and_read_back() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonMoveBufferStore::new(dir.path());
        store.save(&references()).expect("written");
        assert_eq!(fs::read_to_string(file(&dir)).expect("read"), WRITTEN);
        assert_eq!(store.load(), Ok(Some(references())));
        let names: Vec<_> = fs::read_dir(dir.path())
            .expect("listed")
            .map(|entry| entry.expect("entry").file_name())
            .collect();
        assert_eq!(names, ["move-buffer.json"]);
    }

    #[test]
    fn an_empty_buffer_replaces_the_file() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonMoveBufferStore::new(dir.path());
        store.save(&references()).expect("written");
        store.save(&[]).expect("written");
        assert_eq!(
            fs::read_to_string(file(&dir)).expect("read"),
            r#"{"version":1,"references":[]}"#
        );
        assert_eq!(store.load(), Ok(Some(Vec::new())));
    }

    #[test]
    fn the_data_folder_is_created_when_absent() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonMoveBufferStore::new(&dir.path().join("data"));
        store.save(&references()).expect("written");
        assert_eq!(store.load(), Ok(Some(references())));
    }

    /// The reason why a buffer holding `content` cannot be read, without its path.
    fn unreadable(content: &[u8]) -> String {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(file(&dir), content).expect("written");
        let reason = JsonMoveBufferStore::new(dir.path())
            .load()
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
        assert!(store.save(&references()).is_err());
    }

    #[test]
    fn a_file_that_cannot_be_replaced_fails_the_write_without_leaving_a_temporary_one() {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(file(&dir)).expect("a folder in the way");
        let store = JsonMoveBufferStore::new(dir.path());
        assert!(store.save(&references()).is_err());
        assert!(!dir.path().join("move-buffer.json.tmp").exists());
        assert!(file(&dir).is_dir());
    }
}
