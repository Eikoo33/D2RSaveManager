//! Tests of the moves to and from the hands of a character: the move speaks in tabs of the game,
//! and the slot written in the file depends on the tab that was in hand at the last save.

use std::path::Path;

use d2r_core::move_buffer::content_hash;
use d2r_core::placement::equipment::{Slot, Wearer};
use d2r_save::character::{Character, read_d2s};
use d2r_save::item::{Item, Mode};
use d2r_save::item_position::{Placement, StoragePage};
use d2r_test_tag::tag;

use super::{
    Destination, Executed, Game, LYDIA, SaveFile, equip, execute, grid, hash, item, owner, preview,
    store,
};
use crate::item_move::move_service::{MoveService, SeriesMove, Target};
use crate::scan::MiscItems;
use crate::scan::item_id::ItemId;
use crate::testing::save_rewriter::FakeRewriter;
use crate::testing::save_store::{SAVES, saves};

/// Saved with the tab II in hand: only the shield Herald of Zakarum (27), in the left hand of the
/// tab I, that the file writes on the slot 12.
const CLOOD: &[u8] = include_bytes!("../../../../../../testdata/saves/Clood.d2s");
const VALHARA: &[u8] = include_bytes!("../../../../../../testdata/saves/Valhara.d2s");
const MULE: &[u8] = include_bytes!("../../../../../../testdata/saves/Mule-OneHand.d2s");

/// Bytes of the header that tell the tab in hand.
const TAB_IN_HAND: std::ops::Range<usize> = 16..20;

/// `save` whose header tells that the tab I was in hand.
fn with_tab_i_in_hand(save: &[u8]) -> Vec<u8> {
    let mut changed = save.to_vec();
    changed[TAB_IN_HAND].fill(0);
    changed
}

/// The saves of the tests, with `clood` as the save of Clood.
fn saves_with(clood: Vec<u8>) -> [SaveFile<'static>; 3] {
    [
        ("Clood.d2s", Ok(clood)),
        ("Valhara.d2s", Ok(VALHARA.to_vec())),
        ("Mule-OneHand.d2s", Ok(MULE.to_vec())),
    ]
}

/// The save `file` that `executed` wrote, a move that succeeds.
fn written<'a>(executed: &'a Executed, file: &str) -> &'a [u8] {
    assert!(executed.result.is_ok(), "{:?}", executed.result);
    &executed.files[&saves(file)]
}

/// The slot and the code of each item of `items` in a hand, by slot.
fn hands(items: &[Item]) -> Vec<(u8, &str)> {
    let mut hands: Vec<(u8, &str)> = items
        .iter()
        .filter(|item| item.mode == Mode::Equipped)
        .filter(|item| [4, 5, 11, 12].contains(&item.body_location))
        .map(|item| (item.body_location, item.code.as_str()))
        .collect();
    hands.sort_unstable();
    hands
}

/// The character of `save`, its slots being those of the file.
fn as_written(save: &[u8]) -> Character {
    read_d2s(&with_tab_i_in_hand(save)).expect("a readable save")
}

/// The character of `save`, its slots being those of the tabs.
fn by_tab(save: &[u8]) -> Character {
    read_d2s(save).expect("a readable save")
}

/// The slot of the item that `executed` answers.
fn answered(executed: &Executed) -> Placement {
    executed.result.as_ref().expect("a move").placement
}

#[tag(integration)]
#[test]
fn an_item_moved_to_a_hand_goes_to_the_tab_asked_whichever_was_in_hand() {
    // Lydia's Wizardspike (48) in the right hand of the tab I, next to the shield of Clood; in the
    // save of the tab I in hand, that shield is on the tab II
    for (clood, in_file, tabs) in [
        (
            CLOOD.to_vec(),
            [(11, "7dg"), (12, "pa9")],
            [(4, "7dg"), (5, "pa9")],
        ),
        (
            with_tab_i_in_hand(CLOOD),
            [(4, "7dg"), (12, "pa9")],
            [(4, "7dg"), (12, "pa9")],
        ),
    ] {
        let header = clood[TAB_IN_HAND].to_vec();
        let executed = execute(
            &saves_with(clood),
            &item("Lydia", 48),
            hash(LYDIA, 48),
            &equip("Clood", Wearer::Character, Slot::RightHand),
        );
        let save = written(&executed, "Clood.d2s");
        assert_eq!(hands(&as_written(save).items), in_file);
        assert_eq!(hands(&by_tab(save).items), tabs);
        assert_eq!(answered(&executed), Placement::Equipped { slot: 4 });
        assert_eq!(save[TAB_IN_HAND], header);
    }
}

#[tag(integration)]
#[test]
fn an_item_moved_from_a_hand_to_another_one_of_its_character_goes_to_the_tab_asked() {
    let executed = execute(
        &saves_with(CLOOD.to_vec()),
        &item("Clood", 27),
        hash(CLOOD, 27),
        &equip("Clood", Wearer::Character, Slot::LeftHandSwap),
    );
    let save = written(&executed, "Clood.d2s");
    assert_eq!(hands(&as_written(save).items), [(5, "pa9")]);
    assert_eq!(hands(&by_tab(save).items), [(12, "pa9")]);
    assert_eq!(answered(&executed), Placement::Equipped { slot: 12 });
    assert_eq!(save[TAB_IN_HAND], CLOOD[TAB_IN_HAND]);
}

#[tag(integration)]
#[test]
fn an_item_moved_to_the_mercenary_keeps_the_slot_of_its_hand() {
    // the polearm of the mercenary of Valhara, her item 45: 44 items, then the helm
    let valhara = by_tab(VALHARA);
    assert_eq!(valhara.items.len(), 44);
    let polearm = ItemId {
        owner: owner("", "Valhara"),
        number: 45,
    };
    let range = valhara.merc_items[1].byte_range.clone();
    let executed = execute(
        &saves_with(CLOOD.to_vec()),
        &polearm,
        content_hash(&VALHARA[range]),
        &equip("Clood", Wearer::Mercenary, Slot::RightHand),
    );
    let save = written(&executed, "Clood.d2s");
    assert_eq!(hands(&as_written(save).merc_items), [(4, "7wc")]);
    assert_eq!(hands(&by_tab(save).merc_items), [(4, "7wc")]);
    assert_eq!(answered(&executed), Placement::Equipped { slot: 4 });
}

#[tag(integration)]
#[test]
fn an_item_moved_to_a_grid_keeps_its_cell() {
    let executed = execute(
        &saves_with(CLOOD.to_vec()),
        &item("Clood", 27),
        hash(CLOOD, 27),
        &grid("Clood", StoragePage::Stash, None),
    );
    let save = written(&executed, "Clood.d2s");
    let expected = answered(&executed);
    let shield = &by_tab(save).items[27];
    let (x, y) = (
        u8::try_from(shield.x).unwrap(),
        u8::try_from(shield.y).unwrap(),
    );
    let page = StoragePage::Stash;
    assert_eq!(expected, Placement::Stored { page, x, y });
}

#[tag(integration)]
#[test]
fn a_series_to_several_hands_fills_the_tabs_that_its_moves_fill_one_by_one() {
    // Wizardspike next to the shield of the tab I, then on the tab II the shield of Lydia, and
    // a dagger of the mule
    let moves = [
        (item("Lydia", 48), Slot::RightHand),
        (item("Lydia", 47), Slot::LeftHandSwap),
        (item("Mule-OneHand", 17), Slot::RightHandSwap),
    ];
    let to = |slot| equip("Clood", Wearer::Character, slot);
    let series: Vec<SeriesMove> = moves
        .iter()
        .map(|(item, slot)| SeriesMove {
            item: item.clone(),
            target: to(*slot).target,
        })
        .collect();
    let previews = MoveService::new(
        store(&saves_with(CLOOD.to_vec())),
        Game(false),
        FakeRewriter::default(),
        (),
    )
    .preview_series(
        Path::new(SAVES),
        MiscItems::Hidden,
        &owner("", "Clood"),
        &series,
    )
    .expect("a series");
    let mut files = vec![
        ("Clood.d2s", CLOOD.to_vec()),
        ("Lydia.d2s", LYDIA.to_vec()),
        ("Mule-OneHand.d2s", MULE.to_vec()),
    ];
    for ((item, slot), previewed) in moves.iter().zip(previews) {
        let changed: Vec<SaveFile<'_>> = files
            .iter()
            .map(|(file, content)| (*file, Ok(content.clone())))
            .collect();
        let destination: Destination = to(*slot);
        let alone = preview(store(&changed), item, &destination);
        assert_eq!(previewed, alone);
        let item_hash = alone.expect("a possible move").item_hash;
        let executed = execute(&changed, item, item_hash, &destination);
        for (file, content) in &mut files {
            *content = written(&executed, file).to_vec();
        }
    }
    let clood = &files[0].1;
    let codes = [(4, "7dg"), (5, "pa9"), (11, "dgr"), (12, "xsh")];
    assert_eq!(hands(&by_tab(clood).items), codes);
    let codes = [(4, "dgr"), (5, "xsh"), (11, "7dg"), (12, "pa9")];
    assert_eq!(hands(&as_written(clood).items), codes);
}

#[tag(integration)]
#[test]
fn a_series_without_a_slot_fills_the_tab_in_hand_then_the_other_one() {
    // a dagger and a shield of Lydia, then a dagger of the mule; the shield of Clood takes the left hand of
    // the tab I, or of the tab II once the tab I is in hand
    let series: Vec<SeriesMove> = [
        item("Lydia", 48),
        item("Lydia", 47),
        item("Mule-OneHand", 17),
    ]
    .into_iter()
    .map(|item| SeriesMove {
        item,
        target: Target::FreeSlot {
            wearer: Wearer::Character,
        },
    })
    .collect();
    for (clood, expected) in [
        (CLOOD.to_vec(), [11, 12, 4]),
        (with_tab_i_in_hand(CLOOD), [4, 5, 11]),
    ] {
        let previews = MoveService::new(
            store(&saves_with(clood)),
            Game(false),
            FakeRewriter::default(),
            (),
        )
        .preview_series(
            Path::new(SAVES),
            MiscItems::Hidden,
            &owner("", "Clood"),
            &series,
        )
        .expect("a series");
        let slots: Vec<Placement> = previews
            .into_iter()
            .map(|previewed| previewed.expect("a possible move").placement)
            .collect();
        assert_eq!(slots, expected.map(|slot| Placement::Equipped { slot }));
    }
}
