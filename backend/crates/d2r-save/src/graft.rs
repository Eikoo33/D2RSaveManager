//! Graft of items into a character file (`.d2s`) and removal from it, on the bytes: an item
//! (its bytes, socketed items included) is cut out of an item list or inserted at its end,
//! the count of the list, the size of the file and its checksum are corrected. The item
//! itself is never re-encoded.
//!
//! Header of a `.d2s`: the size of the file on 32 bits at byte 8, then the checksum on 32
//! bits at byte 12. The checksum runs over every byte of the file, its own four counted as
//! zero: for each byte, the sum is rotated one bit to the left, then the byte is added.

use std::ops::Range;

use thiserror::Error;

use crate::character::read_d2s;
use crate::error::ReadError;
use crate::item::{Item, ItemListSpan};
use crate::item_position::{MoveError, Placement, place_item, read_one_item};

/// Position of the size of the file in the header of a `.d2s`.
pub const SIZE_OFFSET: usize = 8;
/// Position of the checksum in the header of a `.d2s`.
pub const CHECKSUM_OFFSET: usize = 12;

/// Item list of a character file that can receive or give an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListKind {
    /// Items of the character (inventory, stash, cube, equipment, belt).
    Character,
    /// Items of the mercenary.
    Mercenary,
}

/// Refusal to change the items of a character file.
#[derive(Clone, Debug, PartialEq, Error)]
pub enum GraftError {
    /// The file cannot be read.
    #[error("unreadable character file: {0}")]
    Unreadable(ReadError),
    /// The reading of the items of the file stopped on an error.
    #[error("the items of the file cannot all be read: {0}")]
    UnreadableItems(ReadError),
    /// The file has no such item list.
    #[error("no {0:?} item list in the file")]
    NoList(ListKind),
    /// The range is not that of an item of the first level of the list.
    #[error("bytes {range:?} are not an item of the {list:?} list")]
    NotAnItem {
        /// The list.
        list: ListKind,
        /// The refused range.
        range: Range<usize>,
    },
    /// The list already holds as many items as its count can tell.
    #[error("the {0:?} list is full")]
    ListFull(ListKind),
    /// The item comes from a file of another version.
    #[error("item of version {item}, file of version {file}")]
    VersionMismatch {
        /// Version of the file the item comes from.
        item: u32,
        /// Version of the file.
        file: u32,
    },
    /// The new position is refused.
    #[error("{0}")]
    Placement(MoveError),
    /// The inserted bytes are not exactly one item (and its socketed items).
    #[error("the inserted bytes are not one item: {0}")]
    NotOneItem(MoveError),
}

/// Checksum of a `.d2s` file, its own four bytes counted as zero.
pub fn d2s_checksum(bytes: &[u8]) -> u32 {
    let checksum = CHECKSUM_OFFSET..CHECKSUM_OFFSET + 4;
    bytes.iter().enumerate().fold(0, |sum: u32, (at, &byte)| {
        let byte = if checksum.contains(&at) { 0 } else { byte };
        sum.rotate_left(1).wrapping_add(u32::from(byte))
    })
}

/// The file without the item of `list` whose bytes are `item` (its socketed items
/// included).
pub fn remove_item(d2s: &[u8], list: ListKind, item: Range<usize>) -> Result<Vec<u8>, GraftError> {
    let (_, items, span) = read_list(d2s, list)?;
    find_item(&items, list, &item)?;
    Ok(sealed(cut(d2s, &item, span.count_offset)))
}

/// The file with the item `item` (its bytes, socketed items included, read from a file of
/// `version`) added at the end of `list`.
pub fn insert_item(
    d2s: &[u8],
    list: ListKind,
    item: &[u8],
    version: u32,
) -> Result<Vec<u8>, GraftError> {
    let (file_version, _, span) = read_list(d2s, list)?;
    if version != file_version {
        return Err(GraftError::VersionMismatch {
            item: version,
            file: file_version,
        });
    }
    read_one_item(item, version).map_err(GraftError::NotOneItem)?;
    let count = read_u16(d2s, span.count_offset)
        .checked_add(1)
        .ok_or(GraftError::ListFull(list))?;
    Ok(sealed(spliced(d2s, &span, item, count)))
}

/// The file with the item of `list` whose bytes are `item` moved to `placement`, in place.
pub fn move_item(
    d2s: &[u8],
    list: ListKind,
    item: Range<usize>,
    placement: Placement,
) -> Result<Vec<u8>, GraftError> {
    let (version, items, _) = read_list(d2s, list)?;
    find_item(&items, list, &item)?;
    let placed =
        place_item(&d2s[item.clone()], version, placement).map_err(GraftError::Placement)?;
    let mut moved = d2s.to_vec();
    moved[item].copy_from_slice(&placed);
    Ok(sealed(moved))
}

/// Version of the file, items and span of its `list`; refused if the file or its items
/// cannot all be read, or if it has no such list.
fn read_list(d2s: &[u8], list: ListKind) -> Result<(u32, Vec<Item>, ItemListSpan), GraftError> {
    let character = read_d2s(d2s).map_err(GraftError::Unreadable)?;
    if let Some(error) = character.item_error {
        return Err(GraftError::UnreadableItems(error));
    }
    let (items, span) = match list {
        ListKind::Character => (character.items, character.item_list),
        ListKind::Mercenary => (character.merc_items, character.merc_item_list),
    };
    let span = span.ok_or(GraftError::NoList(list))?;
    Ok((character.version, items, span))
}

/// Refuses `range` if it is not that of an item of the first level of `items`.
fn find_item(items: &[Item], list: ListKind, range: &Range<usize>) -> Result<(), GraftError> {
    if is_item_of(items, range) {
        Ok(())
    } else {
        Err(GraftError::NotAnItem {
            list,
            range: range.clone(),
        })
    }
}

/// Whether `range` is that of an item of the first level of `items`.
pub(crate) fn is_item_of(items: &[Item], range: &Range<usize>) -> bool {
    items.iter().any(|item| item.byte_range == *range)
}

/// The 16 bits, little-endian, at `at`.
pub(crate) fn read_u16(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

/// Writes `value` on 16 bits, little-endian, at `at`.
pub(crate) fn write_u16(bytes: &mut [u8], at: usize, value: u16) {
    bytes[at..at + 2].copy_from_slice(&value.to_le_bytes());
}

/// The bytes without those of `item`, the count of its list (at `count_offset`, before the
/// item) one less.
pub(crate) fn cut(bytes: &[u8], item: &Range<usize>, count_offset: usize) -> Vec<u8> {
    let mut cut = [&bytes[..item.start], &bytes[item.end..]].concat();
    let count = read_u16(bytes, count_offset) - 1;
    write_u16(&mut cut, count_offset, count);
    cut
}

/// The bytes with `item` added at the end of the list `span`, whose count becomes `count`.
pub(crate) fn spliced(bytes: &[u8], span: &ItemListSpan, item: &[u8], count: u16) -> Vec<u8> {
    let at = span.items.end;
    let mut spliced = [&bytes[..at], item, &bytes[at..]].concat();
    write_u16(&mut spliced, span.count_offset, count);
    spliced
}

/// The file with the size and the checksum of its header computed again.
fn sealed(mut d2s: Vec<u8>) -> Vec<u8> {
    let size = u32::try_from(d2s.len()).expect("a save is smaller than 4 GB");
    d2s[SIZE_OFFSET..SIZE_OFFSET + 4].copy_from_slice(&size.to_le_bytes());
    let checksum = d2s_checksum(&d2s);
    d2s[CHECKSUM_OFFSET..CHECKSUM_OFFSET + 4].copy_from_slice(&checksum.to_le_bytes());
    d2s
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use d2r_game_data::save_codec::CodecTables;
    use d2r_test_tag::tag;

    use super::{GraftError, ListKind, insert_item, move_item, remove_item};
    use crate::bit_reader::BitReader;
    use crate::character::read_d2s;
    use crate::error::{ReadError, Section};
    use crate::item::read_item;
    use crate::item::tests::rune;
    use crate::item_position::{MoveError, Placement, PositionField, StoragePage};

    /// Bytes of a save of `backend/testdata/saves/` (copies of real saves).
    fn reference(name: &str) -> Vec<u8> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../testdata/saves")
            .join(name);
        std::fs::read(path).unwrap()
    }

    const STASH: Placement = Placement::Stored {
        page: StoragePage::Stash,
        x: 0,
        y: 0,
    };

    #[tag(integration)]
    #[test]
    fn removing_then_inserting_the_last_item_gives_back_the_file() {
        let eikar = reference("Eikar.d2s");
        let last = read_d2s(&eikar)
            .unwrap()
            .items
            .last()
            .unwrap()
            .byte_range
            .clone();
        let removed = remove_item(&eikar, ListKind::Character, last.clone()).unwrap();
        assert_eq!(removed.len(), eikar.len() - last.len());
        let again = insert_item(&removed, ListKind::Character, &eikar[last], 105);
        assert_eq!(again, Ok(eikar));
    }

    #[tag(integration)]
    #[test]
    fn refuses_a_file_that_cannot_be_read() {
        let mut eikar = reference("Eikar.d2s");
        eikar[0] = 0x54;
        let error = GraftError::Unreadable(ReadError::InvalidSignature { found: 0xAA55_AA54 });
        assert_eq!(
            remove_item(&eikar, ListKind::Character, 0..1),
            Err(error.clone())
        );
        assert_eq!(
            insert_item(&eikar, ListKind::Character, &rune(105, 0), 105),
            Err(error.clone())
        );
        assert_eq!(
            move_item(&eikar, ListKind::Character, 0..1, STASH),
            Err(error)
        );
    }

    #[tag(integration)]
    #[test]
    fn refuses_a_file_whose_items_cannot_all_be_read() {
        let mut eikar = reference("Eikar.d2s");
        let character = read_d2s(&eikar).unwrap();
        let first = character.items[0].byte_range.clone();
        // the `JM` marker of the corpse section, right after the items of the character
        let corpses = character.item_list.unwrap().items.end;
        eikar[corpses] = b'X';
        let error = GraftError::UnreadableItems(ReadError::MissingSection {
            section: Section::Corpses,
        });
        assert_eq!(
            remove_item(&eikar, ListKind::Character, first.clone()),
            Err(error.clone())
        );
        assert_eq!(
            insert_item(&eikar, ListKind::Character, &rune(105, 0), 105),
            Err(error.clone())
        );
        assert_eq!(
            move_item(&eikar, ListKind::Character, first, STASH),
            Err(error)
        );
    }

    #[tag(integration)]
    #[test]
    fn refuses_a_list_the_file_does_not_have() {
        // a character without mercenary
        let mule = reference("Mule-OneHand.d2s");
        let error = GraftError::NoList(ListKind::Mercenary);
        assert_eq!(
            remove_item(&mule, ListKind::Mercenary, 0..1),
            Err(error.clone())
        );
        assert_eq!(
            insert_item(&mule, ListKind::Mercenary, &rune(105, 0), 105),
            Err(error.clone())
        );
        assert_eq!(
            move_item(&mule, ListKind::Mercenary, 0..1, STASH),
            Err(error)
        );
    }

    #[tag(integration)]
    #[test]
    fn refuses_bytes_that_are_not_an_item_of_the_first_level_of_the_list() {
        let eikar = reference("Eikar.d2s");
        let character = read_d2s(&eikar).unwrap();
        let first = character.items[0].byte_range.clone();
        let socketed = character
            .items
            .iter()
            .find_map(|item| item.socketed.first())
            .unwrap()
            .byte_range
            .clone();
        let cases = [
            (ListKind::Character, first.start..first.end + 1),
            (ListKind::Character, first.start + 1..first.end),
            (ListKind::Character, socketed),
            // an item of the character is not one of the (empty) list of the mercenary
            (ListKind::Mercenary, first),
        ];
        for (list, range) in cases {
            let error = GraftError::NotAnItem {
                list,
                range: range.clone(),
            };
            assert_eq!(
                remove_item(&eikar, list, range.clone()),
                Err(error.clone()),
                "{list:?} {range:?}"
            );
            assert_eq!(
                move_item(&eikar, list, range.clone(), STASH),
                Err(error),
                "{list:?} {range:?}"
            );
        }
    }

    #[tag(integration)]
    #[test]
    fn refuses_an_item_of_another_version() {
        let eikar = reference("Eikar.d2s");
        assert_eq!(
            insert_item(&eikar, ListKind::Character, &rune(99, 0), 99),
            Err(GraftError::VersionMismatch {
                item: 99,
                file: 105
            })
        );
    }

    #[tag(integration)]
    #[test]
    fn refuses_to_add_to_a_full_list() {
        // the items of the character replaced by 65,535 runes, as many as the count holds
        let eikar = reference("Eikar.d2s");
        let span = read_d2s(&eikar).unwrap().item_list.unwrap();
        let full = [
            &eikar[..span.count_offset],
            &[0xFF, 0xFF],
            &rune(105, 0).repeat(usize::from(u16::MAX)),
            &eikar[span.items.end..],
        ]
        .concat();
        assert_eq!(
            insert_item(&full, ListKind::Character, &rune(105, 1), 105),
            Err(GraftError::ListFull(ListKind::Character))
        );
    }

    #[tag(integration)]
    #[test]
    fn refuses_to_insert_bytes_that_are_not_one_item() {
        let eikar = reference("Eikar.d2s");
        let rune = rune(105, 0);
        let cut = &rune[..6];
        let error =
            read_item(&mut BitReader::new(cut), 105, CodecTables::for_version(105)).unwrap_err();
        assert_eq!(
            insert_item(&eikar, ListKind::Character, cut, 105),
            Err(GraftError::NotOneItem(MoveError::Unreadable(error)))
        );
        let two = [rune.clone(), rune].concat();
        assert_eq!(
            insert_item(&eikar, ListKind::Character, &two, 105),
            Err(GraftError::NotOneItem(MoveError::ExtraBytes { extra: 10 }))
        );
    }

    #[tag(integration)]
    #[test]
    fn refuses_a_position_out_of_range() {
        let eikar = reference("Eikar.d2s");
        let first = read_d2s(&eikar).unwrap().items[0].byte_range.clone();
        let placement = Placement::Equipped { slot: 13 };
        assert_eq!(
            move_item(&eikar, ListKind::Character, first, placement),
            Err(GraftError::Placement(MoveError::OutOfRange {
                field: PositionField::Slot,
                value: 13
            }))
        );
    }
}
