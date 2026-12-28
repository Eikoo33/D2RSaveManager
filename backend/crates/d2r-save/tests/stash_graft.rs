//! Graft of items into the tabs of the reference shared stash (a copy of a real one, read
//! only: each test alters a copy in memory) and removal from them.

use std::ops::Range;
use std::path::Path;

use d2r_save::character::read_d2s;
use d2r_save::item::{Item, ItemListSpan, Mode};
use d2r_save::stash::{StashTab, TAB_SIZE_OFFSET, TabKind, read_d2i};
use d2r_save::stash_graft::{insert_item, move_item, remove_item};
use d2r_test_tag::tag;

/// Bytes of a save of `backend/testdata/saves/` (copies of real saves).
fn bytes(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/saves")
        .join(name);
    std::fs::read(&path).unwrap()
}

/// The reference shared stash.
fn stash() -> Vec<u8> {
    bytes("ModernSharedStashSoftCoreV2.d2i")
}

/// Indexes of the normal tabs of the reference shared stash.
const NORMAL_TABS: Range<usize> = 0..5;

/// The size saved in the header of each tab is the length of its bytes.
fn assert_valid_sizes(d2i: &[u8], context: &str) {
    for tab in read_d2i(d2i) {
        let at = tab.byte_range.start + TAB_SIZE_OFFSET;
        let size = usize::from(u16::from_le_bytes([d2i[at], d2i[at + 1]]));
        assert_eq!(size, tab.byte_range.len(), "{context}: tab {}", tab.index);
    }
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

/// The tabs with every byte from `at` moved by `delta`.
fn shift_tabs(tabs: &mut [StashTab], at: usize, delta: isize) {
    for tab in tabs {
        shift_range(&mut tab.byte_range, at, delta);
        shift_items(&mut tab.items, at, delta);
        if let Some(span) = &mut tab.item_list {
            span.count_offset = shifted(span.count_offset, at, delta, true);
            shift_range(&mut span.items, at, delta);
        }
    }
}

/// The model of a stash once the item `index` of tab `tab` is removed.
fn without(mut tabs: Vec<StashTab>, tab: usize, index: usize) -> Vec<StashTab> {
    let range = tabs[tab].items.remove(index).byte_range;
    let span = tabs[tab].item_list.clone().unwrap();
    let end = tabs[tab].byte_range.end;
    shift_tabs(&mut tabs, range.start, -(range.len() as isize));
    // the tab and its list lose the bytes of the item, from where it starts
    let changed = &mut tabs[tab];
    changed.byte_range.end = end - range.len();
    changed.item_list = Some(ItemListSpan {
        items: span.items.start..span.items.end - range.len(),
        ..span
    });
    tabs
}

/// The model of a stash once `item` (read anywhere) is added at the end of tab `tab`.
fn with(mut tabs: Vec<StashTab>, tab: usize, item: &Item) -> Vec<StashTab> {
    let span = tabs[tab].item_list.clone().unwrap();
    let end = tabs[tab].byte_range.end;
    let at = span.items.end;
    let length = item.byte_range.len();
    shift_tabs(&mut tabs, at, length as isize);
    // the tab and its list grow by the item, placed at the old end of the list
    let changed = &mut tabs[tab];
    changed.byte_range.end = end + length;
    changed.item_list = Some(ItemListSpan {
        items: span.items.start..at + length,
        ..span
    });
    let mut added = item.clone();
    let delta = at as isize - item.byte_range.start as isize;
    shift_items(std::slice::from_mut(&mut added), 0, delta);
    changed.items.push(added);
    tabs
}

/// `item` as it reads once stored in a shared stash at column `x` and row `y`.
fn placed(item: &Item, x: u16, y: u16) -> Item {
    Item {
        mode: Mode::Stored,
        body_location: 0,
        x,
        y,
        page: Some(4),
        ..item.clone()
    }
}

#[tag(integration)]
#[test]
fn the_reference_stash_has_five_normal_tabs_whose_size_is_their_length() {
    let d2i = stash();
    let kinds: Vec<_> = read_d2i(&d2i).iter().map(|tab| tab.kind).collect();
    assert_eq!(
        kinds,
        [
            TabKind::Normal,
            TabKind::Normal,
            TabKind::Normal,
            TabKind::Normal,
            TabKind::Normal,
            TabKind::Materials,
            TabKind::Chronicle
        ]
    );
    assert_valid_sizes(&d2i, "reference");
}

#[tag(integration)]
#[test]
fn removing_an_item_leaves_the_other_items_and_tabs_of_the_file() {
    let original = stash();
    for tab in NORMAL_TABS {
        for (index, item) in read_d2i(&original)[tab].items.iter().enumerate() {
            let range = item.byte_range.clone();
            let context = format!("tab {tab}: {} {range:?}", item.code);
            let removed = remove_item(&original, tab, range).expect(&context);
            assert_valid_sizes(&removed, &context);
            let expected = without(read_d2i(&original), tab, index);
            assert_eq!(read_d2i(&removed), expected, "{context}");
        }
    }
}

/// Inserts each item of `items` (read from `source`) at the end of tab `tab` of the
/// reference stash: reading the result gives the stash plus the item.
fn assert_inserts(source: &[u8], items: &[Item], tab: usize, name: &str) {
    let target = stash();
    for item in items {
        let context = format!("{name} {} into tab {tab}", item.code);
        let inserted =
            insert_item(&target, tab, &source[item.byte_range.clone()], 105).expect(&context);
        assert_valid_sizes(&inserted, &context);
        let expected = with(read_d2i(&target), tab, item);
        assert_eq!(read_d2i(&inserted), expected, "{context}");
    }
}

#[tag(integration)]
#[test]
fn inserting_the_items_of_a_character_adds_them_to_a_tab() {
    let eikar = bytes("Eikar.d2s");
    let items = read_d2s(&eikar).unwrap().items;
    // into the empty tab 3, then into the last normal tab, before the materials one
    assert_inserts(&eikar, &items, 3, "Eikar");
    assert_inserts(&eikar, &items, 4, "Eikar");
}

#[tag(integration)]
#[test]
fn inserting_the_items_of_another_tab_adds_them_to_a_tab() {
    let d2i = stash();
    let items = &read_d2i(&d2i)[1].items;
    assert_inserts(&d2i, items, 0, "tab 1");
    assert_inserts(&d2i, items, 4, "tab 1");
}

#[tag(integration)]
#[test]
fn removing_the_last_item_of_a_tab_then_inserting_it_again_gives_back_the_file() {
    let original = stash();
    for tab in NORMAL_TABS {
        let Some(last) = read_d2i(&original)[tab].items.last().cloned() else {
            continue;
        };
        let range = last.byte_range;
        let removed = remove_item(&original, tab, range.clone()).unwrap();
        assert_eq!(removed.len(), original.len() - range.len(), "tab {tab}");
        let again = insert_item(&removed, tab, &original[range], 105).unwrap();
        assert_eq!(again, original, "tab {tab}");
    }
}

#[tag(integration)]
#[test]
fn moving_an_item_inside_its_tab_changes_only_its_position() {
    let original = stash();
    for tab in NORMAL_TABS {
        for (index, item) in read_d2i(&original)[tab].items.iter().enumerate() {
            let range = item.byte_range.clone();
            let context = format!("tab {tab}: {} {range:?}", item.code);
            let moved = move_item(&original, tab, range.clone(), tab, 9, 8).expect(&context);
            assert_eq!(moved.len(), original.len(), "{context}");
            // only the bytes of the position of the item differ
            for (at, (new, old)) in moved.iter().zip(&original).enumerate() {
                if !(range.start + 4..range.start + 7).contains(&at) {
                    assert_eq!(new, old, "{context}, byte {at}");
                }
            }
            let mut expected = read_d2i(&original);
            let moved_item = &mut expected[tab].items[index];
            *moved_item = placed(moved_item, 9, 8);
            assert_eq!(read_d2i(&moved), expected, "{context}");
        }
    }
}

#[tag(integration)]
#[test]
fn moving_an_item_in_place_to_its_own_position_gives_back_the_file() {
    let original = stash();
    for tab in NORMAL_TABS {
        for item in &read_d2i(&original)[tab].items {
            let (x, y) = (u8::try_from(item.x).unwrap(), u8::try_from(item.y).unwrap());
            let moved = move_item(&original, tab, item.byte_range.clone(), tab, x, y);
            assert_eq!(moved.as_ref(), Ok(&original), "tab {tab}: {}", item.code);
        }
    }
}

#[tag(integration)]
#[test]
fn moving_an_item_to_another_tab_cuts_it_out_and_adds_it_placed() {
    let original = stash();
    // forwards and backwards, into an empty tab and into a full one
    for (from, to) in [(0, 3), (0, 4), (4, 1), (2, 0)] {
        for (index, item) in read_d2i(&original)[from].items.iter().enumerate() {
            let context = format!("tab {from} to tab {to}: {}", item.code);
            let moved =
                move_item(&original, from, item.byte_range.clone(), to, 2, 3).expect(&context);
            assert_eq!(moved.len(), original.len(), "{context}");
            assert_valid_sizes(&moved, &context);
            let expected = with(
                without(read_d2i(&original), from, index),
                to,
                &placed(item, 2, 3),
            );
            assert_eq!(read_d2i(&moved), expected, "{context}");
        }
    }
}

#[tag(integration)]
#[test]
fn moving_the_last_item_of_a_tab_to_another_and_back_gives_back_the_file() {
    let original = stash();
    let last = read_d2i(&original)[0].items.last().cloned().unwrap();
    let (x, y) = (u8::try_from(last.x).unwrap(), u8::try_from(last.y).unwrap());
    let there = move_item(&original, 0, last.byte_range, 3, 0, 0).unwrap();
    let moved = read_d2i(&there)[3].items[0].byte_range.clone();
    let back = move_item(&there, 3, moved, 0, x, y).unwrap();
    assert_eq!(back, original);
}
