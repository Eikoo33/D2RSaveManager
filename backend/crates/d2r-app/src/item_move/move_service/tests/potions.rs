//! Tests of the move of a potion: served for the layouts of a character, it moves between the
//! grids of the characters like any item, but never to a shared stash, where it would no
//! longer be shown.

use std::path::Path;

use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::language::Language;
use d2r_core::placement::Cell;
use d2r_core::placement::equipment::{Slot, Wearer};
use d2r_core::scan_labels::Location;
use d2r_save::character::read_d2s;
use d2r_save::graft::{ListKind, move_item};
use d2r_save::item_position::{Placement, StoragePage};

use super::{
    EIKAR, Game, assert_files, equip, execute, grid, hash, item, item_range, owner, preview, store,
    stored, untouched,
};
use crate::item_move::move_service::{Destination, ItemMoveError, MoveService, SeriesMove, Target};
use crate::save_store::FileMetadata;
use crate::scan::character_scan::scan_character;
use crate::scan::{Languages, MiscItems, ScanView};
use crate::testing::save_rewriter::FakeRewriter;
use crate::testing::save_store::{FakeStore, SAVES, saves};
use crate::time::timestamp::Timestamp;

/// Eikar's item 11, a Super Healing Potion of his belt.
const POTION: usize = 11;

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
        owner: owner("", "Shared.d2i"),
        target: Target::StashTab { tab, cell: None },
    }
}

#[test]
fn a_potion_of_a_grid_moves_to_the_grids_of_its_character_and_of_another() {
    let saved = eikar_with_a_potion_in_the_stash();
    let potion = item("Eikar", POTION);
    let potion_hash = hash(&saved, POTION);
    assert_eq!(
        preview(
            with_the_potion(),
            &potion,
            &grid("Lydia", StoragePage::Stash, Some((5, 5)))
        ),
        Ok(stored(potion_hash, StoragePage::Stash, 5, 5))
    );
    assert_eq!(
        preview(
            with_the_potion(),
            &potion,
            &grid("Lydia", StoragePage::Cube, None)
        ),
        Ok(stored(potion_hash, StoragePage::Cube, 0, 0))
    );
    assert!(matches!(
        preview(
            with_the_potion(),
            &potion,
            &grid("Eikar", StoragePage::Inventory, None)
        ),
        Ok(moved) if matches!(moved.placement, Placement::Stored { page: StoragePage::Inventory, .. })
    ));
}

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
        &ItemDescriber::game(),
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
            ("/Eikar#12", Location::Inventory, 0, 0),
            ("/Eikar#14", Location::Inventory, 1, 0)
        ]
    );
    assert!(detail.items.iter().all(|record| record.id != "/Eikar#11"));
}

#[test]
fn a_potion_does_not_go_to_a_shared_stash() {
    let potion = item("Eikar", POTION);
    assert_eq!(
        preview(with_the_potion(), &potion, &shared_tab(4)),
        Err(ItemMoveError::PotionToSharedStash)
    );
}

#[test]
fn a_refused_move_of_a_potion_to_a_shared_stash_writes_nothing() {
    let saved = eikar_with_a_potion_in_the_stash();
    let changed = [("Eikar.d2s", Ok(saved.clone()))];
    let executed = execute(
        &changed,
        &item("Eikar", POTION),
        hash(&saved, POTION),
        &shared_tab(4),
    );
    assert_eq!(executed.result, Err(ItemMoveError::PotionToSharedStash));
    assert_files(&executed.files, &untouched(&changed));
    assert_eq!(executed.invalidations, 0);
}

#[test]
fn a_potion_of_a_series_to_a_shared_stash_is_refused_and_the_others_are_previewed() {
    let service = MoveService::new(with_the_potion(), Game(false), FakeRewriter::default(), ());
    let to_tab = |number| SeriesMove {
        item: item("Eikar", number),
        target: Target::StashTab {
            tab: 4,
            cell: Some(Cell { x: 0, y: 0 }),
        },
    };
    let previews = service
        .preview_series(
            Path::new(SAVES),
            &owner("", "Shared.d2i"),
            &[to_tab(POTION), to_tab(0)],
        )
        .expect("a readable destination");
    assert_eq!(previews[0], Err(ItemMoveError::PotionToSharedStash));
    // the refused potion takes no room: the grand charm goes on the same cell
    assert_eq!(
        previews[1],
        Ok(stored(hash(EIKAR, 0), StoragePage::Stash, 0, 0))
    );
}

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
