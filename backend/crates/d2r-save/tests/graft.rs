//! Graft of items into the reference characters (copies of real saves, read only: each
//! test alters a copy in memory) and removal from them.

use std::ops::Range;
use std::path::Path;

use d2r_save::character::{Character, read_d2s};
use d2r_save::graft::{
    CHECKSUM_OFFSET, ListKind, SIZE_OFFSET, d2s_checksum, insert_item, move_item, remove_item,
};
use d2r_save::item::{Item, ItemListSpan, Mode};
use d2r_save::item_position::{Placement, StoragePage};
use d2r_test_tag::tag;

/// The reference characters.
const CHARACTERS: [&str; 11] = [
    "Baltazar.d2s",
    "Clood.d2s",
    "Eikar.d2s",
    "Lydia.d2s",
    "Mule-OneHand.d2s",
    "MuleItemIII.d2s",
    "MuleItemV.d2s",
    "MuleItemVI.d2s",
    "Picsou.d2s",
    "Qarom.d2s",
    "TotoI.d2s",
];

/// Bytes of a save of `backend/testdata/saves/` (copies of real saves).
fn bytes(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/saves")
        .join(name);
    std::fs::read(&path).unwrap()
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

/// The size and the checksum saved in the header are those of the file.
fn assert_valid_header(bytes: &[u8], context: &str) {
    assert_eq!(
        u32_at(bytes, SIZE_OFFSET) as usize,
        bytes.len(),
        "{context}"
    );
    assert_eq!(
        u32_at(bytes, CHECKSUM_OFFSET),
        d2s_checksum(bytes),
        "{context}"
    );
}

/// A position moved by `delta` if it is after `at`, or at `at` and `moved_at` (the start of
/// something that begins where bytes are inserted or removed moves with them, its end does
/// not).
fn shifted(position: usize, at: usize, delta: isize, moved_at: bool) -> usize {
    if position > at || (position == at && moved_at) {
        position.checked_add_signed(delta).unwrap()
    } else {
        position
    }
}

fn shift_range(range: &mut Range<usize>, at: usize, delta: isize) {
    *range = shifted(range.start, at, delta, true)..shifted(range.end, at, delta, false);
}

fn shift_items(items: &mut [Item], at: usize, delta: isize) {
    for item in items {
        shift_range(&mut item.byte_range, at, delta);
        shift_items(&mut item.socketed, at, delta);
    }
}

fn shift_span(span: &mut Option<ItemListSpan>, at: usize, delta: isize) {
    if let Some(span) = span {
        span.count_offset = shifted(span.count_offset, at, delta, true);
        shift_range(&mut span.items, at, delta);
    }
}

/// The character with every byte from `at` moved by `delta`.
fn shift_character(character: &mut Character, at: usize, delta: isize) {
    shift_items(&mut character.items, at, delta);
    shift_items(&mut character.corpse_items, at, delta);
    shift_items(&mut character.merc_items, at, delta);
    shift_items(&mut character.golem_items, at, delta);
    shift_span(&mut character.item_list, at, delta);
    shift_span(&mut character.merc_item_list, at, delta);
}

/// The items and the span of `list`.
fn list(character: &mut Character, list: ListKind) -> (&mut Vec<Item>, &mut ItemListSpan) {
    match list {
        ListKind::Character => (&mut character.items, character.item_list.as_mut().unwrap()),
        ListKind::Mercenary => (
            &mut character.merc_items,
            character.merc_item_list.as_mut().unwrap(),
        ),
    }
}

/// The lists of `character` that exist, with their kind.
fn lists(character: &Character) -> Vec<(ListKind, &Vec<Item>)> {
    let mut lists = vec![(ListKind::Character, &character.items)];
    if character.merc_item_list.is_some() {
        lists.push((ListKind::Mercenary, &character.merc_items));
    }
    lists
}

#[tag(integration)]
#[test]
fn the_checksum_of_every_reference_character_is_recomputed() {
    for file in CHARACTERS {
        assert_valid_header(&bytes(file), file);
    }
}

#[tag(integration)]
#[test]
fn removing_an_item_leaves_the_other_items_of_the_file() {
    for file in CHARACTERS {
        let original = bytes(file);
        let character = read_d2s(&original).unwrap();
        for (kind, items) in lists(&character) {
            for (index, item) in items.iter().enumerate() {
                let range = item.byte_range.clone();
                let context = format!("{file}: {kind:?} {} {range:?}", item.code);
                let removed = remove_item(&original, kind, range.clone()).expect(&context);
                assert_valid_header(&removed, &context);
                // the original model, without the item, the bytes after it moved back
                let mut expected = read_d2s(&original).unwrap();
                let span = list(&mut expected, kind).1.clone();
                list(&mut expected, kind).0.remove(index);
                shift_character(&mut expected, range.start, -(range.len() as isize));
                // the list loses the bytes of the item, from where it starts
                *list(&mut expected, kind).1 = ItemListSpan {
                    items: span.items.start..span.items.end - range.len(),
                    ..span
                };
                assert_eq!(read_d2s(&removed), Ok(expected), "{context}");
            }
        }
    }
}

/// Inserts each item of `source` at the end of the list `kind` of `destination`: reading
/// the result gives the destination plus the item.
fn assert_inserts(source: &str, destination: &str, kind: ListKind) {
    let source_bytes = bytes(source);
    let target = bytes(destination);
    let source_character = read_d2s(&source_bytes).unwrap();
    for item in &source_character.items {
        let context = format!("{source} {} into {destination} {kind:?}", item.code);
        let item_bytes = &source_bytes[item.byte_range.clone()];
        let inserted =
            insert_item(&target, kind, item_bytes, source_character.version).expect(&context);
        assert_valid_header(&inserted, &context);
        let mut expected = read_d2s(&target).unwrap();
        let at = list(&mut expected, kind).1.items.end;
        let delta = item_bytes.len() as isize;
        shift_character(&mut expected, at, delta);
        // the list grows by the item, placed at its old end
        let (items, span) = list(&mut expected, kind);
        span.items.end = at + item_bytes.len();
        if span.items.start > at {
            span.items.start = at;
        }
        let mut added = item.clone();
        let item_start = item.byte_range.start;
        shift_items(
            std::slice::from_mut(&mut added),
            0,
            at as isize - item_start as isize,
        );
        items.push(added);
        assert_eq!(read_d2s(&inserted), Ok(expected), "{context}");
    }
}

#[tag(integration)]
#[test]
fn inserting_the_items_of_a_character_into_another_one_adds_them() {
    assert_inserts("Lydia.d2s", "Eikar.d2s", ListKind::Character);
    assert_inserts("TotoI.d2s", "Mule-OneHand.d2s", ListKind::Character);
    // the mercenary of Eikar has no item
    assert_inserts("Lydia.d2s", "Eikar.d2s", ListKind::Mercenary);
}

#[tag(integration)]
#[test]
fn removing_the_last_item_then_inserting_it_again_gives_back_the_file() {
    for file in CHARACTERS {
        let original = bytes(file);
        let character = read_d2s(&original).unwrap();
        let last = character.items.last().unwrap().byte_range.clone();
        let removed = remove_item(&original, ListKind::Character, last.clone()).unwrap();
        assert_eq!(removed.len(), original.len() - last.len(), "{file}");
        let again = insert_item(
            &removed,
            ListKind::Character,
            &original[last],
            character.version,
        )
        .unwrap();
        assert_eq!(again, original, "{file}");
    }
}

#[tag(integration)]
#[test]
fn an_item_moved_into_the_mercenary_list_and_back_gives_back_the_file() {
    let eikar = bytes("Eikar.d2s");
    let character = read_d2s(&eikar).unwrap();
    let last = character.items.last().unwrap().byte_range.clone();
    let item = &eikar[last.clone()];
    let without = remove_item(&eikar, ListKind::Character, last).unwrap();
    let to_mercenary = insert_item(&without, ListKind::Mercenary, item, 105).unwrap();
    let mercenary = read_d2s(&to_mercenary).unwrap();
    assert_eq!(mercenary.merc_items.len(), 1);
    let range = mercenary.merc_items[0].byte_range.clone();
    let back = remove_item(&to_mercenary, ListKind::Mercenary, range).unwrap();
    let back = insert_item(&back, ListKind::Character, item, 105).unwrap();
    assert_eq!(back, eikar);
}

#[tag(integration)]
#[test]
fn moving_an_item_inside_its_file_changes_only_its_position() {
    let placement = Placement::Stored {
        page: StoragePage::Cube,
        x: 1,
        y: 2,
    };
    for file in CHARACTERS {
        let original = bytes(file);
        let character = read_d2s(&original).unwrap();
        for (index, item) in character.items.iter().enumerate() {
            let range = item.byte_range.clone();
            let context = format!("{file}: {} {range:?}", item.code);
            let moved = move_item(&original, ListKind::Character, range.clone(), placement)
                .expect(&context);
            assert_eq!(moved.len(), original.len(), "{context}");
            assert_valid_header(&moved, &context);
            // outside the checksum, only the bytes of the position of the item differ
            for (at, (new, old)) in moved.iter().zip(&original).enumerate() {
                let position = range.start + 4..range.start + 7;
                if !position.contains(&at) && !(CHECKSUM_OFFSET..CHECKSUM_OFFSET + 4).contains(&at)
                {
                    assert_eq!(new, old, "{context}, byte {at}");
                }
            }
            let mut expected = read_d2s(&original).unwrap();
            let moved_item = &mut expected.items[index];
            moved_item.mode = Mode::Stored;
            moved_item.body_location = 0;
            moved_item.x = 1;
            moved_item.y = 2;
            moved_item.page = Some(3);
            assert_eq!(read_d2s(&moved), Ok(expected), "{context}");
        }
    }
}
