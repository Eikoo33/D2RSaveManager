//! Tests of the item move from and to the tabs of a shared stash: the reference stash is
//! `ModernSharedStashSoftCoreV2.d2i`, active and archived in `Archive`.

use std::ops::Range;

use d2r_core::move_buffer::content_hash;
use d2r_core::placement::equipment::{Slot, Wearer};
use d2r_core::placement::{Cell, Refusal};
use d2r_save::character::read_d2s;
use d2r_save::graft::{self, GraftError, ListKind};
use d2r_save::item_position::{Placement, StoragePage, place_item};
use d2r_save::stash::{TAB_SIZE_OFFSET, read_d2i};
use d2r_save::stash_graft::{self, StashGraftError};
use d2r_test_tag::tag;

use super::{
    EIKAR, Game, LYDIA, STASH, TOTO, assert_files, equip, execute, execute_with, grid, hash, item,
    item_range, lists, owner, preview, rewriter, store, stored, untouched,
};
use crate::item_move::move_service::{
    Destination, ItemList, ItemMoveError, MovePreview, RefusedSource, Target, verify_stash_rewrite,
};
use crate::item_move::save_rewrite::{RewriteError, RewriteStep};
use crate::save_store::SaveStoreError;
use crate::scan::item_id::{ItemId, OwnerId};
use crate::testing::save_rewriter::Operation;
use crate::testing::save_store::{FakeStore, saves};

/// The shared stash `ModernSharedStashSoftCoreV2.d2i` of the folder `folder`.
fn shared(folder: &str) -> OwnerId {
    owner(folder, "ModernSharedStashSoftCoreV2.d2i")
}

/// The item `number` of the active shared stash, numbered as the scan numbers them.
fn stash_item(number: usize) -> ItemId {
    ItemId {
        owner: shared(""),
        number,
    }
}

/// The normal tab `tab` (from 1) of the shared stash of `folder`, on `cell` or the first
/// free cell.
fn tab(folder: &str, tab: u32, cell: Option<(u16, u16)>) -> Destination {
    Destination {
        owner: shared(folder),
        target: Target::StashTab {
            tab,
            cell: cell.map(|(x, y)| Cell { x, y }),
        },
    }
}

/// Bytes of the item `number` of the tab of index `tab` (from 0, all the tabs counted) of
/// the shared stash `d2i`.
fn tab_item_range(d2i: &[u8], tab: usize, number: usize) -> Range<usize> {
    read_d2i(d2i)[tab].items[number].byte_range.clone()
}

/// Hash of the item `number` of the tab of index `tab` of the reference shared stash.
fn stash_hash(tab: usize, number: usize) -> u64 {
    content_hash(&STASH[tab_item_range(STASH, tab, number)])
}

#[tag(integration)]
#[test]
fn an_item_of_a_character_goes_to_a_tab_of_a_shared_stash() {
    let charm = item("Eikar", 0);
    // the fourth normal tab is empty
    assert_eq!(
        preview(store(&[]), &charm, &tab("", 4, Some((5, 5)))),
        Ok(stored(hash(EIKAR, 0), StoragePage::Stash, 5, 5))
    );
    // first tab: column 0 taken on rows 0 and 1 (Coven) and from row 6, free in between
    assert_eq!(
        preview(store(&[]), &charm, &tab("", 1, None)),
        Ok(stored(hash(EIKAR, 0), StoragePage::Stash, 0, 2))
    );
}

#[tag(integration)]
#[test]
fn an_item_of_a_shared_stash_goes_to_a_character() {
    // Seraph's Hymn, an amulet of the first tab, to the first free cell of Lydia's
    // inventory: columns 0 and 1 full, the key on the top cell of column 2
    let moved = preview(
        store(&[]),
        &stash_item(0),
        &grid("Lydia", StoragePage::Inventory, None),
    );
    assert_eq!(
        moved,
        Ok(stored(stash_hash(0, 0), StoragePage::Inventory, 2, 1))
    );
}

#[tag(integration)]
#[test]
fn an_item_of_a_shared_stash_is_equipped() {
    // Harlequin Crest, item 23 of the first tab, on the free head of Lydia's mercenary
    let moved = preview(
        store(&[]),
        &stash_item(23),
        &equip("Lydia", Wearer::Mercenary, Slot::Head),
    );
    assert_eq!(
        moved,
        Ok(MovePreview {
            placement: Placement::Equipped { slot: 1 },
            warnings: Vec::new(),
            item_hash: stash_hash(0, 23),
        })
    );
}

#[tag(integration)]
#[test]
fn an_item_moves_to_another_tab_or_another_cell_of_its_shared_stash() {
    let hymn = stash_item(0);
    assert_eq!(
        preview(store(&[]), &hymn, &tab("", 4, None)),
        Ok(stored(stash_hash(0, 0), StoragePage::Stash, 0, 0))
    );
    // in its own tab, the amulet at (1, 7) leaves its own cell
    assert_eq!(
        preview(store(&[]), &hymn, &tab("", 1, Some((1, 7)))),
        Ok(stored(stash_hash(0, 0), StoragePage::Stash, 1, 7))
    );
    // a Raven Frost lies at (2, 8)
    assert_eq!(
        preview(store(&[]), &hymn, &tab("", 1, Some((2, 8)))),
        Err(ItemMoveError::Cell(Refusal::Occupied))
    );
    // item 68, the first of the fifth normal tab (index 4, after the empty one)
    assert_eq!(
        preview(store(&[]), &stash_item(68), &tab("", 1, Some((0, 2)))),
        Ok(stored(stash_hash(4, 0), StoragePage::Stash, 0, 2))
    );
}

/// File name of a second shared stash of the saves folder, of the same mode as the reference
/// one.
const SECOND_STASH: &str = "ModernSharedStashSoftCoreV2 (2).d2i";

/// The normal tab `tab` (from 1) of [`SECOND_STASH`], on `cell`.
fn second_tab(tab: u32, cell: (u16, u16)) -> Destination {
    Destination {
        owner: owner("", SECOND_STASH),
        target: Target::StashTab {
            tab,
            cell: Some(Cell {
                x: cell.0,
                y: cell.1,
            }),
        },
    }
}

#[tag(integration)]
#[test]
fn an_item_moves_to_another_shared_stash() {
    let second = [(SECOND_STASH, Ok(STASH.to_vec()))];
    let moved = preview(store(&second), &stash_item(0), &second_tab(4, (3, 3)));
    assert_eq!(
        moved,
        Ok(stored(stash_hash(0, 0), StoragePage::Stash, 3, 3))
    );
}

#[tag(integration)]
#[test]
fn a_shared_stash_of_an_archive_folder_is_not_found() {
    // the game only keeps shared stashes in the saves folder
    assert_eq!(
        preview(store(&[]), &stash_item(0), &tab("Archive", 4, Some((3, 3)))),
        Err(ItemMoveError::StashNotFound(shared("Archive")))
    );
    let archived = ItemId {
        owner: shared("Archive"),
        number: 0,
    };
    assert_eq!(
        preview(store(&[]), &archived, &tab("", 4, None)),
        Err(ItemMoveError::StashNotFound(shared("Archive")))
    );
}

#[tag(integration)]
#[test]
fn a_stack_of_the_materials_tab_is_not_moved() {
    // item 106, the first stack of the materials tab
    assert_eq!(
        preview(store(&[]), &stash_item(106), &tab("", 4, None)),
        Err(ItemMoveError::SourceNotAllowed(RefusedSource::MaterialsTab))
    );
}

#[tag(integration)]
#[test]
fn a_tab_the_shared_stash_does_not_have_is_refused() {
    // five normal tabs, numbered from 1; the materials and chronicle tabs are not numbered
    for number in [0, 6] {
        assert_eq!(
            preview(store(&[]), &item("Eikar", 0), &tab("", number, None)),
            Err(ItemMoveError::NoSuchTab(number))
        );
    }
}

#[tag(integration)]
#[test]
fn a_place_the_save_does_not_have_is_refused() {
    let to_the_stash = |target| Destination {
        owner: shared(""),
        target,
    };
    let destinations = [
        to_the_stash(Target::Grid {
            page: StoragePage::Inventory,
            cell: None,
        }),
        to_the_stash(Target::Equip {
            wearer: Wearer::Character,
            slot: Slot::Head,
        }),
        Destination {
            owner: owner("", "Lydia"),
            target: Target::StashTab { tab: 1, cell: None },
        },
    ];
    for destination in destinations {
        assert_eq!(
            preview(store(&[]), &item("Eikar", 0), &destination),
            Err(ItemMoveError::TargetNotInSave(destination.target))
        );
    }
}

#[tag(integration)]
#[test]
fn a_tab_of_another_version_is_refused() {
    // MuleItemIII is of version 99
    assert_eq!(
        preview(store(&[]), &item("MuleItemIII", 16), &tab("", 4, None)),
        Err(ItemMoveError::VersionMismatch {
            source_version: 99,
            destination: 105
        })
    );
    assert_eq!(
        preview(
            store(&[]),
            &stash_item(0),
            &grid("MuleItemIII", StoragePage::Inventory, None)
        ),
        Err(ItemMoveError::VersionMismatch {
            source_version: 105,
            destination: 99
        })
    );
    // version 99 in the header of the empty fourth tab, whose empty list reads the same
    let mut old_tab = STASH.to_vec();
    old_tab[read_d2i(STASH)[3].byte_range.start + 8] = 99;
    assert_eq!(
        preview(
            store(&[("ModernSharedStashSoftCoreV2.d2i", Ok(old_tab))]),
            &item("Eikar", 0),
            &tab("", 4, None)
        ),
        Err(ItemMoveError::VersionMismatch {
            source_version: 105,
            destination: 99
        })
    );
}

#[tag(integration)]
#[test]
fn a_shared_stash_with_a_reading_error_is_refused_whole() {
    // the `JM` marker of the list of the first tab, right after its header
    let mut broken = STASH.to_vec();
    broken[64] = b'X';
    let error = read_d2i(&broken)[0].error.clone().unwrap();
    let unreadable = || {
        Err(ItemMoveError::Unreadable {
            file: saves("ModernSharedStashSoftCoreV2.d2i"),
            error: error.clone(),
        })
    };
    let changed = [("ModernSharedStashSoftCoreV2.d2i", Ok(broken.clone()))];
    // as a destination, even for another tab
    assert_eq!(
        preview(store(&changed), &item("Eikar", 0), &tab("", 4, None)),
        unreadable()
    );
    // as a source
    assert_eq!(
        preview(
            store(&changed),
            &stash_item(0),
            &grid("Lydia", StoragePage::Stash, None)
        ),
        unreadable()
    );
}

#[tag(integration)]
#[test]
fn an_unknown_shared_stash_or_item_is_not_found() {
    let nobody = ItemId {
        owner: owner("", "Nobody.d2i"),
        number: 0,
    };
    assert_eq!(
        preview(
            store(&[]),
            &nobody,
            &grid("Lydia", StoragePage::Stash, None)
        ),
        Err(ItemMoveError::StashNotFound(owner("", "Nobody.d2i")))
    );
    let to_nobody = Destination {
        owner: owner("", "Nobody.d2i"),
        target: Target::StashTab { tab: 1, cell: None },
    };
    assert_eq!(
        preview(store(&[]), &item("Eikar", 0), &to_nobody),
        Err(ItemMoveError::StashNotFound(owner("", "Nobody.d2i")))
    );
    assert_eq!(
        preview(store(&[]), &stash_item(1000), &tab("", 4, None)),
        Err(ItemMoveError::ItemNotFound(stash_item(1000)))
    );
    // a folder named as a shared stash
    let folder = FakeStore::new(&[], &["Box.d2i"]).with_file("Eikar.d2s", Ok(EIKAR.to_vec()), 0);
    let to_the_folder = Destination {
        owner: owner("", "Box.d2i"),
        target: Target::StashTab { tab: 1, cell: None },
    };
    assert_eq!(
        preview(folder, &item("Eikar", 0), &to_the_folder),
        Err(ItemMoveError::StashNotFound(owner("", "Box.d2i")))
    );
}

#[tag(integration)]
#[test]
fn a_shared_stash_of_an_invalid_or_missing_folder_is_not_found() {
    let to_an_invalid_folder = tab("Arch:ive", 1, None);
    assert_eq!(
        preview(store(&[]), &item("Eikar", 0), &to_an_invalid_folder),
        Err(ItemMoveError::StashNotFound(shared("Arch:ive")))
    );
    assert_eq!(
        preview(store(&[]), &item("Eikar", 0), &tab("Missing", 1, None)),
        Err(ItemMoveError::StashNotFound(shared("Missing")))
    );
}

/// `item`, bytes of an item of version 105, stored at column `x` and row `y` of a stash.
fn in_stash(item: &[u8], x: u8, y: u8) -> Vec<u8> {
    let cell = Placement::Stored {
        page: StoragePage::Stash,
        x,
        y,
    };
    place_item(item, 105, cell).unwrap()
}

/// The bytes of the items of each tab of the shared stash `d2i`, all the tabs counted.
fn tab_lists(d2i: &[u8]) -> Vec<Vec<&[u8]>> {
    read_d2i(d2i)
        .iter()
        .map(|tab| {
            tab.items
                .iter()
                .map(|item| &d2i[item.byte_range.clone()])
                .collect()
        })
        .collect()
}

/// The reference shared stash whose empty tab of index 3 holds as many copies of `item`
/// at (0, 0) as its 16-bit size allows, and the size of this tab.
fn crowded(item: &[u8]) -> (Vec<u8>, usize) {
    let filler = in_stash(item, 0, 0);
    let empty = &read_d2i(STASH)[3];
    let span = empty.item_list.clone().unwrap();
    let copies = (usize::from(u16::MAX) - empty.byte_range.len()) / filler.len();
    let at = span.items.end;
    let mut crowded = [&STASH[..at], &filler.repeat(copies), &STASH[at..]].concat();
    let count = u16::try_from(copies).unwrap();
    crowded[span.count_offset..span.count_offset + 2].copy_from_slice(&count.to_le_bytes());
    let size = empty.byte_range.len() + copies * filler.len();
    let size_at = empty.byte_range.start + TAB_SIZE_OFFSET;
    crowded[size_at..size_at + 2].copy_from_slice(&u16::try_from(size).unwrap().to_le_bytes());
    (crowded, size)
}

#[tag(integration)]
#[test]
fn an_item_of_a_character_moves_to_a_tab_of_a_shared_stash() {
    let charm = item_range(EIKAR, 0);
    let executed = execute(
        &[],
        &item("Eikar", 0),
        hash(EIKAR, 0),
        &tab("", 4, Some((5, 5))),
    );
    assert_eq!(
        executed.result,
        Ok(stored(hash(EIKAR, 0), StoragePage::Stash, 5, 5))
    );
    let mut expected = untouched(&[]);
    expected.insert(
        saves("Eikar.d2s"),
        graft::remove_item(EIKAR, ListKind::Character, charm.clone()).unwrap(),
    );
    expected.insert(saves("Eikar.d2s.bak"), EIKAR.to_vec());
    expected.insert(
        saves("ModernSharedStashSoftCoreV2.d2i"),
        stash_graft::insert_item(STASH, 3, &in_stash(&EIKAR[charm], 5, 5), 105).unwrap(),
    );
    expected.insert(saves("ModernSharedStashSoftCoreV2.d2i.bak"), STASH.to_vec());
    assert_files(&executed.files, &expected);
    assert_eq!(executed.invalidations, 1);
}

#[tag(integration)]
#[test]
fn an_equipped_item_or_an_item_of_the_mercenary_moves_to_a_tab() {
    // Eikar's Magefist, equipped, to the first free cell of the empty fourth tab
    let magefist = item_range(EIKAR, 9);
    let executed = execute(&[], &item("Eikar", 9), hash(EIKAR, 9), &tab("", 4, None));
    assert_eq!(
        executed.result,
        Ok(stored(hash(EIKAR, 9), StoragePage::Stash, 0, 0))
    );
    let mut expected = untouched(&[]);
    expected.insert(
        saves("Eikar.d2s"),
        graft::remove_item(EIKAR, ListKind::Character, magefist.clone()).unwrap(),
    );
    expected.insert(saves("Eikar.d2s.bak"), EIKAR.to_vec());
    expected.insert(
        saves("ModernSharedStashSoftCoreV2.d2i"),
        stash_graft::insert_item(STASH, 3, &in_stash(&EIKAR[magefist], 0, 0), 105).unwrap(),
    );
    expected.insert(saves("ModernSharedStashSoftCoreV2.d2i.bak"), STASH.to_vec());
    assert_files(&executed.files, &expected);
    // Eikar's mercenary wears a copy of Eikar's helm: item 38, after the 38 of Eikar
    let helm = item_range(EIKAR, 13);
    let with_helm =
        graft::insert_item(EIKAR, ListKind::Mercenary, &EIKAR[helm.clone()], 105).unwrap();
    let changed = [("Eikar.d2s", Ok(with_helm.clone()))];
    let executed = execute(
        &changed,
        &item("Eikar", 38),
        hash(EIKAR, 13),
        &tab("", 4, None),
    );
    assert_eq!(
        executed.result,
        Ok(stored(hash(EIKAR, 13), StoragePage::Stash, 0, 0))
    );
    let worn = read_d2s(&with_helm).unwrap().merc_items[0]
        .byte_range
        .clone();
    let mut expected = untouched(&changed);
    expected.insert(
        saves("Eikar.d2s"),
        graft::remove_item(&with_helm, ListKind::Mercenary, worn).unwrap(),
    );
    expected.insert(saves("Eikar.d2s.bak"), with_helm);
    expected.insert(
        saves("ModernSharedStashSoftCoreV2.d2i"),
        stash_graft::insert_item(STASH, 3, &in_stash(&EIKAR[helm], 0, 0), 105).unwrap(),
    );
    expected.insert(saves("ModernSharedStashSoftCoreV2.d2i.bak"), STASH.to_vec());
    assert_files(&executed.files, &expected);
    assert_eq!(executed.invalidations, 1);
}

#[tag(integration)]
#[test]
fn an_item_of_a_shared_stash_moves_to_a_character() {
    // Seraph's Hymn to the first free cell of Lydia's inventory
    let hymn = tab_item_range(STASH, 0, 0);
    let executed = execute(
        &[],
        &stash_item(0),
        stash_hash(0, 0),
        &grid("Lydia", StoragePage::Inventory, None),
    );
    assert_eq!(
        executed.result,
        Ok(stored(stash_hash(0, 0), StoragePage::Inventory, 2, 1))
    );
    let in_the_inventory = Placement::Stored {
        page: StoragePage::Inventory,
        x: 2,
        y: 1,
    };
    let placed = place_item(&STASH[hymn.clone()], 105, in_the_inventory).unwrap();
    let mut expected = untouched(&[]);
    expected.insert(
        saves("ModernSharedStashSoftCoreV2.d2i"),
        stash_graft::remove_item(STASH, 0, hymn).unwrap(),
    );
    expected.insert(saves("ModernSharedStashSoftCoreV2.d2i.bak"), STASH.to_vec());
    expected.insert(
        saves("Lydia.d2s"),
        graft::insert_item(LYDIA, ListKind::Character, &placed, 105).unwrap(),
    );
    expected.insert(saves("Lydia.d2s.bak"), LYDIA.to_vec());
    assert_files(&executed.files, &expected);
    assert_eq!(executed.invalidations, 1);
}

#[tag(integration)]
#[test]
fn an_item_of_a_shared_stash_is_equipped_on_a_character_or_its_mercenary() {
    // Seraph's Hymn on TotoI's neck, Harlequin Crest on the head of Lydia's mercenary
    let cases = [
        (0, 0, "TotoI", TOTO, Wearer::Character, Slot::Neck),
        (23, 23, "Lydia", LYDIA, Wearer::Mercenary, Slot::Head),
    ];
    for (number, in_tab, name, save, wearer, slot) in cases {
        let moved = tab_item_range(STASH, 0, in_tab);
        let executed = execute(
            &[],
            &stash_item(number),
            stash_hash(0, in_tab),
            &equip(name, wearer, slot),
        );
        let worn = Placement::Equipped { slot: slot as u8 };
        assert_eq!(
            executed.result.map(|done| done.placement),
            Ok(worn),
            "{name}"
        );
        let placed = place_item(&STASH[moved.clone()], 105, worn).unwrap();
        let list = match wearer {
            Wearer::Character => ListKind::Character,
            Wearer::Mercenary => ListKind::Mercenary,
        };
        let mut expected = untouched(&[]);
        expected.insert(
            saves("ModernSharedStashSoftCoreV2.d2i"),
            stash_graft::remove_item(STASH, 0, moved).unwrap(),
        );
        expected.insert(saves("ModernSharedStashSoftCoreV2.d2i.bak"), STASH.to_vec());
        expected.insert(
            saves(&format!("{name}.d2s")),
            graft::insert_item(save, list, &placed, 105).unwrap(),
        );
        expected.insert(saves(&format!("{name}.d2s.bak")), save.to_vec());
        assert_files(&executed.files, &expected);
        assert_eq!(executed.invalidations, 1);
    }
}

#[tag(integration)]
#[test]
fn an_item_moves_in_its_shared_stash_to_another_tab_or_another_cell() {
    // (scan number, tab index and number in the tab of the item, destination, its tab
    // index and cell): Seraph's Hymn to the empty fourth tab, then to another cell of its
    // own tab; item 68, the first of the tab of index 4, to the first tab
    let cases = [
        (0, 0, 0, 4, 3, None, (0, 0)),
        (0, 0, 0, 1, 0, Some((0, 2)), (0, 2)),
        (68, 4, 0, 1, 0, Some((0, 2)), (0, 2)),
    ];
    for (number, from, in_tab, to, index, cell, (x, y)) in cases {
        let moved = tab_item_range(STASH, from, in_tab);
        let executed = execute(
            &[],
            &stash_item(number),
            stash_hash(from, in_tab),
            &tab("", to, cell),
        );
        assert_eq!(
            executed.result,
            Ok(stored(stash_hash(from, in_tab), StoragePage::Stash, x, y))
        );
        let mut expected = untouched(&[]);
        expected.insert(
            saves("ModernSharedStashSoftCoreV2.d2i"),
            stash_graft::move_item(STASH, from, moved, index, x, y).unwrap(),
        );
        expected.insert(saves("ModernSharedStashSoftCoreV2.d2i.bak"), STASH.to_vec());
        assert_files(&executed.files, &expected);
        assert_eq!(executed.invalidations, 1);
    }
}

#[tag(integration)]
#[test]
fn an_item_moves_to_another_shared_stash_after_a_safety_copy_of_both() {
    let hymn = tab_item_range(STASH, 0, 0);
    let second = [(SECOND_STASH, Ok(STASH.to_vec()))];
    let executed = execute(
        &second,
        &stash_item(0),
        stash_hash(0, 0),
        &second_tab(4, (3, 3)),
    );
    assert_eq!(
        executed.result,
        Ok(stored(stash_hash(0, 0), StoragePage::Stash, 3, 3))
    );
    let mut expected = untouched(&second);
    expected.insert(
        saves("ModernSharedStashSoftCoreV2.d2i"),
        stash_graft::remove_item(STASH, 0, hymn.clone()).unwrap(),
    );
    expected.insert(saves("ModernSharedStashSoftCoreV2.d2i.bak"), STASH.to_vec());
    expected.insert(
        saves(SECOND_STASH),
        stash_graft::insert_item(STASH, 3, &in_stash(&STASH[hymn], 3, 3), 105).unwrap(),
    );
    expected.insert(saves(&format!("{SECOND_STASH}.bak")), STASH.to_vec());
    assert_files(&executed.files, &expected);
    assert_eq!(executed.invalidations, 1);
}

#[tag(integration)]
#[test]
fn a_tab_that_would_outgrow_its_size_is_refused() {
    // the empty fourth tab crowded with copies of Eikar's grand charm, all at (0, 0)
    let charm = &EIKAR[item_range(EIKAR, 0)];
    let (full, size) = crowded(charm);
    let changed = [("ModernSharedStashSoftCoreV2.d2i", Ok(full))];
    let executed = execute(
        &changed,
        &item("Eikar", 0),
        hash(EIKAR, 0),
        &tab("", 4, Some((5, 5))),
    );
    assert_eq!(
        executed.result,
        Err(ItemMoveError::StashGraft(StashGraftError::TabTooLarge {
            tab: 3,
            size: size + charm.len(),
        }))
    );
    assert_files(&executed.files, &untouched(&changed));
    assert_eq!(executed.invalidations, 0);
    // the same tab crowded with copies of Havoc Whorl, which moves from the first tab
    let jewel = &STASH[tab_item_range(STASH, 0, 15)];
    let (full, size) = crowded(jewel);
    let changed = [("ModernSharedStashSoftCoreV2.d2i", Ok(full))];
    let executed = execute(
        &changed,
        &stash_item(15),
        stash_hash(0, 15),
        &tab("", 4, Some((5, 5))),
    );
    assert_eq!(
        executed.result,
        Err(ItemMoveError::StashGraft(StashGraftError::TabTooLarge {
            tab: 3,
            size: size + jewel.len(),
        }))
    );
    assert_files(&executed.files, &untouched(&changed));
    assert_eq!(executed.invalidations, 0);
}

#[tag(integration)]
#[test]
fn an_item_of_a_shared_stash_is_refused_by_a_full_character_list() {
    // Lydia's list filled up to 65535 items with copies of a potion of Eikar's belt
    let lydia = read_d2s(LYDIA).unwrap();
    let span = lydia.item_list.unwrap();
    let potion = &EIKAR[item_range(EIKAR, 11)];
    let filler = potion.repeat(usize::from(u16::MAX) - lydia.items.len());
    let at = span.items.end;
    let mut full = [&LYDIA[..at], &filler, &LYDIA[at..]].concat();
    full[span.count_offset..span.count_offset + 2].copy_from_slice(&u16::MAX.to_le_bytes());
    let changed = [("Lydia.d2s", Ok(full))];
    let executed = execute(
        &changed,
        &stash_item(0),
        stash_hash(0, 0),
        &grid("Lydia", StoragePage::Stash, Some((5, 5))),
    );
    assert_eq!(
        executed.result,
        Err(ItemMoveError::Graft(GraftError::ListFull(
            ListKind::Character
        )))
    );
    assert_files(&executed.files, &untouched(&changed));
    assert_eq!(executed.invalidations, 0);
}

#[tag(integration)]
#[test]
fn an_item_of_a_shared_stash_that_changed_since_it_was_seen_is_not_moved() {
    // Seraph's Hymn seen with the hash of the next item of its tab
    let executed = execute(&[], &stash_item(0), stash_hash(0, 1), &tab("", 4, None));
    assert_eq!(
        executed.result,
        Err(ItemMoveError::ItemChanged(stash_item(0)))
    );
    assert_files(&executed.files, &untouched(&[]));
    assert_eq!(executed.invalidations, 0);
}

#[tag(integration)]
#[test]
fn a_failed_rewrite_of_a_shared_stash_changes_no_save() {
    let executed = execute_with(
        Game(false),
        rewriter(&[]).refusing(Operation::Replace, "saves/ModernSharedStashSoftCoreV2.d2i"),
        &[],
        &item("Eikar", 0),
        hash(EIKAR, 0),
        &tab("", 4, Some((5, 5))),
    );
    assert_eq!(
        executed.result,
        Err(ItemMoveError::Rewrite(RewriteError::Failed {
            step: RewriteStep::Replace,
            file: saves("ModernSharedStashSoftCoreV2.d2i"),
            cause: SaveStoreError::Unwritable {
                path: saves("ModernSharedStashSoftCoreV2.d2i"),
                reason: "refused".to_owned(),
            },
        }))
    );
    // both saves untouched, with their safety copies
    let mut expected = untouched(&[]);
    expected.insert(saves("Eikar.d2s.bak"), EIKAR.to_vec());
    expected.insert(saves("ModernSharedStashSoftCoreV2.d2i.bak"), STASH.to_vec());
    assert_files(&executed.files, &expected);
    assert_eq!(executed.invalidations, 1);
}

#[tag(integration)]
#[test]
fn a_rewritten_shared_stash_must_read_back_tab_by_tab_with_the_expected_items() {
    let file = saves("ModernSharedStashSoftCoreV2.d2i");
    let failed = || {
        Err(ItemMoveError::RewriteCheckFailed {
            file: saves("ModernSharedStashSoftCoreV2.d2i"),
        })
    };
    let without = stash_graft::remove_item(STASH, 0, tab_item_range(STASH, 0, 0)).unwrap();
    let mut expected = tab_lists(STASH);
    expected[0].remove(0);
    assert_eq!(verify_stash_rewrite(&file, &without, &expected), Ok(()));
    // the item is still in the file
    assert_eq!(verify_stash_rewrite(&file, STASH, &expected), failed());
    // the item is in another tab: the same items, but not in the expected tabs
    let elsewhere = stash_graft::move_item(STASH, 0, tab_item_range(STASH, 0, 0), 3, 0, 0).unwrap();
    assert_eq!(verify_stash_rewrite(&file, &elsewhere, &expected), failed());
    // tabs are missing: the file ends inside the first one
    assert_eq!(
        verify_stash_rewrite(&file, &without[..100], &expected),
        failed()
    );
    // the items of a tab cannot be read: the `JM` marker of the first tab broken
    let mut broken = STASH.to_vec();
    broken[64] = b'X';
    let mut nothing_in_the_first = tab_lists(STASH);
    nothing_in_the_first[0].clear();
    assert_eq!(
        verify_stash_rewrite(&file, &broken, &nothing_in_the_first),
        failed()
    );
}

#[tag(integration)]
#[test]
fn a_tab_without_room_for_the_item_is_refused() {
    // the empty fourth tab filled with copies of Havoc Whorl, a jewel of the first tab
    let jewel = &STASH[tab_item_range(STASH, 0, 15)];
    let mut full = STASH.to_vec();
    for x in 0..10 {
        for y in 0..10 {
            let cell = Placement::Stored {
                page: StoragePage::Stash,
                x,
                y,
            };
            let placed = place_item(jewel, 105, cell).unwrap();
            full = stash_graft::insert_item(&full, 3, &placed, 105).unwrap();
        }
    }
    assert_eq!(
        preview(
            store(&[("ModernSharedStashSoftCoreV2.d2i", Ok(full))]),
            &item("Eikar", 0),
            &tab("", 4, None)
        ),
        Err(ItemMoveError::NoRoom)
    );
    // a grand charm, three rows high, from the row 8 of the tab
    assert_eq!(
        preview(store(&[]), &item("Eikar", 0), &tab("", 4, Some((0, 8)))),
        Err(ItemMoveError::Cell(Refusal::OutsideGrid))
    );
}

#[tag(integration)]
#[test]
fn each_rewritten_file_is_read_back_as_its_kind_of_save() {
    let refused = |file: &str| Err(ItemMoveError::RewriteCheckFailed { file: saves(file) });
    // the item still in the file: a character list read as a character
    let mut without_charm = lists(EIKAR);
    without_charm[0].remove(0);
    let character = ItemList::Character(ListKind::Character);
    assert_eq!(
        character.verify(&saves("Eikar.d2s"), EIKAR, &without_charm),
        refused("Eikar.d2s")
    );
    // and a tab read tab by tab
    let mut without_hymn = tab_lists(STASH);
    without_hymn[0].remove(0);
    assert_eq!(
        ItemList::Tab(0).verify(
            &saves("ModernSharedStashSoftCoreV2.d2i"),
            STASH,
            &without_hymn
        ),
        refused("ModernSharedStashSoftCoreV2.d2i")
    );
}
