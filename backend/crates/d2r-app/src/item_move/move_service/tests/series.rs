//! Tests of the preview of a series of moves to one owner: each accepted move is placed after
//! the previous ones, as the series of single moves will place it, and a refused move takes no
//! room.

use std::path::Path;

use d2r_core::placement::equipment::{EquipRefusal, EquipWarning, Slot, Wearer};
use d2r_core::placement::{Cell, Refusal};
use d2r_save::graft::{ListKind, insert_item};
use d2r_save::item_position::{Placement, StoragePage, place_item};
use d2r_test_tag::tag;

use super::{
    EIKAR, Game, LYDIA, TOTO, equip, hash, item, item_range, owner, preview, store, stored,
    with_page,
};
use crate::item_move::move_service::{
    ItemMoveError, MovePreview, MoveService, SeriesMove, SeriesPreview, Target,
};
use crate::save_store::SaveStoreError;
use crate::scan::MiscItems;
use crate::scan::item_id::{ItemId, OwnerId};
use crate::testing::save_rewriter::FakeRewriter;
use crate::testing::save_store::{FakeStore, SAVES, saves};
use d2r_game_data::game_kind::GameKind;

/// The preview of the series `moves` to the save of `owner`, on the saves of `store`, the game
/// stopped.
fn series(
    store: FakeStore,
    owner: &OwnerId,
    moves: &[SeriesMove],
) -> Result<SeriesPreview, ItemMoveError> {
    MoveService::new(store, Game(false), FakeRewriter::default(), ()).preview_series(
        Path::new(SAVES),
        MiscItems::Hidden,
        owner,
        moves,
    )
}

/// The active character `name`.
fn character(name: &str) -> OwnerId {
    owner("", name)
}

/// The move of `item` to the grid `page`, on `cell` or the first free cell.
fn to_grid(item: ItemId, page: StoragePage, cell: Option<(u16, u16)>) -> SeriesMove {
    SeriesMove {
        item,
        target: Target::Grid {
            page,
            cell: cell.map(|(x, y)| Cell { x, y }),
        },
    }
}

/// The move of `item` to the slot `slot` of `wearer`.
fn to_slot(item: ItemId, wearer: Wearer, slot: Slot) -> SeriesMove {
    SeriesMove {
        item,
        target: Target::Equip { wearer, slot },
    }
}

/// The move of `item` to the first free slot of `wearer` that takes it.
fn to_free_slot(item: ItemId, wearer: Wearer) -> SeriesMove {
    SeriesMove {
        item,
        target: Target::FreeSlot { wearer },
    }
}

/// The move of `item` to the normal tab `tab` (from 1) of a shared stash, on its first free
/// cell.
fn to_tab(item: ItemId, tab: u32) -> SeriesMove {
    SeriesMove {
        item,
        target: Target::StashTab { tab, cell: None },
    }
}

/// The item of hash `item_hash` in Lydia's inventory, at column `x` and row `y`.
fn in_inventory(item_hash: u64, x: u8, y: u8) -> Result<MovePreview, ItemMoveError> {
    Ok(stored(item_hash, StoragePage::Inventory, x, y))
}

// Lydia's inventory, ten columns by four rows: columns 0 and 1 full, the key on the top cell
// of column 2, a grand charm on the top three cells of columns 3 to 8, a small charm on the
// bottom cell of columns 3 to 9. Free: column 2 from row 1, column 9 down to row 2.

#[tag(integration)]
#[test]
fn each_item_of_a_series_goes_after_the_previous_ones() {
    // Eikar's grand charms Flame Rift (0), Shimmering (8) and Gheed's Fortune (7), one
    // column by three rows, and a small charm (1); Radament's Sphere of TotoI, two columns
    // by four rows; Lydia already has a Gheed's Fortune in her inventory
    let moves = [
        to_grid(item("Eikar", 0), StoragePage::Inventory, None),
        to_grid(item("TotoI", 27), StoragePage::Inventory, None),
        to_grid(item("Eikar", 8), StoragePage::Inventory, None),
        to_grid(item("Eikar", 7), StoragePage::Inventory, None),
        to_grid(item("Eikar", 1), StoragePage::Inventory, None),
    ];
    assert_eq!(
        series(store(&[]), &character("Lydia"), &moves),
        Ok(vec![
            in_inventory(hash(EIKAR, 0), 2, 1),
            Err(ItemMoveError::NoRoom),
            in_inventory(hash(EIKAR, 8), 9, 0),
            Err(ItemMoveError::UniqueCharmAlreadyInInventory(
                359,
                GameKind::Warlock
            )),
            Err(ItemMoveError::NoRoom),
        ])
    );
}

#[tag(integration)]
#[test]
fn a_refused_item_takes_no_room_and_does_not_stop_the_series() {
    let moves = [
        // the key lies on (2, 0): the chosen cell is refused, and stays free below the key
        to_grid(item("Eikar", 0), StoragePage::Inventory, Some((2, 0))),
        to_grid(item("Eikar", 99), StoragePage::Inventory, None),
        to_grid(item("MuleItemIII", 16), StoragePage::Inventory, None),
        to_grid(item("Nobody", 0), StoragePage::Inventory, None),
        to_grid(item("Eikar", 8), StoragePage::Inventory, None),
    ];
    assert_eq!(
        series(store(&[]), &character("Lydia"), &moves),
        Ok(vec![
            Err(ItemMoveError::Cell(Refusal::Occupied)),
            Err(ItemMoveError::ItemNotFound(item("Eikar", 99))),
            Err(ItemMoveError::VersionMismatch {
                source_version: 99,
                destination: 105,
            }),
            Err(ItemMoveError::CharacterNotFound(character("Nobody"))),
            in_inventory(hash(EIKAR, 8), 2, 1),
        ])
    );
}

#[tag(integration)]
#[test]
fn the_horadric_cube_of_a_series_stays_with_its_character_and_out_of_itself() {
    // Eikar's cube (item 17) refused by Lydia, and by the cube of Eikar, taking no room
    let to_lydia = [
        to_grid(item("Eikar", 17), StoragePage::Inventory, None),
        to_grid(item("Eikar", 0), StoragePage::Inventory, None),
    ];
    assert_eq!(
        series(store(&[]), &character("Lydia"), &to_lydia),
        Ok(vec![
            Err(ItemMoveError::CubeLeavesCharacter),
            in_inventory(hash(EIKAR, 0), 2, 1),
        ])
    );
    let in_eikar = [
        to_grid(item("Eikar", 17), StoragePage::Cube, None),
        to_grid(item("Eikar", 17), StoragePage::Stash, Some((0, 0))),
    ];
    let previews = series(store(&[]), &character("Eikar"), &in_eikar).unwrap();
    assert_eq!(previews[0], Err(ItemMoveError::CubeIntoItself));
    assert!(previews[1].is_ok(), "{:?}", previews[1]);
}

#[tag(integration)]
#[test]
fn a_chosen_cell_replaces_the_first_free_one_and_is_taken_for_the_next_items() {
    let moves = [
        to_grid(item("Eikar", 0), StoragePage::Inventory, Some((9, 0))),
        to_grid(item("Eikar", 8), StoragePage::Inventory, None),
        to_grid(item("Eikar", 1), StoragePage::Inventory, Some((9, 1))),
    ];
    assert_eq!(
        series(store(&[]), &character("Lydia"), &moves),
        Ok(vec![
            in_inventory(hash(EIKAR, 0), 9, 0),
            in_inventory(hash(EIKAR, 8), 2, 1),
            Err(ItemMoveError::Cell(Refusal::Occupied)),
        ])
    );
}

#[tag(integration)]
#[test]
fn each_grid_of_a_character_counts_the_items_placed_before_in_it() {
    // Lydia's cube, three columns by four rows, is empty
    let to_cube = |number| to_grid(item("Eikar", number), StoragePage::Cube, None);
    assert_eq!(
        series(store(&[]), &character("Lydia"), &[to_cube(0), to_cube(7)]),
        Ok(vec![
            Ok(stored(hash(EIKAR, 0), StoragePage::Cube, 0, 0)),
            Ok(stored(hash(EIKAR, 7), StoragePage::Cube, 1, 0)),
        ])
    );
    // the first column of Eikar's personal stash is empty
    let to_stash = |number| to_grid(item("Lydia", number), StoragePage::Stash, None);
    assert_eq!(
        series(
            store(&[]),
            &character("Eikar"),
            &[to_stash(14), to_stash(15)]
        ),
        Ok(vec![
            Ok(stored(hash(LYDIA, 14), StoragePage::Stash, 0, 0)),
            Ok(stored(hash(LYDIA, 15), StoragePage::Stash, 0, 3)),
        ])
    );
}

#[tag(integration)]
#[test]
fn inside_the_destination_file_each_item_leaves_its_own_cells_for_the_next_ones() {
    // Lydia's grand charms of columns 5, 6 and 7: the first goes below the key, the second
    // to the column the first left, the third to the column the second left
    let moves = [
        to_grid(item("Lydia", 14), StoragePage::Inventory, None),
        to_grid(item("Lydia", 15), StoragePage::Inventory, None),
        to_grid(item("Lydia", 16), StoragePage::Inventory, None),
    ];
    assert_eq!(
        series(store(&[]), &character("Lydia"), &moves),
        Ok(vec![
            in_inventory(hash(LYDIA, 14), 2, 1),
            in_inventory(hash(LYDIA, 15), 5, 0),
            in_inventory(hash(LYDIA, 16), 6, 0),
        ])
    );
}

#[tag(integration)]
#[test]
fn each_item_of_a_series_goes_after_the_previous_ones_in_a_tab_of_a_shared_stash() {
    // the fourth normal tab is empty
    let moves = [to_tab(item("Eikar", 0), 4), to_tab(item("Eikar", 7), 4)];
    assert_eq!(
        series(
            store(&[]),
            &owner("", "ModernSharedStashSoftCoreV2.d2i"),
            &moves
        ),
        Ok(vec![
            Ok(stored(hash(EIKAR, 0), StoragePage::Stash, 0, 0)),
            Ok(stored(hash(EIKAR, 7), StoragePage::Stash, 0, 3)),
        ])
    );
}

#[tag(integration)]
#[test]
fn an_equipped_item_takes_its_slot_for_the_next_items_even_with_warnings() {
    // TotoI, a necromancer of level 1, wears nothing; Eikar's Stone Grip requires a higher
    // level, so its equipment comes with a warning
    let stone_grip = preview(
        store(&[]),
        &item("Eikar", 20),
        &equip("TotoI", Wearer::Character, Slot::RightRing),
    );
    assert!(
        stone_grip
            .as_ref()
            .is_ok_and(|preview| !preview.warnings.is_empty()),
        "{stone_grip:?}"
    );
    // Lydia's rings Death Hold (22) and Raven Frost (23)
    let raven_frost = preview(
        store(&[]),
        &item("Lydia", 23),
        &equip("TotoI", Wearer::Character, Slot::LeftRing),
    );
    let moves = [
        to_slot(item("Eikar", 20), Wearer::Character, Slot::RightRing),
        to_slot(item("Lydia", 22), Wearer::Character, Slot::RightRing),
        to_slot(item("Lydia", 23), Wearer::Character, Slot::LeftRing),
    ];
    assert_eq!(
        series(store(&[]), &character("TotoI"), &moves),
        Ok(vec![
            stone_grip,
            Err(ItemMoveError::Equip(EquipRefusal::SlotTaken)),
            raven_frost,
        ])
    );
}

#[tag(integration)]
#[test]
fn the_hands_of_a_series_follow_the_rules_of_the_game() {
    // Lydia's bow Ice (50), two-handed, then her shield Lidless Wall (47), for TotoI: the
    // shield is refused as it would be once the bow is equipped
    let bow = item_range(LYDIA, 50);
    let placed = place_item(&LYDIA[bow], 105, Placement::Equipped { slot: 4 }).unwrap();
    let toto_with_the_bow = insert_item(TOTO, ListKind::Character, &placed, 105).unwrap();
    let shield_after_the_bow = preview(
        store(&[("TotoI.d2s", Ok(toto_with_the_bow))]),
        &item("Lydia", 47),
        &equip("TotoI", Wearer::Character, Slot::LeftHand),
    );
    assert_eq!(
        shield_after_the_bow,
        Err(ItemMoveError::Equip(EquipRefusal::NeedsBothHands))
    );
    let bow_alone = preview(
        store(&[]),
        &item("Lydia", 50),
        &equip("TotoI", Wearer::Character, Slot::RightHand),
    );
    assert!(bow_alone.is_ok(), "{bow_alone:?}");
    let moves = [
        to_slot(item("Lydia", 50), Wearer::Character, Slot::RightHand),
        to_slot(item("Lydia", 47), Wearer::Character, Slot::LeftHand),
    ];
    assert_eq!(
        series(store(&[]), &character("TotoI"), &moves),
        Ok(vec![bow_alone, shield_after_the_bow])
    );
}

#[tag(integration)]
#[test]
fn an_item_equipped_on_the_mercenary_takes_its_slot_for_the_next_items() {
    // Eikar's Harlequin Crest, then the one of the first tab of the shared stash (item 23),
    // on the free head of Lydia's mercenary
    let moves = [
        to_slot(item("Eikar", 13), Wearer::Mercenary, Slot::Head),
        to_slot(
            ItemId {
                owner: owner("", "ModernSharedStashSoftCoreV2.d2i"),
                number: 23,
            },
            Wearer::Mercenary,
            Slot::Head,
        ),
    ];
    assert_eq!(
        series(store(&[]), &character("Lydia"), &moves),
        Ok(vec![
            Ok(MovePreview {
                placement: Placement::Equipped { slot: 1 },
                warnings: Vec::new(),
                item_hash: hash(EIKAR, 13),
            }),
            Err(ItemMoveError::Equip(EquipRefusal::SlotTaken)),
        ])
    );
}

#[tag(integration)]
#[test]
fn each_item_without_a_slot_goes_to_the_first_free_slot_that_takes_it() {
    // TotoI wears nothing: Stone Grip (Eikar 20) on the right ring, Death Hold (Lydia 22) on
    // the left one, then no ring slot is left for Raven Frost (Lydia 23)
    let on_slot = |item, slot| preview(store(&[]), &item, &equip("TotoI", Wearer::Character, slot));
    let moves = [
        to_free_slot(item("Eikar", 20), Wearer::Character),
        to_free_slot(item("Lydia", 22), Wearer::Character),
        to_free_slot(item("Lydia", 23), Wearer::Character),
    ];
    assert_eq!(
        series(store(&[]), &character("TotoI"), &moves),
        Ok(vec![
            on_slot(item("Eikar", 20), Slot::RightRing),
            on_slot(item("Lydia", 22), Slot::LeftRing),
            Err(ItemMoveError::Equip(EquipRefusal::SlotTaken)),
        ])
    );
}

#[tag(integration)]
#[test]
fn a_two_handed_weapon_without_a_slot_skips_the_hands_the_rules_refuse() {
    // Lydia's shield Lidless Wall (47) takes TotoI's right hand; her bow Ice (50), two-handed,
    // cannot go next to it and goes to the other weapon set
    let moves = [
        to_free_slot(item("Lydia", 47), Wearer::Character),
        to_free_slot(item("Lydia", 50), Wearer::Character),
    ];
    assert_eq!(
        series(store(&[]), &character("TotoI"), &moves),
        Ok(vec![
            preview(
                store(&[]),
                &item("Lydia", 47),
                &equip("TotoI", Wearer::Character, Slot::RightHand)
            ),
            preview(
                store(&[]),
                &item("Lydia", 50),
                &equip("TotoI", Wearer::Character, Slot::RightHandSwap)
            ),
        ])
    );
}

#[tag(integration)]
#[test]
fn the_mercenary_gets_only_the_free_slots_its_rules_allow() {
    // Eikar's Harlequin Crest on the free head of Lydia's desert mercenary; the one of the
    // first tab of the shared stash (item 23) finds the head taken; Eikar's amulet goes on
    // no slot of a mercenary
    let moves = [
        to_free_slot(item("Eikar", 13), Wearer::Mercenary),
        to_free_slot(
            ItemId {
                owner: owner("", "ModernSharedStashSoftCoreV2.d2i"),
                number: 23,
            },
            Wearer::Mercenary,
        ),
        to_free_slot(item("Eikar", 16), Wearer::Mercenary),
    ];
    assert_eq!(
        series(store(&[]), &character("Lydia"), &moves),
        Ok(vec![
            Ok(MovePreview {
                placement: Placement::Equipped { slot: 1 },
                warnings: Vec::new(),
                item_hash: hash(EIKAR, 13),
            }),
            Err(ItemMoveError::Equip(EquipRefusal::SlotTaken)),
            Err(ItemMoveError::Equip(EquipRefusal::MercenaryCannotUse)),
        ])
    );
}

#[tag(integration)]
#[test]
fn a_free_slot_is_checked_against_the_version_of_the_destination() {
    let moves = [to_free_slot(item("MuleItemIII", 16), Wearer::Character)];
    assert_eq!(
        series(store(&[]), &character("Lydia"), &moves),
        Ok(vec![Err(ItemMoveError::VersionMismatch {
            source_version: 99,
            destination: 105,
        })])
    );
}

#[tag(integration)]
#[test]
fn a_series_is_refused_as_a_whole_while_the_game_runs() {
    let service = MoveService::new(store(&[]), Game(true), FakeRewriter::default(), ());
    let moves = [to_grid(item("Eikar", 0), StoragePage::Inventory, None)];
    assert_eq!(
        service.preview_series(
            Path::new(SAVES),
            MiscItems::Hidden,
            &character("Lydia"),
            &moves
        ),
        Err(ItemMoveError::GameRunning)
    );
}

#[tag(integration)]
#[test]
fn a_series_to_an_owner_without_a_readable_save_is_refused_as_a_whole() {
    let moves = [to_grid(item("Eikar", 0), StoragePage::Inventory, None)];
    assert_eq!(
        series(store(&[]), &character("Nobody"), &moves),
        Err(ItemMoveError::CharacterNotFound(character("Nobody")))
    );
    assert_eq!(
        series(
            store(&[]),
            &owner("Missing", "ModernSharedStashSoftCoreV2.d2i"),
            &moves
        ),
        Err(ItemMoveError::StashNotFound(owner(
            "Missing",
            "ModernSharedStashSoftCoreV2.d2i"
        )))
    );
    assert_eq!(
        series(
            store(&[("Lydia.d2s", Err("locked"))]),
            &character("Lydia"),
            &moves
        ),
        Err(ItemMoveError::Store(SaveStoreError::Unreadable {
            file: saves("Lydia.d2s"),
            reason: "locked".to_owned(),
        }))
    );
}

#[tag(integration)]
#[test]
fn a_source_that_cannot_be_read_refuses_its_item_only() {
    let moves = [
        to_grid(item("Eikar", 0), StoragePage::Inventory, None),
        to_grid(item("Eikar", 7), StoragePage::Inventory, None),
        to_grid(item("TotoI", 22), StoragePage::Inventory, None),
    ];
    assert_eq!(
        series(
            store(&[("Eikar.d2s", Err("locked"))]),
            &character("Lydia"),
            &moves
        ),
        Ok(vec![
            Err(ItemMoveError::Store(SaveStoreError::Unreadable {
                file: saves("Eikar.d2s"),
                reason: "locked".to_owned(),
            })),
            Err(ItemMoveError::Store(SaveStoreError::Unreadable {
                file: saves("Eikar.d2s"),
                reason: "locked".to_owned(),
            })),
            in_inventory(hash(TOTO, 22), 2, 1),
        ])
    );
}

#[tag(integration)]
#[test]
fn the_unique_charms_placed_by_a_series_count_and_those_it_takes_out_free_the_inventory() {
    // the Hellfire Torches of the shared stash (tab 1: items 38 to 40) to Lydia, who has none
    // (her Gheed's Fortune put in her personal stash)
    let lydia = with_page(LYDIA, 18, 4);
    let stash_item = |number| ItemId {
        owner: owner("", "ModernSharedStashSoftCoreV2.d2i"),
        number,
    };
    let moves = [
        to_grid(stash_item(38), StoragePage::Inventory, None),
        to_grid(stash_item(39), StoragePage::Inventory, None),
        to_grid(stash_item(40), StoragePage::Stash, None),
    ];
    let previews = series(
        store(&[("Lydia.d2s", Ok(lydia))]),
        &character("Lydia"),
        &moves,
    )
    .unwrap();
    assert!(previews[0].is_ok(), "{:?}", previews[0]);
    assert_eq!(
        previews[1],
        Err(ItemMoveError::UniqueCharmAlreadyInInventory(
            400,
            GameKind::Warlock
        ))
    );
    assert!(previews[2].is_ok(), "{:?}", previews[2]);
    // Lydia's Gheed's Fortune (18) leaves her inventory: Eikar's (7) takes its place
    let moves = [
        to_grid(item("Lydia", 18), StoragePage::Stash, None),
        to_grid(item("Eikar", 7), StoragePage::Inventory, None),
    ];
    let previews = series(store(&[]), &character("Lydia"), &moves).unwrap();
    assert!(previews.iter().all(Result::is_ok), "{previews:?}");
}

#[tag(integration)]
#[test]
fn a_charm_that_leaves_the_inventory_no_longer_raises_the_next_items_of_the_series() {
    // Lydia's small charm of +2 strength goes to her stash, then her Wizardspike (strength 38)
    // goes back to slot 11: her strength is 29, 30 with the other charm (+1) of her inventory
    let previews = series(
        store(&[]),
        &character("Lydia"),
        &[
            to_grid(item("Lydia", 46), StoragePage::Stash, None),
            to_slot(item("Lydia", 48), Wearer::Character, Slot::RightHandSwap),
        ],
    )
    .expect("a series");
    assert_eq!(
        previews[1],
        Ok(MovePreview {
            placement: Placement::Equipped { slot: 11 },
            warnings: vec![EquipWarning::Strength {
                required: 38,
                actual: 30,
                base: 29
            }],
            item_hash: hash(LYDIA, 48),
        })
    );
}

// TotoI's inventory, ten columns by four rows, is full: with some of its items put in its
// personal stash, the cells they took are free.

#[tag(integration)]
#[test]
fn a_larger_item_left_without_room_by_the_series_order_takes_the_larger_room() {
    // TotoI's items 30, two columns by four rows, and 17, two by three, out of the inventory:
    // Lydia's armour (13), two by three, first in the series, would take the larger room on
    // the first free cell, leaving none to her javelin (42), two by four
    let toto = with_page(&with_page(TOTO, 30, 4), 17, 4);
    let moves = [
        to_grid(item("Lydia", 13), StoragePage::Inventory, None),
        to_grid(item("Lydia", 42), StoragePage::Inventory, None),
    ];
    assert_eq!(
        series(
            store(&[("TotoI.d2s", Ok(toto))]),
            &character("TotoI"),
            &moves
        ),
        Ok(vec![
            Ok(stored(hash(LYDIA, 13), StoragePage::Inventory, 2, 0)),
            Ok(stored(hash(LYDIA, 42), StoragePage::Inventory, 0, 0)),
        ])
    );
}

#[tag(integration)]
#[test]
fn the_search_fits_the_most_items_the_first_free_cells_left_out() {
    // TotoI's items 17, two columns by three rows, and 22, one by three, out of the
    // inventory: Eikar's grand charm (0), one by three, on the first free cell would leave no
    // room to Lydia's belt (6), two by one; her javelin (42), two by four, never fits; her
    // ring (22) and Eikar's cube (17) take no cell of the inventory
    let toto = with_page(&with_page(TOTO, 17, 4), 22, 4);
    let moves = [
        to_slot(item("Lydia", 22), Wearer::Character, Slot::RightRing),
        to_grid(item("Eikar", 0), StoragePage::Inventory, None),
        to_grid(item("Eikar", 17), StoragePage::Inventory, None),
        to_grid(item("Lydia", 6), StoragePage::Inventory, None),
        to_grid(item("Lydia", 42), StoragePage::Inventory, None),
    ];
    let store = || store(&[("TotoI.d2s", Ok(toto.clone()))]);
    assert_eq!(
        series(store(), &character("TotoI"), &moves),
        Ok(vec![
            preview(
                store(),
                &item("Lydia", 22),
                &equip("TotoI", Wearer::Character, Slot::RightRing)
            ),
            Ok(stored(hash(EIKAR, 0), StoragePage::Inventory, 8, 0)),
            Err(ItemMoveError::CubeLeavesCharacter),
            Ok(stored(hash(LYDIA, 6), StoragePage::Inventory, 2, 0)),
            Err(ItemMoveError::NoRoom),
        ])
    );
}

#[tag(integration)]
#[test]
fn an_item_moved_inside_the_destination_keeps_its_cell_and_its_former_cells_stay_taken() {
    // TotoI's items 30, two columns by four rows, and 17, two by three, out of the inventory:
    // its own item 22, one by three, goes to the first free cell (0, 0) and stays there, so
    // that Lydia's javelin (42), two by four, finds no room
    let toto = with_page(&with_page(TOTO, 30, 4), 17, 4);
    let moves = [
        to_grid(item("TotoI", 22), StoragePage::Inventory, None),
        to_grid(item("Lydia", 42), StoragePage::Inventory, None),
    ];
    assert_eq!(
        series(
            store(&[("TotoI.d2s", Ok(toto))]),
            &character("TotoI"),
            &moves
        ),
        Ok(vec![
            Ok(stored(hash(TOTO, 22), StoragePage::Inventory, 0, 0)),
            Err(ItemMoveError::NoRoom),
        ])
    );
}

#[tag(integration)]
#[test]
fn the_cells_an_item_of_the_destination_leaves_before_the_arriving_items_are_free_to_the_search() {
    // TotoI's items 30, two columns by four rows, and 17, two by three, out of the inventory:
    // its own grand charm 22, one by three, moves first from column 8 to (2, 0); Eikar's grand
    // charms Flame Rift (0) and Shimmering (8), one by three, on the first free cells, would
    // leave no room to Lydia's armour (13), two by three, but the column 8 the grand charm 22
    // left is free to the search
    let toto = with_page(&with_page(TOTO, 30, 4), 17, 4);
    let moves = [
        to_grid(item("TotoI", 22), StoragePage::Inventory, Some((2, 0))),
        to_grid(item("Eikar", 0), StoragePage::Inventory, None),
        to_grid(item("Eikar", 8), StoragePage::Inventory, None),
        to_grid(item("Lydia", 13), StoragePage::Inventory, None),
    ];
    let previews = series(
        store(&[("TotoI.d2s", Ok(toto))]),
        &character("TotoI"),
        &moves,
    );
    assert_eq!(
        previews,
        Ok(vec![
            Ok(stored(hash(TOTO, 22), StoragePage::Inventory, 2, 0)),
            Ok(stored(hash(EIKAR, 0), StoragePage::Inventory, 3, 0)),
            Ok(stored(hash(EIKAR, 8), StoragePage::Inventory, 8, 0)),
            Ok(stored(hash(LYDIA, 13), StoragePage::Inventory, 0, 0)),
        ])
    );
}

#[tag(integration)]
#[test]
fn the_cells_an_item_of_the_destination_leaves_after_an_arriving_item_stay_taken_to_the_search() {
    // the same series, the grand charm 22 moving after Eikar's Flame Rift: the column 8 it
    // leaves stays taken, and Lydia's armour finds no room
    let toto = with_page(&with_page(TOTO, 30, 4), 17, 4);
    let moves = [
        to_grid(item("Eikar", 0), StoragePage::Inventory, None),
        to_grid(item("TotoI", 22), StoragePage::Inventory, Some((2, 0))),
        to_grid(item("Eikar", 8), StoragePage::Inventory, None),
        to_grid(item("Lydia", 13), StoragePage::Inventory, None),
    ];
    let previews = series(
        store(&[("TotoI.d2s", Ok(toto))]),
        &character("TotoI"),
        &moves,
    );
    assert_eq!(
        previews,
        Ok(vec![
            Ok(stored(hash(EIKAR, 0), StoragePage::Inventory, 0, 0)),
            Ok(stored(hash(TOTO, 22), StoragePage::Inventory, 2, 0)),
            Ok(stored(hash(EIKAR, 8), StoragePage::Inventory, 1, 0)),
            Err(ItemMoveError::NoRoom),
        ])
    );
}
