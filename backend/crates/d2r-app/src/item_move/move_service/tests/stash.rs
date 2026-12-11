//! Tests of the item move from and to the tabs of a shared stash: the reference stash is
//! `Shared.d2i`, active and archived in `Archive`.

use std::ops::Range;

use d2r_core::move_buffer::content_hash;
use d2r_core::placement::equipment::{Slot, Wearer};
use d2r_core::placement::{Cell, Refusal};
use d2r_save::item_position::{Placement, StoragePage, place_item};
use d2r_save::stash::read_d2i;
use d2r_save::stash_graft;

use super::{
    EIKAR, STASH, assert_files, equip, execute, grid, hash, item, owner, preview, store, stored,
    untouched,
};
use crate::item_move::item_id::{ItemId, OwnerId};
use crate::item_move::move_service::{
    Destination, ItemMoveError, MovePreview, RefusedSource, Target,
};
use crate::save_store::SaveStoreError;
use crate::testing::save_store::{FakeStore, saves};

/// The shared stash `Shared.d2i` of the folder `folder`.
fn shared(folder: &str) -> OwnerId {
    owner(folder, "Shared.d2i")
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

#[test]
fn an_item_moves_to_another_shared_stash() {
    let moved = preview(store(&[]), &stash_item(0), &tab("Archive", 4, Some((3, 3))));
    assert_eq!(
        moved,
        Ok(stored(stash_hash(0, 0), StoragePage::Stash, 3, 3))
    );
}

#[test]
fn a_stack_of_the_materials_tab_is_not_moved() {
    // item 106, the first stack of the materials tab
    assert_eq!(
        preview(store(&[]), &stash_item(106), &tab("", 4, None)),
        Err(ItemMoveError::SourceNotAllowed(RefusedSource::MaterialsTab))
    );
}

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
            store(&[("Shared.d2i", Ok(old_tab))]),
            &item("Eikar", 0),
            &tab("", 4, None)
        ),
        Err(ItemMoveError::VersionMismatch {
            source_version: 105,
            destination: 99
        })
    );
}

#[test]
fn a_shared_stash_with_a_reading_error_is_refused_whole() {
    // the `JM` marker of the list of the first tab, right after its header
    let mut broken = STASH.to_vec();
    broken[64] = b'X';
    let error = read_d2i(&broken)[0].error.clone().unwrap();
    let unreadable = || {
        Err(ItemMoveError::Unreadable {
            file: saves("Shared.d2i"),
            error: error.clone(),
        })
    };
    let changed = [("Shared.d2i", Ok(broken.clone()))];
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

#[test]
fn a_shared_stash_of_an_invalid_or_missing_folder_is_not_found() {
    let to_an_invalid_folder = tab("Arch:ive", 1, None);
    assert_eq!(
        preview(store(&[]), &item("Eikar", 0), &to_an_invalid_folder),
        Err(ItemMoveError::StashNotFound(shared("Arch:ive")))
    );
    assert_eq!(
        preview(store(&[]), &item("Eikar", 0), &tab("Missing", 1, None)),
        Err(ItemMoveError::Store(SaveStoreError::Unlistable {
            folder: saves("Missing"),
            reason: "absent".to_owned(),
        }))
    );
}

#[test]
fn a_move_from_or_to_a_shared_stash_is_not_written_yet() {
    let from_the_stash = execute(
        &[],
        &stash_item(0),
        stash_hash(0, 0),
        &grid("Lydia", StoragePage::Stash, None),
    );
    let to_the_stash = execute(&[], &item("Eikar", 0), hash(EIKAR, 0), &tab("", 4, None));
    for refused in [from_the_stash, to_the_stash] {
        assert_eq!(refused.result, Err(ItemMoveError::StashNotWritable));
        assert_files(&refused.files, &untouched(&[]));
        assert_eq!(refused.invalidations, 0);
    }
}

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
            store(&[("Shared.d2i", Ok(full))]),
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
