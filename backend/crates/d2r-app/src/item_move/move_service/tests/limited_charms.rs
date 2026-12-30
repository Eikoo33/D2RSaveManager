//! Tests of the unique charms an inventory holds one of per `carry1` group (here Gheed's
//! Fortune): the inventory of the destination refuses a second one, the other grids do not.

use d2r_save::item_position::StoragePage;
use d2r_test_tag::tag;

use super::{
    EIKAR, LYDIA, Target, assert_files, execute, grid, hash, item, owner, preview, store,
    untouched, with_page,
};
use crate::item_move::move_service::{Destination, ItemMoveError};
use crate::scan::item_id::ItemId;
use d2r_game_data::game_kind::GameKind;

/// `*ID` of Gheed's Fortune in `uniqueitems.txt`.
const GHEED: u16 = 359;

/// Eikar's Gheed's Fortune, in his inventory; Lydia has one in hers (item 18).
fn eikars_gheed() -> ItemId {
    item("Eikar", 7)
}

/// The item `number` of the active owner `name`.
fn owner_item(name: &str, number: usize) -> ItemId {
    ItemId {
        owner: owner("", name),
        number,
    }
}

#[tag(integration)]
#[test]
fn an_inventory_that_holds_the_unique_charm_refuses_a_second_one() {
    assert_eq!(
        preview(
            store(&[]),
            &eikars_gheed(),
            &grid("Lydia", StoragePage::Inventory, None)
        ),
        Err(ItemMoveError::UniqueCharmAlreadyInInventory(
            GHEED,
            GameKind::Warlock
        ))
    );
    // the Gheed's Fortune of the shared stash (tab 4), to Eikar's inventory
    assert_eq!(
        preview(
            store(&[]),
            &owner_item("ModernSharedStashSoftCoreV2.d2i", 104),
            &grid("Eikar", StoragePage::Inventory, Some((0, 0)))
        )
        .map(|_| ()),
        Err(ItemMoveError::UniqueCharmAlreadyInInventory(
            GHEED,
            GameKind::Warlock
        ))
    );
}

#[tag(integration)]
#[test]
fn the_unique_charm_goes_to_any_other_grid() {
    // Lydia's stash and cube are not limited
    for destination in [
        grid("Lydia", StoragePage::Stash, None),
        grid("Lydia", StoragePage::Cube, None),
    ] {
        let moved = preview(store(&[]), &eikars_gheed(), &destination);
        assert!(moved.is_ok(), "{destination:?}: {moved:?}");
    }
    // a shared stash is not limited: the tab 4 holds a Gheed's Fortune
    let to_tab = Destination {
        owner: owner("", "ModernSharedStashSoftCoreV2.d2i"),
        target: Target::StashTab { tab: 4, cell: None },
    };
    let moved = preview(store(&[]), &eikars_gheed(), &to_tab);
    assert!(moved.is_ok(), "{moved:?}");
}

#[tag(integration)]
#[test]
fn a_unique_charm_in_the_stash_or_the_cube_does_not_count() {
    // an inventory without Gheed's Fortune takes one: Lydia's Gheed's Fortune put in her personal stash (page 4), then in her cube (page 3)
    for page in [4, 3] {
        let lydia = with_page(LYDIA, 18, page);
        let moved = preview(
            store(&[("Lydia.d2s", Ok(lydia))]),
            &eikars_gheed(),
            &grid("Lydia", StoragePage::Inventory, None),
        );
        assert!(moved.is_ok(), "{page}: {moved:?}");
    }
}

#[tag(integration)]
#[test]
fn the_unique_charm_moves_inside_its_own_inventory() {
    let moved = preview(
        store(&[]),
        &item("Lydia", 18),
        &grid("Lydia", StoragePage::Inventory, None),
    );
    assert!(moved.is_ok(), "{moved:?}");
}

#[tag(integration)]
#[test]
fn a_refused_second_unique_charm_writes_nothing() {
    let executed = execute(
        &[],
        &eikars_gheed(),
        hash(EIKAR, 7),
        &grid("Lydia", StoragePage::Inventory, None),
    );
    assert_eq!(
        executed.result,
        Err(ItemMoveError::UniqueCharmAlreadyInInventory(
            GHEED,
            GameKind::Warlock
        ))
    );
    assert_files(&executed.files, &untouched(&[]));
    assert_eq!(executed.invalidations, 0);
}
