//! Tests of the game modes in the item move: a move between two modes (kind of game, softcore
//! or hardcore) is refused, in both directions, and so is a move from or to a dead hardcore
//! character; the checks come as soon as both saves are read. A Classic character, which the
//! application does not support, is not found.

use std::path::Path;

use d2r_core::game_mode::GameMode;
use d2r_core::move_buffer::content_hash;
use d2r_core::placement::Cell;
use d2r_core::placement::equipment::Wearer;
use d2r_game_data::game_kind::GameKind::{Expansion, Warlock};
use d2r_save::item_position::StoragePage;
use d2r_save::stash::read_d2i;
use d2r_test_tag::tag;
use tracing::Level;

use super::{
    Game, LYDIA, STASH, SaveFile, assert_files, execute, grid, hash, item, owner, preview, store,
    stored, untouched,
};
use crate::item_move::move_service::{
    Destination, ItemMoveError, MovePreview, MoveService, SeriesMove, SeriesPreview, Target,
};
use crate::scan::MiscItems;
use crate::scan::item_id::{ItemId, OwnerId};
use crate::testing::log_capture::captured;
use crate::testing::save_rewriter::FakeRewriter;
use crate::testing::save_store::SAVES;

/// Reign of the Warlock, hardcore: four potions in the belt, then two scrolls without game
/// identifier (4 and 5) in the inventory.
const HARDCORE: &[u8] = include_bytes!("../../../../../../testdata/saves/TestHardcore.d2s");
/// Expansion, softcore: the same items as [`HARDCORE`].
const EXPANSION: &[u8] = include_bytes!("../../../../../../testdata/saves/Testexpension.d2s");
/// Expansion, hardcore: the same items as [`HARDCORE`].
const EXPANSION_HC: &[u8] = include_bytes!("../../../../../../testdata/saves/TestExpensionHC.d2s");
/// Classic, softcore (not supported): the items of [`HARDCORE`], and a short staff (5) between
/// the scrolls.
const CLASSIC: &[u8] = include_bytes!("../../../../../../testdata/saves/TestClassic.d2s");
/// Classic, hardcore (not supported): the items of [`HARDCORE`], then a short staff (6).
const CLASSIC_HC: &[u8] = include_bytes!("../../../../../../testdata/saves/TestClassicHC.d2s");
/// Shared stash of Reign of the Warlock, hardcore: a short staff (0) in its first tab.
const WARLOCK_HC_STASH: &[u8] =
    include_bytes!("../../../../../../testdata/saves/ModernSharedStashHardCoreV2.d2i");
/// Shared stash of the Expansion, hardcore: a short staff (0) in its first tab.
const EXPANSION_HC_STASH: &[u8] =
    include_bytes!("../../../../../../testdata/saves/SharedStashHardCoreV2.d2i");

/// File name of the shared stash of Reign of the Warlock, softcore (the reference stash).
const WARLOCK_STASH_NAME: &str = "ModernSharedStashSoftCoreV2.d2i";
/// File name of [`WARLOCK_HC_STASH`].
const WARLOCK_HC_STASH_NAME: &str = "ModernSharedStashHardCoreV2.d2i";
/// File name of [`EXPANSION_HC_STASH`].
const EXPANSION_HC_STASH_NAME: &str = "SharedStashHardCoreV2.d2i";

const WARLOCK_SC: GameMode = GameMode::new(Warlock, false);
const WARLOCK_HC: GameMode = GameMode::new(Warlock, true);

/// Offset of the character flags in a save of version 104 or later.
const FLAGS_OFFSET: usize = 20;
/// Character flag: the character has died.
const DIED: u8 = 0x08;
/// Offset of the game version in a save of version 104 or later.
const GAME_VERSION_OFFSET: usize = 248;

/// The saves of the other modes, next to the reference saves, with `changed` instead of the
/// file of the same name.
fn mode_files<'a>(changed: &[SaveFile<'a>]) -> Vec<SaveFile<'a>> {
    let others = [
        ("TestHardcore.d2s", HARDCORE),
        ("Testexpension.d2s", EXPANSION),
        ("TestExpensionHC.d2s", EXPANSION_HC),
        ("TestClassic.d2s", CLASSIC),
        ("TestClassicHC.d2s", CLASSIC_HC),
        (WARLOCK_HC_STASH_NAME, WARLOCK_HC_STASH),
        (EXPANSION_HC_STASH_NAME, EXPANSION_HC_STASH),
    ];
    let kept = others
        .iter()
        .filter(|(file, _)| changed.iter().all(|(other, _)| other != file))
        .map(|(file, content)| (*file, Ok(content.to_vec())));
    changed.iter().cloned().chain(kept).collect()
}

/// `save`, a character of version 104 or later, dead.
fn died(save: &[u8]) -> Vec<u8> {
    let mut changed = save.to_vec();
    changed[FLAGS_OFFSET] |= DIED;
    changed
}

/// The normal tab `tab` (from 1) of the shared stash `name`, on its first free cell.
fn tab(name: &str, tab: u32) -> Destination {
    Destination {
        owner: owner("", name),
        target: Target::StashTab { tab, cell: None },
    }
}

/// The item `number` of the active save `name`, a character or a shared stash.
fn of(name: &str, number: usize) -> ItemId {
    ItemId {
        owner: owner("", name),
        number,
    }
}

/// The preview of the move of `item` to `destination` on the saves of every mode, with
/// `changed` instead of the file of the same name.
fn preview_modes(
    changed: &[SaveFile<'_>],
    item: &ItemId,
    destination: &Destination,
) -> Result<MovePreview, ItemMoveError> {
    preview(store(&mode_files(changed)), item, destination)
}

/// The refusal of a move from a save of `origin` to a save of `destination`.
fn different(origin: GameMode, destination: GameMode) -> Result<MovePreview, ItemMoveError> {
    Err(ItemMoveError::DifferentGameMode {
        origin: Some(origin),
        destination: Some(destination),
    })
}

/// The refusal of a move from or to the dead hardcore character `name`.
fn dead(name: &str) -> ItemMoveError {
    ItemMoveError::DeadHardcoreCharacter(owner("", name))
}

/// Hash of the item `number` of the first tab of the shared stash `stash`.
fn first_tab_hash(stash: &[u8], number: usize) -> u64 {
    let range = read_d2i(stash)[0].items[number].byte_range.clone();
    content_hash(&stash[range])
}

#[tag(integration)]
#[test]
fn a_move_between_a_softcore_and_a_hardcore_character_is_refused_both_ways() {
    let to_hardcore = preview_modes(
        &[],
        &item("Lydia", 0),
        &grid("TestHardcore", StoragePage::Stash, None),
    );
    assert_eq!(to_hardcore, different(WARLOCK_SC, WARLOCK_HC));
    let to_softcore = preview_modes(
        &[],
        &item("TestHardcore", 4),
        &grid("Lydia", StoragePage::Stash, None),
    );
    assert_eq!(to_softcore, different(WARLOCK_HC, WARLOCK_SC));
}

#[tag(integration)]
#[test]
fn a_move_between_two_kinds_of_game_is_refused_both_ways() {
    let expansion = GameMode::new(Expansion, false);
    for (from, to, (origin, destination)) in [
        (item("Lydia", 0), "Testexpension", (WARLOCK_SC, expansion)),
        (item("Testexpension", 4), "Lydia", (expansion, WARLOCK_SC)),
    ] {
        assert_eq!(
            preview_modes(&[], &from, &grid(to, StoragePage::Inventory, None)),
            different(origin, destination),
            "{from:?} -> {to}"
        );
    }
}

#[tag(integration)]
#[test]
fn a_classic_character_is_neither_the_origin_nor_the_destination_of_a_move() {
    let not_found = |name: &str| Err(ItemMoveError::CharacterNotFound(owner("", name)));
    for (from, to, unknown) in [
        (item("TestClassic", 5), "TestClassic", "TestClassic"),
        (item("TestClassic", 5), "Testexpension", "TestClassic"),
        (item("Testexpension", 4), "TestClassicHC", "TestClassicHC"),
    ] {
        assert_eq!(
            preview_modes(&[], &from, &grid(to, StoragePage::Inventory, None)),
            not_found(unknown),
            "{from:?} -> {to}"
        );
    }
    // in a series, the whole series to it, or each item of it
    assert_eq!(
        series(
            &[],
            &owner("", "TestClassic"),
            &[to_stash(item("Testexpension", 4))]
        ),
        Err(ItemMoveError::CharacterNotFound(owner("", "TestClassic")))
    );
    assert_eq!(
        series(
            &[],
            &owner("", "Testexpension"),
            &[to_stash(item("TestClassic", 5))]
        ),
        Ok(vec![not_found("TestClassic")])
    );
}

#[tag(integration)]
#[test]
fn a_move_between_a_character_and_the_shared_stash_of_another_mode_is_refused_both_ways() {
    let expansion_hc = GameMode::new(Expansion, true);
    assert_eq!(
        preview_modes(&[], &item("Lydia", 0), &tab(WARLOCK_HC_STASH_NAME, 1)),
        different(WARLOCK_SC, WARLOCK_HC)
    );
    assert_eq!(
        preview_modes(
            &[],
            &of(WARLOCK_HC_STASH_NAME, 0),
            &grid("Lydia", StoragePage::Inventory, None)
        ),
        different(WARLOCK_HC, WARLOCK_SC)
    );
    // the shared stash of the Expansion is not that of Reign of the Warlock
    assert_eq!(
        preview_modes(
            &[],
            &item("TestHardcore", 4),
            &tab(EXPANSION_HC_STASH_NAME, 1)
        ),
        different(WARLOCK_HC, expansion_hc)
    );
    assert_eq!(
        preview_modes(
            &[],
            &of(EXPANSION_HC_STASH_NAME, 0),
            &grid("TestHardcore", StoragePage::Inventory, None)
        ),
        different(expansion_hc, WARLOCK_HC)
    );
}

#[tag(integration)]
#[test]
fn a_move_between_the_softcore_and_the_hardcore_shared_stashes_is_refused_both_ways() {
    assert_eq!(
        preview_modes(
            &[],
            &of(WARLOCK_STASH_NAME, 0),
            &tab(WARLOCK_HC_STASH_NAME, 1)
        ),
        different(WARLOCK_SC, WARLOCK_HC)
    );
    assert_eq!(
        preview_modes(
            &[],
            &of(WARLOCK_HC_STASH_NAME, 0),
            &tab(WARLOCK_STASH_NAME, 4)
        ),
        different(WARLOCK_HC, WARLOCK_SC)
    );
}

#[tag(integration)]
#[test]
fn a_move_inside_one_mode_is_allowed() {
    // the short staff of each hardcore shared stash to the character of its mode
    assert_eq!(
        preview_modes(
            &[],
            &of(WARLOCK_HC_STASH_NAME, 0),
            &grid("TestHardcore", StoragePage::Stash, None)
        ),
        Ok(stored(
            first_tab_hash(WARLOCK_HC_STASH, 0),
            StoragePage::Stash,
            0,
            0
        ))
    );
    assert_eq!(
        preview_modes(
            &[],
            &of(EXPANSION_HC_STASH_NAME, 0),
            &grid("TestExpensionHC", StoragePage::Stash, None)
        ),
        Ok(stored(
            first_tab_hash(EXPANSION_HC_STASH, 0),
            StoragePage::Stash,
            0,
            0
        ))
    );
    // a character of Reign of the Warlock, softcore, to the shared stash of its mode
    assert!(preview_modes(&[], &item("Eikar", 0), &tab(WARLOCK_STASH_NAME, 4)).is_ok());
}

#[tag(integration)]
#[test]
fn a_refused_move_writes_nothing_and_is_logged_with_its_code() {
    let changed = mode_files(&[]);
    let (executed, logs) = captured(|| {
        execute(
            &changed,
            &item("Lydia", 0),
            hash(LYDIA, 0),
            &grid("TestHardcore", StoragePage::Stash, None),
        )
    });
    assert_eq!(
        executed.result.map_err(|error| error.to_string()),
        Err(
            "the origin is of the game mode Reign of the Warlock, softcore, the destination of \
             the game mode Reign of the Warlock, hardcore"
                .to_owned()
        )
    );
    assert_files(&executed.files, &untouched(&changed));
    assert_eq!(executed.invalidations, 0);
    assert_eq!(
        logs,
        [(
            Level::INFO,
            "Move refused (DIFFERENT_GAME_MODE): Lydia#0 -> TestHardcore/stash: the origin is of \
             the game mode Reign of the Warlock, softcore, the destination of the game mode \
             Reign of the Warlock, hardcore"
                .to_owned()
        )]
    );
}

#[tag(integration)]
#[test]
fn a_move_from_or_to_a_dead_hardcore_character_is_refused() {
    let dead_hardcore = [("TestHardcore.d2s", Ok(died(HARDCORE)))];
    // inside its own save
    assert_eq!(
        preview_modes(
            &dead_hardcore,
            &item("TestHardcore", 4),
            &grid("TestHardcore", StoragePage::Stash, None)
        ),
        Err(dead("TestHardcore"))
    );
    // to the shared stash of its mode
    assert_eq!(
        preview_modes(
            &dead_hardcore,
            &item("TestHardcore", 4),
            &tab(WARLOCK_HC_STASH_NAME, 1)
        ),
        Err(dead("TestHardcore"))
    );
    // from the shared stash of its mode
    assert_eq!(
        preview_modes(
            &dead_hardcore,
            &of(WARLOCK_HC_STASH_NAME, 0),
            &grid("TestHardcore", StoragePage::Inventory, None)
        ),
        Err(dead("TestHardcore"))
    );
}

#[tag(integration)]
#[test]
fn a_refused_move_of_a_dead_hardcore_character_writes_nothing_and_is_logged() {
    let changed = mode_files(&[("TestHardcore.d2s", Ok(died(HARDCORE)))]);
    let (executed, logs) = captured(|| {
        execute(
            &changed,
            &of(WARLOCK_HC_STASH_NAME, 0),
            first_tab_hash(WARLOCK_HC_STASH, 0),
            &grid("TestHardcore", StoragePage::Inventory, None),
        )
    });
    assert_eq!(executed.result, Err(dead("TestHardcore")));
    assert_files(&executed.files, &untouched(&changed));
    assert_eq!(
        logs,
        [(
            Level::INFO,
            "Move refused (DEAD_HARDCORE_CHARACTER): ModernSharedStashHardCoreV2.d2i#0 -> \
             TestHardcore/inventory: /TestHardcore is a dead hardcore character"
                .to_owned()
        )]
    );
}

#[tag(integration)]
#[test]
fn a_dead_softcore_character_still_moves_its_items() {
    let moved = preview_modes(
        &[("Lydia.d2s", Ok(died(LYDIA)))],
        &item("Lydia", 0),
        &grid("Eikar", StoragePage::Stash, Some((5, 5))),
    );
    assert_eq!(moved, Ok(stored(hash(LYDIA, 0), StoragePage::Stash, 5, 5)));
}

#[tag(integration)]
#[test]
fn the_mode_is_checked_before_the_dead_hardcore_character_and_before_the_item() {
    // a dead hardcore character to a softcore one: refused as a move between two modes
    assert_eq!(
        preview_modes(
            &[("TestHardcore.d2s", Ok(died(HARDCORE)))],
            &item("TestHardcore", 4),
            &grid("Lydia", StoragePage::Stash, None)
        ),
        different(WARLOCK_HC, WARLOCK_SC)
    );
    // an item the origin does not have
    assert_eq!(
        preview_modes(
            &[],
            &item("Lydia", 999),
            &grid("TestHardcore", StoragePage::Stash, None)
        ),
        different(WARLOCK_SC, WARLOCK_HC)
    );
    // a dead hardcore destination comes before an item the origin does not have
    assert_eq!(
        preview_modes(
            &[("TestHardcore.d2s", Ok(died(HARDCORE)))],
            &of(WARLOCK_HC_STASH_NAME, 99),
            &grid("TestHardcore", StoragePage::Stash, None)
        ),
        Err(dead("TestHardcore"))
    );
}

#[tag(integration)]
#[test]
fn an_unknown_or_unreadable_destination_comes_before_the_mode() {
    assert!(matches!(
        preview_modes(
            &[("TestHardcore.d2s", Err("locked"))],
            &item("Lydia", 0),
            &grid("TestHardcore", StoragePage::Stash, None)
        ),
        Err(ItemMoveError::Store(_))
    ));
    assert_eq!(
        preview_modes(
            &[],
            &item("Lydia", 0),
            &grid("Nobody", StoragePage::Stash, None)
        ),
        Err(ItemMoveError::CharacterNotFound(owner("", "Nobody")))
    );
}

#[tag(integration)]
#[test]
fn a_character_whose_game_version_is_no_kind_of_game_has_no_mode() {
    let mut unknown = LYDIA.to_vec();
    unknown[GAME_VERSION_OFFSET] = 7;
    assert_eq!(
        preview_modes(
            &[("Lydia.d2s", Ok(unknown))],
            &item("Lydia", 0),
            &grid("Eikar", StoragePage::Stash, None)
        ),
        Err(ItemMoveError::DifferentGameMode {
            origin: None,
            destination: Some(WARLOCK_SC),
        })
    );
}

/// The preview of the series `moves` to the save of `owner`, on the saves of every mode with
/// `changed` instead of the file of the same name.
fn series(
    changed: &[SaveFile<'_>],
    owner: &OwnerId,
    moves: &[SeriesMove],
) -> Result<SeriesPreview, ItemMoveError> {
    MoveService::new(
        store(&mode_files(changed)),
        Game(false),
        FakeRewriter::default(),
        (),
    )
    .preview_series(Path::new(SAVES), MiscItems::Hidden, owner, moves)
}

/// The move of `item` to the first free cell of the stash of a character.
fn to_stash(item: ItemId) -> SeriesMove {
    SeriesMove {
        item,
        target: Target::Grid {
            page: StoragePage::Stash,
            cell: None,
        },
    }
}

#[tag(integration)]
#[test]
fn a_series_refuses_each_item_of_another_mode_and_keeps_the_others() {
    let previews = series(
        &[],
        &owner("", "TestHardcore"),
        &[
            to_stash(item("Lydia", 0)),
            to_stash(of(WARLOCK_HC_STASH_NAME, 0)),
        ],
    );
    assert_eq!(
        previews,
        Ok(vec![
            different(WARLOCK_SC, WARLOCK_HC),
            Ok(stored(
                first_tab_hash(WARLOCK_HC_STASH, 0),
                StoragePage::Stash,
                0,
                0
            )),
        ])
    );
}

#[tag(integration)]
#[test]
fn a_series_to_a_dead_hardcore_character_is_refused_whole() {
    let previews = series(
        &[("TestHardcore.d2s", Ok(died(HARDCORE)))],
        &owner("", "TestHardcore"),
        &[to_stash(of(WARLOCK_HC_STASH_NAME, 0))],
    );
    assert_eq!(previews, Err(dead("TestHardcore")));
}

#[tag(integration)]
#[test]
fn a_series_refuses_each_item_of_a_dead_hardcore_character() {
    let previews = series(
        &[("TestHardcore.d2s", Ok(died(HARDCORE)))],
        &owner("", WARLOCK_HC_STASH_NAME),
        &[SeriesMove {
            item: item("TestHardcore", 5),
            target: Target::StashTab {
                tab: 1,
                cell: Some(Cell { x: 9, y: 9 }),
            },
        }],
    );
    assert_eq!(previews, Ok(vec![Err(dead("TestHardcore"))]));
}

#[tag(unit)]
#[test]
fn the_refusals_of_the_modes_have_an_english_text_for_the_logs() {
    assert_eq!(
        ItemMoveError::DifferentGameMode {
            origin: Some(GameMode::new(Expansion, true)),
            destination: None,
        }
        .to_string(),
        "the origin is of the game mode Expansion, hardcore, the destination of the game mode \
         unknown"
    );
    let archived = ItemMoveError::DeadHardcoreCharacter(owner("Archive", "Azula"));
    assert_eq!(
        archived.to_string(),
        "Archive/Azula is a dead hardcore character"
    );
}

/// The reference stash of Reign of the Warlock under the name of the shared stash of the
/// Expansion, hardcore: its Crafted Sunder Charm (47, `cs2`, 1 × 3 at the column 8, row 2 of
/// its second normal tab) is of a base of Reign of the Warlock only.
fn expansion_stash_with_a_sunder_charm<'a>() -> [SaveFile<'a>; 1] {
    [(EXPANSION_HC_STASH_NAME, Ok(STASH.to_vec()))]
}

#[tag(integration)]
#[test]
fn an_item_of_a_base_unknown_to_the_kind_of_game_is_not_found() {
    let changed = expansion_stash_with_a_sunder_charm();
    let charm = of(EXPANSION_HC_STASH_NAME, 47);
    let not_found = || Err(ItemMoveError::ItemNotFound(charm.clone()));
    for destination in [
        tab(EXPANSION_HC_STASH_NAME, 1),
        grid("TestExpensionHC", StoragePage::Inventory, None),
        Destination {
            owner: owner("", "TestExpensionHC"),
            target: Target::FreeSlot {
                wearer: Wearer::Character,
            },
        },
    ] {
        assert_eq!(
            preview_modes(&changed, &charm, &destination),
            not_found(),
            "{destination:?}"
        );
    }
    assert_eq!(
        series(
            &changed,
            &owner("", "TestExpensionHC"),
            &[to_stash(charm.clone())]
        ),
        Ok(vec![not_found()])
    );
}
