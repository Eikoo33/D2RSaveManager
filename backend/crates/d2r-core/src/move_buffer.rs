//! Buffer of the item move: references to items that stay in their save until they are
//! dropped, and how a reference finds its item again in the saves read since.
//!
//! A reference records the file, the list and the bytes of its item, its unique identifier
//! when it has one, a hash of its bytes (FNV-1a 64 bits, the bits of its position left out,
//! so that an item moved by the game keeps its hash) and its name, for the messages.
//!
//! Rules of the resolution, the candidate files being searched in the order given (the file
//! of the reference, then the file of the same name of the other folders):
//! - an item with an identifier is the first top-level item, of any list, that has this
//!   identifier: found if its hash is unchanged, modified otherwise; the first candidate
//!   file that holds the identifier decides;
//! - an item without an identifier is an item with the same hash in the same list
//!   (identical items are interchangeable): the one at the recorded bytes if it is there,
//!   otherwise the first one of the list; it is never "modified", only found or missing;
//! - socketed items are part of their item and are never searched on their own.

use std::ops::Range;

use d2r_save::character::Character;
use d2r_save::item::Item;
use d2r_save::stash::StashTab;

/// A save file, by its folder and its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveFile {
    /// Archive folder, empty for the root of the saves folder.
    pub folder: String,
    /// File name (`Lydia.d2s`).
    pub name: String,
}

/// An item list of a save.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemList {
    /// Items of the character (equipment, inventory, personal stash, cube, belt).
    Character,
    /// Items of the mercenary.
    Mercenary,
    /// Items of a tab of a shared stash, by its position in the file (`StashTab::index`).
    StashTab(usize),
}

/// Where an item lies in its file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemPlace {
    /// Its list.
    pub list: ItemList,
    /// Its bytes, socketed items included (`Item::byte_range`).
    pub byte_range: Range<usize>,
}

/// Reference to an item put in the buffer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemReference {
    /// File of the item.
    pub file: SaveFile,
    /// Where the item lay in its file.
    pub place: ItemPlace,
    /// Unique identifier of the item, none for a compact item.
    pub identifier: Option<u32>,
    /// Hash of its bytes ([`content_hash`]).
    pub hash: u64,
    /// Name of the item, for the messages.
    pub name: String,
}

impl ItemReference {
    /// Reference to the top-level `item` of the list `list` of `file`, read from `bytes`
    /// (the whole file), named `name`.
    pub fn new(
        file: SaveFile,
        list: ItemList,
        item: &Item,
        bytes: &[u8],
        name: String,
    ) -> ItemReference {
        let byte_range = item.byte_range.clone();
        ItemReference {
            file,
            hash: content_hash(&bytes[byte_range.clone()]),
            place: ItemPlace { list, byte_range },
            identifier: item.identifier,
            name,
        }
    }
}

/// Items read from a save file.
#[derive(Clone, Copy, Debug)]
pub enum SaveItems<'a> {
    /// A character (`.d2s`): its list and that of its mercenary.
    Character(&'a Character),
    /// A shared stash (`.d2i`): the list of each tab.
    Stash(&'a [StashTab]),
}

/// A file where a reference is looked for: its bytes and what was read from them.
#[derive(Clone, Copy, Debug)]
pub struct Candidate<'a> {
    /// The file.
    pub file: &'a SaveFile,
    /// Its whole content.
    pub bytes: &'a [u8],
    /// Its items.
    pub items: SaveItems<'a>,
}

/// What became of the item of a reference.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resolution {
    /// The item is there, unchanged.
    Found {
        /// Its file.
        file: SaveFile,
        /// Where it lies now.
        place: ItemPlace,
    },
    /// The item was found by its identifier, but its bytes changed.
    Modified {
        /// The file that holds it.
        file: SaveFile,
    },
    /// The item is in none of the candidate files.
    Missing,
}

/// Finds the item of `reference` in `candidates`, searched in their order (see the rules of
/// the module).
pub fn resolve(reference: &ItemReference, candidates: &[Candidate<'_>]) -> Resolution {
    candidates
        .iter()
        .find_map(|candidate| resolve_in(reference, candidate))
        .unwrap_or(Resolution::Missing)
}

/// What became of the item of `reference` in `candidate`, none if the file does not hold it.
fn resolve_in(reference: &ItemReference, candidate: &Candidate<'_>) -> Option<Resolution> {
    let lists = lists(candidate.items);
    let hash = |item: &Item| content_hash(&candidate.bytes[item.byte_range.clone()]);
    let found = |list, item: &Item| Resolution::Found {
        file: candidate.file.clone(),
        place: ItemPlace {
            list,
            byte_range: item.byte_range.clone(),
        },
    };
    match reference.identifier {
        Some(identifier) => {
            let (list, item) = lists
                .iter()
                .flat_map(|&(list, items)| items.iter().map(move |item| (list, item)))
                .find(|(_, item)| item.identifier == Some(identifier))?;
            Some(if hash(item) == reference.hash {
                found(list, item)
            } else {
                Resolution::Modified {
                    file: candidate.file.clone(),
                }
            })
        }
        None => {
            let list = reference.place.list;
            let (_, items) = lists.iter().find(|&&(other, _)| other == list)?;
            let mut identical = items.iter().filter(|item| hash(item) == reference.hash);
            let item = identical
                .clone()
                .find(|item| item.byte_range == reference.place.byte_range)
                .or_else(|| identical.next())?;
            Some(found(list, item))
        }
    }
}

/// The item lists of a save, in the order of the file.
fn lists(items: SaveItems<'_>) -> Vec<(ItemList, &[Item])> {
    match items {
        SaveItems::Character(character) => vec![
            (ItemList::Character, character.items.as_slice()),
            (ItemList::Mercenary, character.merc_items.as_slice()),
        ],
        SaveItems::Stash(tabs) => tabs
            .iter()
            .map(|tab| (ItemList::StashTab(tab.index), tab.items.as_slice()))
            .collect(),
    }
}

/// Hash of the bytes of an item (`Item::byte_range`, socketed items included): FNV-1a 64
/// bits, bits 35 to 52 (its mode and position) counted as zeros.
pub fn content_hash(item_bytes: &[u8]) -> u64 {
    let mut bytes = item_bytes.to_vec();
    for bit in POSITION_BITS {
        bytes[bit / 8] &= !(1 << (bit % 8));
    }
    fnv1a(&bytes)
}

/// Bits of the mode and the position of an item (see `d2r_save::item_position`).
const POSITION_BITS: Range<usize> = 35..53;
/// Offset basis of the 64-bit FNV-1a hash.
const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
/// Prime of the 64-bit FNV-1a hash.
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// FNV-1a hash, 64 bits.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(FNV_OFFSET_BASIS, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME)
    })
}

/// The reference designates an item the buffer already holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AlreadyInBuffer;

/// The references of the buffer, in the order they were added.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MoveBuffer {
    references: Vec<ItemReference>,
}

impl MoveBuffer {
    /// The references, in the order they were added.
    pub fn references(&self) -> &[ItemReference] {
        &self.references
    }

    /// Adds `reference`, refused if it designates the same item as a reference already
    /// there: the same identifier in a file of the same name (the folder may differ, since a
    /// reference is also searched in the other folders), or, without identifier, the same
    /// bytes of the same list of the same file.
    pub fn add(&mut self, reference: ItemReference) -> Result<(), AlreadyInBuffer> {
        if self
            .references
            .iter()
            .any(|present| same_item(present, &reference))
        {
            return Err(AlreadyInBuffer);
        }
        self.references.push(reference);
        Ok(())
    }
}

/// The two references designate the same item: the same identifier in files of the same
/// name, or, without identifier, the same place of the same file.
fn same_item(first: &ItemReference, second: &ItemReference) -> bool {
    match (first.identifier, second.identifier) {
        (Some(first_id), Some(second_id)) => {
            first_id == second_id && first.file.name == second.file.name
        }
        _ => first.file == second.file && first.place == second.place,
    }
}

#[cfg(test)]
mod tests {
    use d2r_save::character::Character;
    use d2r_save::item::Item;
    use d2r_save::stash::{StashTab, TabKind};
    use d2r_test_tag::tag;

    use super::{
        AlreadyInBuffer, Candidate, ItemList, ItemPlace, ItemReference, MoveBuffer, Resolution,
        SaveFile, SaveItems, content_hash, fnv1a, resolve,
    };

    /// Bytes of a test item: 8 bytes, all `byte`; the first one (outside the position) makes
    /// two items different.
    fn content(byte: u8) -> [u8; 8] {
        [byte; 8]
    }

    /// A list of test items, laid one after another at the end of `bytes`: each one is
    /// `(identifier, byte of its content)`.
    fn lay(bytes: &mut Vec<u8>, items: &[(Option<u32>, u8)]) -> Vec<Item> {
        items
            .iter()
            .map(|&(identifier, byte)| {
                let start = bytes.len();
                bytes.extend_from_slice(&content(byte));
                Item {
                    identifier,
                    byte_range: start..bytes.len(),
                    ..Item::new(0)
                }
            })
            .collect()
    }

    /// A character file read from test bytes: its list and that of its mercenary.
    struct CharacterFile {
        file: SaveFile,
        bytes: Vec<u8>,
        character: Character,
    }

    impl CharacterFile {
        fn new(
            folder: &str,
            own: &[(Option<u32>, u8)],
            mercenary: &[(Option<u32>, u8)],
        ) -> CharacterFile {
            let mut bytes = vec![0xEE; 4];
            let items = lay(&mut bytes, own);
            let merc_items = lay(&mut bytes, mercenary);
            CharacterFile {
                file: file(folder, "Hero.d2s"),
                bytes,
                character: Character {
                    items,
                    merc_items,
                    ..Character::default()
                },
            }
        }

        fn candidate(&self) -> Candidate<'_> {
            Candidate {
                file: &self.file,
                bytes: &self.bytes,
                items: SaveItems::Character(&self.character),
            }
        }

        /// The item `index` of the list `list`.
        fn item(&self, list: ItemList, index: usize) -> &Item {
            match list {
                ItemList::Character => &self.character.items[index],
                _ => &self.character.merc_items[index],
            }
        }

        /// Reference to the item `index` of the list `list`.
        fn reference(&self, list: ItemList, index: usize) -> ItemReference {
            ItemReference::new(
                self.file.clone(),
                list,
                self.item(list, index),
                &self.bytes,
                "Some item".to_owned(),
            )
        }

        /// Place of the item `index` of the list `list`.
        fn place(&self, list: ItemList, index: usize) -> ItemPlace {
            let item = self.item(list, index);
            ItemPlace {
                list,
                byte_range: item.byte_range.clone(),
            }
        }
    }

    fn file(folder: &str, name: &str) -> SaveFile {
        SaveFile {
            folder: folder.to_owned(),
            name: name.to_owned(),
        }
    }

    fn found(file: &SaveFile, place: ItemPlace) -> Resolution {
        Resolution::Found {
            file: file.clone(),
            place,
        }
    }

    // ------------------------------------------------------------------ hash

    #[tag(unit)]
    #[test]
    fn fnv1a_gives_the_published_64bit_values() {
        assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv1a(b"foobar"), 0x8594_4171_f739_67e8);
    }

    #[tag(unit)]
    #[test]
    fn the_hash_of_an_item_is_that_of_its_bytes_when_its_position_bits_are_zero() {
        // bits 35 to 52: bits 3 to 7 of byte 4, byte 5, bits 0 to 4 of byte 6
        let item = [1, 2, 3, 4, 0b0000_0111, 0, 0b1110_0000, 8, 9];
        assert_eq!(content_hash(&item), fnv1a(&item));
    }

    #[tag(unit)]
    #[test]
    fn the_hash_of_an_item_leaves_out_bits_35_to_52_only() {
        let item = [1, 2, 3, 4, 5, 6, 7, 8, 9];
        let flipped = |bit: usize| {
            let mut bytes = item;
            bytes[bit / 8] ^= 1 << (bit % 8);
            content_hash(&bytes)
        };
        for bit in 35..53 {
            assert_eq!(flipped(bit), content_hash(&item), "bit {bit}");
        }
        for bit in (0..35).chain(53..72) {
            assert_ne!(flipped(bit), content_hash(&item), "bit {bit}");
        }
    }

    // ------------------------------------------------------------------ reference

    #[tag(unit)]
    #[test]
    fn a_reference_keeps_the_file_the_place_the_identifier_the_hash_and_the_name() {
        let save = CharacterFile::new("Archive", &[(None, 1)], &[(Some(7), 2)]);
        let item = save.item(ItemList::Mercenary, 0);
        let reference = ItemReference::new(
            save.file.clone(),
            ItemList::Mercenary,
            item,
            &save.bytes,
            "Shako".to_owned(),
        );
        assert_eq!(
            reference,
            ItemReference {
                file: file("Archive", "Hero.d2s"),
                place: ItemPlace {
                    list: ItemList::Mercenary,
                    byte_range: 12..20,
                },
                identifier: Some(7),
                hash: content_hash(&content(2)),
                name: "Shako".to_owned(),
            }
        );
    }

    // ------------------------------------------------------------------ with an identifier

    #[tag(unit)]
    #[test]
    fn an_item_with_an_identifier_unchanged_in_its_place_is_found_there() {
        let save = CharacterFile::new("", &[(Some(1), 1), (Some(2), 2)], &[]);
        let reference = save.reference(ItemList::Character, 1);
        assert_eq!(
            resolve(&reference, &[save.candidate()]),
            found(&save.file, save.place(ItemList::Character, 1))
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_with_an_identifier_is_found_at_its_new_bytes_in_any_list() {
        let before = CharacterFile::new("", &[(Some(1), 1), (Some(2), 2)], &[]);
        let reference = before.reference(ItemList::Character, 1);
        // given to the mercenary, after an item the character picked up
        let after = CharacterFile::new("", &[(Some(1), 1), (Some(3), 3)], &[(Some(2), 2)]);
        assert_eq!(
            resolve(&reference, &[after.candidate()]),
            found(&after.file, after.place(ItemList::Mercenary, 0))
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_whose_identifier_is_found_with_other_bytes_is_modified() {
        let before = CharacterFile::new("", &[(Some(1), 1)], &[]);
        let reference = before.reference(ItemList::Character, 0);
        let after = CharacterFile::new("", &[(Some(1), 9)], &[]);
        assert_eq!(
            resolve(&reference, &[after.candidate()]),
            Resolution::Modified {
                file: after.file.clone()
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn the_first_candidate_file_that_holds_the_identifier_decides() {
        let before = CharacterFile::new("", &[(Some(1), 1)], &[]);
        let reference = before.reference(ItemList::Character, 0);
        let modified = CharacterFile::new("", &[(Some(1), 9)], &[]);
        let archived = CharacterFile::new("Archive", &[(Some(1), 1)], &[]);
        assert_eq!(
            resolve(&reference, &[modified.candidate(), archived.candidate()]),
            Resolution::Modified {
                file: modified.file.clone()
            }
        );
        // and an unchanged copy first wins over a modified one after it
        assert_eq!(
            resolve(&reference, &[archived.candidate(), modified.candidate()]),
            found(&archived.file, archived.place(ItemList::Character, 0))
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_with_an_identifier_absent_from_its_file_is_found_in_a_later_candidate() {
        let before = CharacterFile::new("", &[(Some(1), 1)], &[]);
        let reference = before.reference(ItemList::Character, 0);
        let emptied = CharacterFile::new("", &[(Some(5), 1)], &[]);
        let archived = CharacterFile::new("Archive", &[(Some(4), 4), (Some(1), 1)], &[]);
        assert_eq!(
            resolve(&reference, &[emptied.candidate(), archived.candidate()]),
            found(&archived.file, archived.place(ItemList::Character, 1))
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_with_an_identifier_found_nowhere_is_missing() {
        let before = CharacterFile::new("", &[(Some(1), 1)], &[]);
        let reference = before.reference(ItemList::Character, 0);
        // the same bytes without the identifier do not count
        let after = CharacterFile::new("", &[(None, 1), (Some(2), 1)], &[(Some(3), 1)]);
        assert_eq!(
            resolve(&reference, &[after.candidate()]),
            Resolution::Missing
        );
        assert_eq!(resolve(&reference, &[]), Resolution::Missing);
    }

    #[tag(unit)]
    #[test]
    fn a_socketed_item_is_not_searched_on_its_own() {
        let before = CharacterFile::new("", &[(Some(1), 1)], &[]);
        let reference = before.reference(ItemList::Character, 0);
        // the item is now socketed in another one
        let mut after = CharacterFile::new("", &[(Some(2), 2)], &[]);
        let start = after.bytes.len();
        after.bytes.extend_from_slice(&content(1));
        after.character.items[0].socketed.push(Item {
            identifier: Some(1),
            byte_range: start..after.bytes.len(),
            ..Item::new(0)
        });
        assert_eq!(
            resolve(&reference, &[after.candidate()]),
            Resolution::Missing
        );
    }

    // ------------------------------------------------------------------ without an identifier

    #[tag(unit)]
    #[test]
    fn an_item_without_identifier_unchanged_in_its_place_is_found_there() {
        // two identical runes: the second one is found at its own bytes, not the first one
        let save = CharacterFile::new("", &[(None, 1), (None, 1)], &[]);
        let reference = save.reference(ItemList::Character, 1);
        assert_eq!(
            resolve(&reference, &[save.candidate()]),
            found(&save.file, save.place(ItemList::Character, 1))
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_without_identifier_out_of_its_place_is_the_first_identical_one_of_its_list() {
        let before = CharacterFile::new("", &[(None, 1), (None, 2)], &[]);
        let reference = before.reference(ItemList::Character, 1);
        // another item lies at its bytes; two identical ones further on
        let after = CharacterFile::new("", &[(None, 1), (None, 3), (None, 2), (None, 2)], &[]);
        assert_eq!(
            resolve(&reference, &[after.candidate()]),
            found(&after.file, after.place(ItemList::Character, 2))
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_without_identifier_is_only_searched_in_its_list() {
        let before = CharacterFile::new("", &[(None, 1)], &[]);
        let reference = before.reference(ItemList::Character, 0);
        let after = CharacterFile::new("", &[], &[(None, 1)]);
        assert_eq!(
            resolve(&reference, &[after.candidate()]),
            Resolution::Missing
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_without_identifier_and_with_other_bytes_is_missing_not_modified() {
        let before = CharacterFile::new("", &[(None, 1)], &[]);
        let reference = before.reference(ItemList::Character, 0);
        let after = CharacterFile::new("", &[(None, 9)], &[]);
        assert_eq!(
            resolve(&reference, &[after.candidate()]),
            Resolution::Missing
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_without_identifier_is_found_in_a_later_candidate() {
        let before = CharacterFile::new("", &[(None, 1)], &[]);
        let reference = before.reference(ItemList::Character, 0);
        let emptied = CharacterFile::new("", &[(None, 2)], &[(None, 1)]);
        let archived = CharacterFile::new("Archive", &[(None, 3), (None, 1)], &[]);
        assert_eq!(
            resolve(&reference, &[emptied.candidate(), archived.candidate()]),
            found(&archived.file, archived.place(ItemList::Character, 1))
        );
    }

    #[tag(unit)]
    #[test]
    fn the_lists_of_a_shared_stash_are_its_tabs() {
        let mut bytes = vec![0xEE; 4];
        let tab = |index: usize, items: Vec<Item>| StashTab {
            index,
            version: 105,
            byte_range: 0..0,
            kind: TabKind::Normal,
            gold: 0,
            items,
            item_list: None,
            error: None,
            chronicle: None,
        };
        let first = lay(&mut bytes, &[(None, 1)]);
        let second = lay(&mut bytes, &[(Some(8), 2), (None, 1)]);
        let tabs = [tab(0, first), tab(1, second)];
        let stash = file("", "SharedStash.d2i");
        let candidate = Candidate {
            file: &stash,
            bytes: &bytes,
            items: SaveItems::Stash(&tabs),
        };
        let rune = |list, item: &Item| {
            ItemReference::new(stash.clone(), list, item, &bytes, "Rune".to_owned())
        };
        // the rune of the second tab is found in its tab, not in the first one
        let reference = rune(ItemList::StashTab(1), &tabs[1].items[1]);
        assert_eq!(
            resolve(&reference, &[candidate]),
            found(
                &stash,
                ItemPlace {
                    list: ItemList::StashTab(1),
                    byte_range: 20..28,
                }
            )
        );
        // the item with an identifier, moved to the first tab
        let moved = ItemReference {
            place: ItemPlace {
                list: ItemList::StashTab(0),
                byte_range: 4..12,
            },
            ..rune(ItemList::StashTab(1), &tabs[1].items[0])
        };
        assert_eq!(
            resolve(&moved, &[candidate]),
            found(
                &stash,
                ItemPlace {
                    list: ItemList::StashTab(1),
                    byte_range: 12..20,
                }
            )
        );
        // a rune recorded in a tab the file no longer has
        let gone = ItemReference {
            place: ItemPlace {
                list: ItemList::StashTab(5),
                byte_range: 4..12,
            },
            ..rune(ItemList::StashTab(0), &tabs[0].items[0])
        };
        assert_eq!(resolve(&gone, &[candidate]), Resolution::Missing);
    }

    // ------------------------------------------------------------------ buffer

    #[tag(unit)]
    #[test]
    fn the_buffer_keeps_its_references_in_the_order_they_were_added() {
        let save = CharacterFile::new("", &[(Some(1), 1), (None, 2)], &[]);
        let first = save.reference(ItemList::Character, 1);
        let second = save.reference(ItemList::Character, 0);
        let mut buffer = MoveBuffer::default();
        assert_eq!(buffer.add(first.clone()), Ok(()));
        assert_eq!(buffer.add(second.clone()), Ok(()));
        assert_eq!(buffer.references(), [first, second]);
    }

    #[tag(unit)]
    #[test]
    fn the_same_identifier_in_a_file_of_the_same_name_is_the_same_item() {
        let save = CharacterFile::new("", &[(Some(1), 1), (Some(2), 2)], &[]);
        let mut buffer = MoveBuffer::default();
        buffer.add(save.reference(ItemList::Character, 0)).unwrap();
        // again, or from the archived file, even with other bytes
        let archived = CharacterFile::new("Archive", &[(Some(1), 9)], &[]);
        assert_eq!(
            buffer.add(save.reference(ItemList::Character, 0)),
            Err(AlreadyInBuffer)
        );
        assert_eq!(
            buffer.add(archived.reference(ItemList::Character, 0)),
            Err(AlreadyInBuffer)
        );
        assert_eq!(buffer.references().len(), 1);
        // another identifier, or the same one in a file of another name
        let other = ItemReference {
            file: file("", "Other.d2s"),
            ..save.reference(ItemList::Character, 0)
        };
        assert_eq!(buffer.add(save.reference(ItemList::Character, 1)), Ok(()));
        assert_eq!(buffer.add(other), Ok(()));
        assert_eq!(buffer.references().len(), 3);
    }

    #[tag(unit)]
    #[test]
    fn without_identifier_the_same_item_is_the_same_bytes_of_the_same_list_of_the_same_file() {
        let save = CharacterFile::new("", &[(None, 1), (None, 1)], &[(None, 1)]);
        let mut buffer = MoveBuffer::default();
        buffer.add(save.reference(ItemList::Character, 0)).unwrap();
        assert_eq!(
            buffer.add(save.reference(ItemList::Character, 0)),
            Err(AlreadyInBuffer)
        );
        // an identical rune elsewhere in the list, in the other list, or in another folder
        let archived = CharacterFile::new("Archive", &[(None, 1)], &[]);
        let mercenary = ItemReference {
            place: ItemPlace {
                list: ItemList::Mercenary,
                byte_range: 4..12,
            },
            ..save.reference(ItemList::Character, 0)
        };
        assert_eq!(buffer.add(save.reference(ItemList::Character, 1)), Ok(()));
        assert_eq!(buffer.add(mercenary), Ok(()));
        assert_eq!(
            buffer.add(archived.reference(ItemList::Character, 0)),
            Ok(())
        );
        assert_eq!(buffer.references().len(), 4);
    }
}
