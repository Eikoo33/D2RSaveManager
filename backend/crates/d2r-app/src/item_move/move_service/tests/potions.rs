//! Tests of the move of a hidden item (a miscellaneous item while the settings hide them, a
//! tome for instance): served for the layouts of its owner, it moves between the grids of
//! the characters like any item, but never to a shared stash; once the settings list the
//! miscellaneous items, it moves to a shared stash like any item. A potion, a compact item
//! (without game identifier), moves only inside its own file, whatever the settings.

use std::path::Path;

use d2r_core::move_buffer::content_hash;
use d2r_core::placement::equipment::{Slot, Wearer};
use d2r_core::placement::{Cell, Refusal};
use d2r_core::scan_labels::Location;
use d2r_game_data::language::Language;
use d2r_save::character::read_d2s;
use d2r_save::graft::{ListKind, move_item};
use d2r_save::item_position::{Placement, StoragePage, place_item};
use d2r_save::stash::read_d2i;
use d2r_save::stash_graft;
use d2r_test_tag::tag;

use super::{
    EIKAR, Game, STASH, assert_files, equip, execute, grid, hash, item, item_range, owner, preview,
    preview_with, store, stored, untouched,
};
use crate::item_move::move_service::{
    Destination, ItemMoveError, MoveService, SeriesMove, SeriesPreview, Target,
};
use crate::save_store::FileMetadata;
use crate::scan::character_scan::scan_character;
use crate::scan::item_id::ItemId;
use crate::scan::item_keys::ItemKeys;
use crate::scan::{Languages, MiscItems, ScanView};
use crate::testing::save_rewriter::FakeRewriter;
use crate::testing::save_store::{FakeStore, SAVES, saves};
use crate::time::timestamp::Timestamp;

/// Eikar's item 11, a Super Healing Potion of his belt.
const POTION: usize = 11;

/// Eikar's item 12, a Tome of Town Portal of his inventory.
const TOME: usize = 12;

/// Number of Eikar's tome in [`with_a_tome_in_the_stash`]: the first item of the fourth tab,
/// after the 68 items of the first three.
const STASH_TOME: usize = 68;

/// Eikar's save, the potion of his belt (item 11) moved to the bottom right cell of his
/// personal stash: it keeps its number.
fn eikar_with_a_potion_in_the_stash() -> Vec<u8> {
    let placement = Placement::Stored {
        page: StoragePage::Stash,
        x: 9,
        y: 9,
    };
    move_item(
        EIKAR,
        ListKind::Character,
        item_range(EIKAR, POTION),
        placement,
    )
    .expect("a potion moved in place")
}

/// The saves, Eikar with a potion in his personal stash.
fn with_the_potion() -> FakeStore {
    store(&[("Eikar.d2s", Ok(eikar_with_a_potion_in_the_stash()))])
}

/// The normal tab `tab` (from 1) of the active shared stash, on its first free cell.
fn shared_tab(tab: u32) -> Destination {
    Destination {
        owner: owner("", "ModernSharedStashSoftCoreV2.d2i"),
        target: Target::StashTab { tab, cell: None },
    }
}

/// The cell (`x`, `y`) of the normal tab `tab` (from 1) of the active shared stash.
fn shared_tab_cell(tab: u32, x: u16, y: u16) -> Destination {
    Destination {
        owner: owner("", "ModernSharedStashSoftCoreV2.d2i"),
        target: Target::StashTab {
            tab,
            cell: Some(Cell { x, y }),
        },
    }
}

#[tag(integration)]
#[test]
fn a_potion_of_a_grid_moves_to_the_grids_of_its_character_only() {
    let saved = eikar_with_a_potion_in_the_stash();
    let potion = item("Eikar", POTION);
    let potion_hash = hash(&saved, POTION);
    assert_eq!(
        preview(
            with_the_potion(),
            &potion,
            &grid("Eikar", StoragePage::Cube, None)
        ),
        Ok(stored(potion_hash, StoragePage::Cube, 0, 0))
    );
    for misc_items in [MiscItems::Hidden, MiscItems::Listed] {
        for destination in [
            grid("Lydia", StoragePage::Stash, Some((5, 5))),
            grid("Lydia", StoragePage::Cube, None),
            shared_tab(4),
        ] {
            assert_eq!(
                preview_with(misc_items, with_the_potion(), &potion, &destination),
                Err(ItemMoveError::CompactItemStaysInFile),
                "{destination:?}"
            );
        }
    }
    assert!(matches!(
        preview(
            with_the_potion(),
            &potion,
            &grid("Eikar", StoragePage::Inventory, None)
        ),
        Ok(moved) if matches!(moved.placement, Placement::Stored { page: StoragePage::Inventory, .. })
    ));
}

#[tag(integration)]
#[test]
fn a_moved_potion_is_served_at_its_new_place_by_the_next_scan() {
    let saved = eikar_with_a_potion_in_the_stash();
    let changed = [("Eikar.d2s", Ok(saved.clone()))];
    let executed = execute(
        &changed,
        &item("Eikar", POTION),
        hash(&saved, POTION),
        &grid("Eikar", StoragePage::Stash, Some((0, 9))),
    );
    assert!(executed.result.is_ok(), "{:?}", executed.result);
    let file = saves("Eikar.d2s");
    let rewritten = &executed.files[&file];
    let character = read_d2s(rewritten).expect("readable");
    let detail = scan_character(
        Ok((&character, rewritten)),
        &file,
        FileMetadata {
            modified: Timestamp::from_millis(0),
            size: 0,
        },
        "",
        &[],
        ScanView {
            languages: Languages {
                ui: Language::En,
                items: Language::En,
            },
            misc_items: MiscItems::Hidden,
            keys: &ItemKeys::default(),
        },
    );
    let places: Vec<_> = detail
        .hidden_items
        .iter()
        .map(|potion| (potion.id.as_str(), potion.location, potion.x, potion.y))
        .collect();
    // the potion, then the two tomes of the inventory
    assert_eq!(
        places,
        [
            ("/Eikar#11", Location::Stash, 0, 9),
            ("298fe2c3", Location::Inventory, 0, 0),
            ("78c17c4d", Location::Inventory, 1, 0)
        ]
    );
    assert!(detail.items.iter().all(|record| record.id != "/Eikar#11"));
}

/// The reference shared stash holding a copy of Eikar's tome on the top left cell of its
/// empty fourth tab.
fn stash_with_a_tome() -> Vec<u8> {
    let cell = Placement::Stored {
        page: StoragePage::Stash,
        x: 0,
        y: 0,
    };
    let tome = place_item(&EIKAR[item_range(EIKAR, TOME)], 105, cell).expect("placed");
    stash_graft::insert_item(STASH, 3, &tome, 105).expect("inserted")
}

/// The saves, the active shared stash being [`stash_with_a_tome`].
fn with_a_tome_in_the_stash() -> FakeStore {
    store(&[("ModernSharedStashSoftCoreV2.d2i", Ok(stash_with_a_tome()))])
}

/// The tome of [`with_a_tome_in_the_stash`].
fn stash_tome() -> ItemId {
    ItemId {
        owner: owner("", "ModernSharedStashSoftCoreV2.d2i"),
        number: STASH_TOME,
    }
}

#[tag(integration)]
#[test]
fn a_hidden_item_does_not_go_to_a_shared_stash() {
    assert_eq!(
        preview(store(&[]), &item("Eikar", TOME), &shared_tab(4)),
        Err(ItemMoveError::HiddenItemToSharedStash)
    );
}

#[tag(integration)]
#[test]
fn a_hidden_item_of_a_shared_stash_leaves_it_but_does_not_move_inside_it() {
    let tome = stash_tome();
    assert_eq!(
        preview(with_a_tome_in_the_stash(), &tome, &shared_tab(1)),
        Err(ItemMoveError::HiddenItemToSharedStash)
    );
    assert!(matches!(
        preview(
            with_a_tome_in_the_stash(),
            &tome,
            &grid("Eikar", StoragePage::Inventory, None)
        ),
        Ok(moved) if matches!(moved.placement, Placement::Stored { page: StoragePage::Inventory, .. })
    ));
}

#[tag(integration)]
#[test]
fn with_the_misc_items_listed_a_hidden_item_goes_to_a_shared_stash() {
    let stash = stash_with_a_tome();
    let tome = read_d2i(&stash)[3].items[0].byte_range.clone();
    // first tab: column 0 free from row 2 to row 5
    assert_eq!(
        preview_with(
            MiscItems::Listed,
            with_a_tome_in_the_stash(),
            &stash_tome(),
            &shared_tab_cell(1, 0, 2)
        ),
        Ok(stored(content_hash(&stash[tome]), StoragePage::Stash, 0, 2))
    );
}

#[tag(integration)]
#[test]
fn a_refused_move_of_a_compact_item_out_of_its_file_writes_nothing() {
    let saved = eikar_with_a_potion_in_the_stash();
    let changed = [("Eikar.d2s", Ok(saved.clone()))];
    let executed = execute(
        &changed,
        &item("Eikar", POTION),
        hash(&saved, POTION),
        &shared_tab(4),
    );
    assert_eq!(executed.result, Err(ItemMoveError::CompactItemStaysInFile));
    assert_files(&executed.files, &untouched(&changed));
    assert_eq!(executed.invalidations, 0);
}

/// The preview of the series of Eikar's items `numbers` to the top left cell of the fourth
/// tab of the active shared stash, Eikar holding a potion in his personal stash, the
/// miscellaneous items `misc_items`.
fn series_to_the_stash(misc_items: MiscItems, numbers: &[usize]) -> SeriesPreview {
    let service = MoveService::new(with_the_potion(), Game(false), FakeRewriter::default(), ());
    let moves: Vec<SeriesMove> = numbers
        .iter()
        .map(|number| SeriesMove {
            item: item("Eikar", *number),
            target: Target::StashTab {
                tab: 4,
                cell: Some(Cell { x: 0, y: 0 }),
            },
        })
        .collect();
    service
        .preview_series(
            Path::new(SAVES),
            misc_items,
            &owner("", "ModernSharedStashSoftCoreV2.d2i"),
            &moves,
        )
        .expect("a readable destination")
}

#[tag(integration)]
#[test]
fn a_hidden_item_of_a_series_to_a_shared_stash_is_refused_and_the_others_are_previewed() {
    let previews = series_to_the_stash(MiscItems::Hidden, &[POTION, TOME, 0]);
    assert_eq!(previews[0], Err(ItemMoveError::CompactItemStaysInFile));
    assert_eq!(previews[1], Err(ItemMoveError::HiddenItemToSharedStash));
    // the refused items take no room: the grand charm goes on the same cell
    assert_eq!(
        previews[2],
        Ok(stored(hash(EIKAR, 0), StoragePage::Stash, 0, 0))
    );
}

#[tag(integration)]
#[test]
fn with_the_misc_items_listed_a_hidden_item_of_a_series_goes_to_a_shared_stash() {
    let previews = series_to_the_stash(MiscItems::Listed, &[POTION, TOME, 0]);
    // a compact item still stays in its file
    assert_eq!(previews[0], Err(ItemMoveError::CompactItemStaysInFile));
    assert_eq!(
        previews[1],
        Ok(stored(hash(EIKAR, TOME), StoragePage::Stash, 0, 0))
    );
    // the tome takes the cell: the grand charm is refused there
    assert_eq!(previews[2], Err(ItemMoveError::Cell(Refusal::Occupied)));
}

#[tag(integration)]
#[test]
fn a_potion_is_not_worn() {
    for wearer in [Wearer::Character, Wearer::Mercenary] {
        let refused = preview(
            with_the_potion(),
            &item("Eikar", POTION),
            &equip("Eikar", wearer, Slot::Belt),
        );
        assert!(
            matches!(refused, Err(ItemMoveError::Equip(_))),
            "{wearer:?}: {refused:?}"
        );
    }
}
