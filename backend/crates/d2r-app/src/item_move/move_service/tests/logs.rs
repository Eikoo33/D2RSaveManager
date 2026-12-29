//! Tests of the log lines of the item move: one `INFO` line per item moved, one per move
//! refused, and one `WARN` line per move that failed, with its API code.

use d2r_core::move_buffer::content_hash;
use d2r_core::placement::equipment::{Slot, Wearer};
use d2r_save::character::read_d2s;
use d2r_save::graft::{ListKind, insert_item};
use d2r_save::item_position::StoragePage;
use d2r_save::stash::read_d2i;
use d2r_test_tag::tag;
use tracing::Level;

use super::{
    EIKAR, Game, LYDIA, STASH, SaveFile, TOTO, equip, execute, execute_with, grid, hash, item,
    item_range, owner, rewriter,
};
use crate::item_move::move_service::{Destination, Target};
use crate::scan::item_id::ItemId;
use crate::testing::log_capture::captured;
use crate::testing::save_rewriter::{FakeRewriter, Operation};
use crate::testing::save_store::saves;

#[tag(integration)]
#[test]
fn a_moved_item_is_logged_with_its_origin_and_its_destination() {
    let (executed, logs) = captured(|| {
        execute(
            &[],
            &item("Eikar", 0),
            hash(EIKAR, 0),
            &grid("Lydia", StoragePage::Stash, Some((5, 5))),
        )
    });
    assert!(executed.result.is_ok());
    assert_eq!(
        logs,
        [(
            Level::INFO,
            "Item moved: Flame Rift, Eikar/inventory -> Lydia/stash".to_owned()
        )]
    );
}

/// The only line `logs` holds, at level `INFO`.
fn info_line(logs: Vec<(Level, String)>) -> String {
    match <[_; 1]>::try_from(logs) {
        Ok([(Level::INFO, line)]) => line,
        other => panic!("one INFO line expected: {other:?}"),
    }
}

/// The line logged by the move of `item`, seen with `item_hash`, to `destination` on the saves
/// `files(changed)`, a move that succeeds.
fn moved_line(
    changed: &[SaveFile<'_>],
    item: &ItemId,
    item_hash: u64,
    destination: &Destination,
) -> String {
    let (executed, logs) = captured(|| execute(changed, item, item_hash, destination));
    assert!(executed.result.is_ok(), "{:?}", executed.result);
    info_line(logs)
}

/// The item `number` of the active shared stash `ModernSharedStashSoftCoreV2.d2i`, numbered as the scan numbers
/// them, and the hash of its bytes, the item `in_tab` of the tab of index `tab`.
fn stash_item(number: usize, tab: usize, in_tab: usize) -> (ItemId, u64) {
    let range = read_d2i(STASH)[tab].items[in_tab].byte_range.clone();
    let item = ItemId {
        owner: owner("", "ModernSharedStashSoftCoreV2.d2i"),
        number,
    };
    (item, content_hash(&STASH[range]))
}

#[tag(integration)]
#[test]
fn an_equipped_item_and_the_slot_of_a_mercenary_are_named_by_their_slot() {
    let line = moved_line(
        &[],
        &item("Eikar", 13),
        hash(EIKAR, 13),
        &equip("Lydia", Wearer::Mercenary, Slot::Head),
    );
    assert_eq!(
        line,
        "Item moved: Harlequin Crest, Eikar/equipped (head) -> Lydia/mercenary (head)"
    );
}

#[tag(integration)]
#[test]
fn an_item_of_the_mercenary_is_named_by_its_slot() {
    // Eikar's mercenary wears a copy of Eikar's helm: item 38, after the 38 of Eikar
    let helm = item_range(EIKAR, 13);
    let with_helm = insert_item(EIKAR, ListKind::Mercenary, &EIKAR[helm], 105).unwrap();
    let line = moved_line(
        &[("Eikar.d2s", Ok(with_helm))],
        &item("Eikar", 38),
        hash(EIKAR, 13),
        &grid("Eikar", StoragePage::Cube, None),
    );
    assert_eq!(
        line,
        "Item moved: Harlequin Crest, Eikar/mercenary (head) -> Eikar/cube"
    );
}

#[tag(integration)]
#[test]
fn a_hand_is_named_with_its_weapon_set_as_the_tab_of_the_game() {
    // Clood was saved with the tab II in hand: his shield is on the tab I
    const CLOOD: &[u8] = include_bytes!("../../../../../../testdata/saves/Clood.d2s");
    let to = |slot| {
        moved_line(
            &[("Clood.d2s", Ok(CLOOD.to_vec()))],
            &item("Clood", 27),
            hash(CLOOD, 27),
            &equip("Clood", Wearer::Character, slot),
        )
    };
    let from = "Item moved: Herald of Zakarum, Clood/equipped (left hand, weapon set I)";
    let expected = |place| format!("{from} -> Clood/equipped ({place})");
    let on_the_right = to(Slot::RightHand);
    assert_eq!(on_the_right, expected("right hand, weapon set I"));
    let on_the_tab_ii = to(Slot::RightHandSwap);
    assert_eq!(on_the_tab_ii, expected("right hand, weapon set II"));
    let on_the_left = to(Slot::LeftHandSwap);
    assert_eq!(on_the_left, expected("left hand, weapon set II"));
}

#[tag(integration)]
#[test]
fn a_hand_of_the_mercenary_is_named_without_a_weapon_set() {
    // the polearm of the mercenary of Valhara, her item 45
    const VALHARA: &[u8] = include_bytes!("../../../../../../testdata/saves/Valhara.d2s");
    let range = read_d2s(VALHARA).unwrap().merc_items[1].byte_range.clone();
    let line = moved_line(
        &[("Valhara.d2s", Ok(VALHARA.to_vec()))],
        &item("Valhara", 45),
        content_hash(&VALHARA[range]),
        &equip("Eikar", Wearer::Mercenary, Slot::RightHand),
    );
    assert!(
        line.ends_with(", Valhara/mercenary (right hand) -> Eikar/mercenary (right hand)"),
        "{line}"
    );
}

#[tag(integration)]
#[test]
fn the_first_free_slot_is_named_by_the_slot_taken() {
    // Lycander's Aim, an amazon bow of Lydia's stash, in TotoI's first free slot: the right hand of
    // the weapon set I
    let line = moved_line(
        &[],
        &item("Lydia", 2),
        hash(LYDIA, 2),
        &Destination {
            owner: owner("", "TotoI"),
            target: Target::FreeSlot {
                wearer: Wearer::Character,
            },
        },
    );
    assert_eq!(
        line,
        "Item moved: Lycander's Aim, Lydia/stash -> TotoI/equipped (right hand, weapon set I)"
    );
}

#[tag(integration)]
#[test]
fn a_tab_of_a_shared_stash_and_an_archive_folder_are_named() {
    let (first, first_hash) = stash_item(0, 0, 0);
    let to_the_archive = moved_line(
        &[],
        &first,
        first_hash,
        &Destination {
            owner: owner("Archive", "Lydia"),
            target: Target::Grid {
                page: StoragePage::Inventory,
                cell: None,
            },
        },
    );
    assert_eq!(
        to_the_archive,
        "Item moved: Seraph's Hymn, ModernSharedStashSoftCoreV2.d2i/tab 1 -> Archive/Lydia/inventory"
    );
    let to_a_tab = moved_line(
        &[],
        &item("Eikar", 0),
        hash(EIKAR, 0),
        &Destination {
            owner: owner("", "ModernSharedStashSoftCoreV2.d2i"),
            target: Target::StashTab { tab: 4, cell: None },
        },
    );
    assert_eq!(
        to_a_tab,
        "Item moved: Flame Rift, Eikar/inventory -> ModernSharedStashSoftCoreV2.d2i/tab 4"
    );
}

/// The line logged by the move of `item`, seen with `item_hash`, to `destination` on the
/// reference saves, the game running or not, a move that is refused.
fn refused_line(game: Game, item: &ItemId, item_hash: u64, destination: &Destination) -> String {
    refused_line_on(game, &[], item, item_hash, destination)
}

/// The line logged by the move of `item`, seen with `item_hash`, to `destination` on the
/// saves `files(changed)`, the game running or not, a move that is refused.
fn refused_line_on(
    game: Game,
    changed: &[SaveFile<'_>],
    item: &ItemId,
    item_hash: u64,
    destination: &Destination,
) -> String {
    let (executed, logs) = captured(|| {
        execute_with(
            game,
            rewriter(changed),
            changed,
            item,
            item_hash,
            destination,
        )
    });
    assert!(executed.result.is_err(), "{:?}", executed.result);
    info_line(logs)
}

#[tag(integration)]
#[test]
fn a_refused_move_is_logged_with_its_code_the_item_and_the_destination_asked() {
    // Radament's Sphere, two columns by four rows, does not fit in Lydia's inventory
    let without_room = refused_line(
        Game(false),
        &item("TotoI", 27),
        hash(TOTO, 27),
        &grid("Lydia", StoragePage::Inventory, None),
    );
    assert_eq!(
        without_room,
        "Move refused (NO_ROOM): TotoI#27 -> Lydia/inventory: no room for the item"
    );
    let archived = ItemId {
        owner: owner("Archive", "Lydia"),
        number: 2,
    };
    let while_the_game_runs = refused_line(
        Game(true),
        &archived,
        hash(LYDIA, 2),
        &Destination {
            owner: owner("", "TotoI"),
            target: Target::FreeSlot {
                wearer: Wearer::Mercenary,
            },
        },
    );
    assert_eq!(
        while_the_game_runs,
        "Move refused (GAME_RUNNING): Archive/Lydia#2 -> TotoI/mercenary: the game is running"
    );
}

#[tag(integration)]
#[test]
fn a_refused_move_names_the_slot_or_the_tab_asked_and_the_cause_of_the_error() {
    let on_the_head = refused_line(
        Game(false),
        &item("Lydia", 2),
        hash(LYDIA, 2),
        &equip("TotoI", Wearer::Character, Slot::Head),
    );
    assert_eq!(
        on_the_head,
        "Move refused (EQUIP_REFUSED): Lydia#2 -> TotoI/equipped (head): the item cannot be \
         equipped: WrongSlot { accepted: [RightHand, LeftHand, RightHandSwap, LeftHandSwap] }"
    );
    let to_a_missing_tab = refused_line(
        Game(false),
        &item("Eikar", 0),
        hash(EIKAR, 0),
        &Destination {
            owner: owner("", "ModernSharedStashSoftCoreV2.d2i"),
            target: Target::StashTab { tab: 9, cell: None },
        },
    );
    assert_eq!(
        to_a_missing_tab,
        "Move refused (NOT_FOUND): Eikar#0 -> ModernSharedStashSoftCoreV2.d2i/tab 9: the shared stash has no tab 9"
    );
}

/// The line logged by the move of `item`, seen with `item_hash`, to `destination` on the
/// saves `files(changed)` rewritten through `rewriter`, a move that fails: its only line, at
/// level `WARN`.
fn failed_line(
    rewriter: FakeRewriter,
    changed: &[SaveFile<'_>],
    item: &ItemId,
    item_hash: u64,
    destination: &Destination,
) -> String {
    let (executed, logs) =
        captured(|| execute_with(Game(false), rewriter, changed, item, item_hash, destination));
    assert!(executed.result.is_err(), "{:?}", executed.result);
    match <[_; 1]>::try_from(logs) {
        Ok([(Level::WARN, line)]) => line,
        other => panic!("one WARN line expected: {other:?}"),
    }
}

#[tag(integration)]
#[test]
fn a_failed_move_is_logged_as_a_failure_with_its_code() {
    let changed = [("Lydia.d2s", Err("locked"))];
    let unreadable = failed_line(
        rewriter(&changed),
        &changed,
        &item("Eikar", 0),
        hash(EIKAR, 0),
        &grid("Lydia", StoragePage::Stash, None),
    );
    assert_eq!(
        unreadable,
        format!(
            "Move failed (IO_ERROR): Eikar#0 -> Lydia/stash: the saves could not be read: \
             cannot read the file {}: locked",
            saves("Lydia.d2s").display()
        )
    );
    let unwritable = failed_line(
        rewriter(&[]).refusing(Operation::Replace, "saves/Lydia.d2s"),
        &[],
        &item("Eikar", 0),
        hash(EIKAR, 0),
        &grid("Lydia", StoragePage::Stash, Some((5, 5))),
    );
    assert_eq!(
        unwritable,
        format!(
            "Move failed (IO_ERROR): Eikar#0 -> Lydia/stash: the saves could not be rewritten: \
             cannot replace {}; no save was changed: cannot write {}: refused",
            saves("Lydia.d2s").display(),
            saves("Lydia.d2s").display()
        )
    );
    // Lydia's list filled up to 65535 items with copies of a potion of Eikar's belt
    let lydia = read_d2s(LYDIA).unwrap();
    let span = lydia.item_list.unwrap();
    let potion = &EIKAR[item_range(EIKAR, 11)];
    let filler = potion.repeat(usize::from(u16::MAX) - lydia.items.len());
    let at = span.items.end;
    let mut full = [&LYDIA[..at], &filler, &LYDIA[at..]].concat();
    full[span.count_offset..span.count_offset + 2].copy_from_slice(&u16::MAX.to_le_bytes());
    let changed = [("Lydia.d2s", Ok(full))];
    let without_graft = failed_line(
        rewriter(&changed),
        &changed,
        &item("Eikar", 0),
        hash(EIKAR, 0),
        &grid("Lydia", StoragePage::Stash, Some((5, 5))),
    );
    assert_eq!(
        without_graft,
        "Move failed (MOVE_FAILED): Eikar#0 -> Lydia/stash: the item cannot be grafted: the \
         Character list is full"
    );
}
