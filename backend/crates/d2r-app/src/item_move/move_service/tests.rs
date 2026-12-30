//! Tests of the item move between characters; those of the shared stashes are in `stash`.

use std::collections::BTreeMap;
use std::error::Error;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::move_buffer::content_hash;
use d2r_core::placement::equipment::{EquipRefusal, EquipWarning, Slot, Wearer};
use d2r_core::placement::{Cell, Refusal};
use d2r_game_data::language::Language;
use d2r_save::character::{Character, read_d2s};
use d2r_save::error::{ReadError, Section};
use d2r_save::graft::{GraftError, ListKind, insert_item, move_item, remove_item};
use d2r_save::item::{Item, Mode, QualityData};
use d2r_save::item_position::{Placement, StoragePage, place_item};
use d2r_save::stash_graft::StashGraftError;
use d2r_test_tag::tag;

use super::{
    Destination, ItemMoveError, MovePreview, MoveService, RefusedSource, Save, Target,
    verify_rewrite,
};
use crate::game_process::GameProbe;
use crate::item_move::save_rewrite::{RewriteError, RewriteStep};
use crate::save_store::SaveStoreError;
use crate::scan::MiscItems;
use crate::scan::item_id::{ItemId, OwnerId};
use crate::scan::library::Invalidate;
use crate::testing::save_rewriter::{FakeRewriter, Operation};
use crate::testing::save_store::{FakeStore, SAVES, saves};
use d2r_game_data::game_kind::GameKind;

mod game_modes;
mod limited_charms;
mod logs;
mod potions;
mod series;
mod stash;
mod weapon_sets;

const EIKAR: &[u8] = include_bytes!("../../../../../testdata/saves/Eikar.d2s");
const LYDIA: &[u8] = include_bytes!("../../../../../testdata/saves/Lydia.d2s");
const TOTO: &[u8] = include_bytes!("../../../../../testdata/saves/TotoI.d2s");
const MULE_III: &[u8] = include_bytes!("../../../../../testdata/saves/MuleItemIII.d2s");
/// Reference shared stash: tabs 0 to 4 normal (3 empty), 5 materials, 6 chronicle, all of
/// version 105; the scan numbers the 38 items of tab 0 from 0, the 24 of tab 1 from 38,
/// the 6 of tab 2 from 62, the 38 of tab 4 from 68, then the stacks of tab 5 from 106.
const STASH: &[u8] =
    include_bytes!("../../../../../testdata/saves/ModernSharedStashSoftCoreV2.d2i");

/// The game, running or not.
struct Game(bool);

impl GameProbe for Game {
    fn is_running(&self) -> bool {
        self.0
    }
}

/// A save file, relative to the saves folder, and its content or why it cannot be read.
type SaveFile<'a> = (&'a str, Result<Vec<u8>, &'a str>);

/// The reference saves Eikar, Lydia, TotoI (v105) and MuleItemIII (v99), the reference
/// shared stash as `ModernSharedStashSoftCoreV2.d2i`, and Lydia and the stash in the archive folder `Archive`,
/// with `changed` instead of the file of the same name.
fn files<'a>(changed: &[SaveFile<'a>]) -> Vec<SaveFile<'a>> {
    let references = [
        ("Eikar.d2s", EIKAR),
        ("Lydia.d2s", LYDIA),
        ("TotoI.d2s", TOTO),
        ("MuleItemIII.d2s", MULE_III),
        ("Archive/Lydia.d2s", LYDIA),
        ("ModernSharedStashSoftCoreV2.d2i", STASH),
        ("Archive/ModernSharedStashSoftCoreV2.d2i", STASH),
    ];
    let kept = references
        .iter()
        .filter(|(file, _)| changed.iter().all(|(other, _)| other != file))
        .map(|(file, content)| (*file, Ok(content.to_vec())));
    changed.iter().cloned().chain(kept).collect()
}

/// The saves of `files(changed)`, read by the service.
fn store(changed: &[SaveFile<'_>]) -> FakeStore {
    files(changed).into_iter().fold(
        FakeStore::new(&[], &["Archive"]),
        |store, (file, content)| store.with_file(file, content, 0),
    )
}

/// The readable saves of `files(changed)`, rewritten by the service.
fn rewriter(changed: &[SaveFile<'_>]) -> FakeRewriter {
    files(changed)
        .into_iter()
        .filter_map(|(file, content)| content.ok().map(|bytes| (file, bytes)))
        .fold(FakeRewriter::default(), |rewriter, (file, bytes)| {
            rewriter.with_bytes(&format!("{SAVES}/{file}"), &bytes)
        })
}

/// The preview of the move of `item` to `destination` on the saves of `store`, the game
/// stopped and the miscellaneous items hidden, as by default.
fn preview(
    store: FakeStore,
    item: &ItemId,
    destination: &Destination,
) -> Result<MovePreview, ItemMoveError> {
    preview_with(MiscItems::Hidden, store, item, destination)
}

/// The preview of the move of `item` to `destination` on the saves of `store`, the game
/// stopped and the miscellaneous items `misc_items`.
fn preview_with(
    misc_items: MiscItems,
    store: FakeStore,
    item: &ItemId,
    destination: &Destination,
) -> Result<MovePreview, ItemMoveError> {
    MoveService::new(store, Game(false), FakeRewriter::default(), ()).preview(
        Path::new(SAVES),
        misc_items,
        item,
        destination,
    )
}

/// Library that counts its invalidations.
#[derive(Default)]
struct Invalidations(AtomicUsize);

impl Invalidate for Invalidations {
    fn invalidate(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

/// What a move did: its result, the files after it and the number of invalidations of the
/// library.
struct Executed {
    result: Result<MovePreview, ItemMoveError>,
    files: BTreeMap<PathBuf, Vec<u8>>,
    invalidations: usize,
}

/// Executes the move of `item`, seen with the hash `item_hash`, to `destination`, on the
/// saves `files(changed)` rewritten through `rewriter`, the game running or not.
fn execute_with(
    game: Game,
    rewriter: FakeRewriter,
    changed: &[SaveFile<'_>],
    item: &ItemId,
    item_hash: u64,
    destination: &Destination,
) -> Executed {
    let library = Invalidations::default();
    let service = MoveService::new(store(changed), game, rewriter.clone(), &library);
    let result = service.execute(
        Path::new(SAVES),
        MiscItems::Hidden,
        item,
        item_hash,
        destination,
    );
    Executed {
        result,
        files: rewriter.bytes(),
        invalidations: library.0.load(Ordering::SeqCst),
    }
}

/// Executes the move on the saves `files(changed)`, the game stopped.
fn execute(
    changed: &[SaveFile<'_>],
    item: &ItemId,
    item_hash: u64,
    destination: &Destination,
) -> Executed {
    execute_with(
        Game(false),
        rewriter(changed),
        changed,
        item,
        item_hash,
        destination,
    )
}

/// The files of the saves `files(changed)` before any move.
fn untouched(changed: &[SaveFile<'_>]) -> BTreeMap<PathBuf, Vec<u8>> {
    rewriter(changed).bytes()
}

/// Fails, naming the file, unless `actual` holds the files of `expected` with the same
/// content.
fn assert_files(actual: &BTreeMap<PathBuf, Vec<u8>>, expected: &BTreeMap<PathBuf, Vec<u8>>) {
    assert_eq!(
        actual.keys().collect::<Vec<_>>(),
        expected.keys().collect::<Vec<_>>()
    );
    for (file, content) in expected {
        assert!(actual[file] == *content, "{} differs", file.display());
    }
}

fn owner(folder: &str, name: &str) -> OwnerId {
    OwnerId {
        folder: folder.to_owned(),
        name: name.to_owned(),
    }
}

/// The item `number` of the active character `name`.
fn item(name: &str, number: usize) -> ItemId {
    ItemId {
        owner: owner("", name),
        number,
    }
}

/// The grid `page` of the active character `name`, on `cell` or the first free cell.
fn grid(name: &str, page: StoragePage, cell: Option<(u16, u16)>) -> Destination {
    Destination {
        owner: owner("", name),
        target: Target::Grid {
            page,
            cell: cell.map(|(x, y)| Cell { x, y }),
        },
    }
}

/// The slot `slot` of `wearer` of the active character `name`.
fn equip(name: &str, wearer: Wearer, slot: Slot) -> Destination {
    Destination {
        owner: owner("", name),
        target: Target::Equip { wearer, slot },
    }
}

/// The item of hash `item_hash` stored in the grid `page`, at column `x` and row `y`.
fn stored(item_hash: u64, page: StoragePage, x: u8, y: u8) -> MovePreview {
    MovePreview {
        placement: Placement::Stored { page, x, y },
        warnings: Vec::new(),
        item_hash,
    }
}

/// Bytes of the item `number` of the character list of `save`.
fn item_range(save: &[u8], number: usize) -> Range<usize> {
    read_d2s(save).unwrap().items[number].byte_range.clone()
}

/// Hash of the item `number` of the character list of `save`.
fn hash(save: &[u8], number: usize) -> u64 {
    content_hash(&save[item_range(save, number)])
}

/// The bytes of the items of each list of `save`: character, mercenary, corpses, golem.
fn lists(save: &[u8]) -> Vec<Vec<&[u8]>> {
    let character = read_d2s(save).unwrap();
    [
        &character.items,
        &character.merc_items,
        &character.corpse_items,
        &character.golem_items,
    ]
    .iter()
    .map(|items| {
        items
            .iter()
            .map(|item| &save[item.byte_range.clone()])
            .collect()
    })
    .collect()
}

/// End of the character item list of `save`, where its corpse section starts (`JM`).
fn corpse_section(save: &[u8]) -> usize {
    read_d2s(save).unwrap().item_list.unwrap().items.end
}

/// `save` with the mode bits (35 to 37) of its item `number` set to `mode`.
fn with_mode(save: &[u8], number: usize, mode: u8) -> Vec<u8> {
    let mut changed = save.to_vec();
    let at = item_range(save, number).start + 4;
    changed[at] = (changed[at] & !0b0011_1000) | (mode << 3);
    changed
}

/// `save` with the page bits (50 to 52, page + 1) of its item `number` set to `page`.
fn with_page(save: &[u8], number: usize, page: u8) -> Vec<u8> {
    let mut changed = save.to_vec();
    let at = item_range(save, number).start + 6;
    changed[at] = (changed[at] & !0b0001_1100) | ((page + 1) << 2);
    changed
}

#[tag(integration)]
#[test]
fn a_move_is_refused_while_the_game_runs() {
    let service = MoveService::new(store(&[]), Game(true), FakeRewriter::default(), ());
    let refused = service.preview(
        Path::new(SAVES),
        MiscItems::Hidden,
        &item("Eikar", 0),
        &grid("Lydia", StoragePage::Stash, None),
    );
    assert_eq!(refused, Err(ItemMoveError::GameRunning));
}

#[tag(integration)]
#[test]
fn an_item_goes_to_a_chosen_free_cell_of_another_character() {
    let moved = preview(
        store(&[]),
        &item("Eikar", 0),
        &grid("Lydia", StoragePage::Stash, Some((5, 5))),
    );
    assert_eq!(moved, Ok(stored(hash(EIKAR, 0), StoragePage::Stash, 5, 5)));
}

#[tag(integration)]
#[test]
fn an_item_goes_to_a_character_of_an_archive_folder() {
    let destination = Destination {
        owner: owner("Archive", "Lydia"),
        target: Target::Grid {
            page: StoragePage::Stash,
            cell: Some(Cell { x: 5, y: 5 }),
        },
    };
    let moved = preview(store(&[]), &item("Eikar", 0), &destination);
    assert_eq!(moved, Ok(stored(hash(EIKAR, 0), StoragePage::Stash, 5, 5)));
}

#[tag(integration)]
#[test]
fn without_a_chosen_cell_the_first_free_one_column_by_column_is_taken() {
    // Lydia's inventory: columns 0 and 1 full, the key on the top cell of column 2
    let moved = preview(
        store(&[]),
        &item("Eikar", 0),
        &grid("Lydia", StoragePage::Inventory, None),
    );
    assert_eq!(
        moved,
        Ok(stored(hash(EIKAR, 0), StoragePage::Inventory, 2, 1))
    );
}

#[tag(integration)]
#[test]
fn a_taken_cell_or_a_cell_outside_the_grid_is_refused() {
    // a grand charm, one column by three rows
    let charm = item("Eikar", 0);
    let on_the_key = grid("Lydia", StoragePage::Inventory, Some((2, 0)));
    assert_eq!(
        preview(store(&[]), &charm, &on_the_key),
        Err(ItemMoveError::Cell(Refusal::Occupied))
    );
    let below_the_cube = grid("Lydia", StoragePage::Cube, Some((0, 2)));
    assert_eq!(
        preview(store(&[]), &charm, &below_the_cube),
        Err(ItemMoveError::Cell(Refusal::OutsideGrid))
    );
}

#[tag(integration)]
#[test]
fn the_cube_takes_an_item_only_if_the_character_has_a_cube() {
    let charm = item("Eikar", 0);
    // Lydia's cube is in her inventory
    assert_eq!(
        preview(store(&[]), &charm, &grid("Lydia", StoragePage::Cube, None)),
        Ok(stored(hash(EIKAR, 0), StoragePage::Cube, 0, 0))
    );
    // Eikar's cube (item 17), put in his personal stash
    let cube_in_the_stash = with_page(EIKAR, 17, 4);
    assert_eq!(
        preview(
            store(&[("Eikar.d2s", Ok(cube_in_the_stash))]),
            &charm,
            &grid("Eikar", StoragePage::Cube, None)
        ),
        Ok(stored(hash(EIKAR, 0), StoragePage::Cube, 0, 0))
    );
    // TotoI has no cube
    assert_eq!(
        preview(store(&[]), &charm, &grid("TotoI", StoragePage::Cube, None)),
        Err(ItemMoveError::NoCube)
    );
}

#[tag(integration)]
#[test]
fn the_horadric_cube_does_not_go_into_itself() {
    // Eikar's cube (item 17), in his inventory, then in his personal stash
    let cube = item("Eikar", 17);
    let into_the_cube = grid("Eikar", StoragePage::Cube, None);
    assert_eq!(
        preview(store(&[]), &cube, &into_the_cube),
        Err(ItemMoveError::CubeIntoItself)
    );
    let cube_in_the_stash = with_page(EIKAR, 17, 4);
    assert_eq!(
        preview(
            store(&[("Eikar.d2s", Ok(cube_in_the_stash))]),
            &cube,
            &into_the_cube
        ),
        Err(ItemMoveError::CubeIntoItself)
    );
}

#[tag(integration)]
#[test]
fn the_horadric_cube_does_not_leave_its_character() {
    let cube = item("Eikar", 17);
    // Lydia has a cube of her own, room in her stash and in her cube
    for page in [
        StoragePage::Stash,
        StoragePage::Inventory,
        StoragePage::Cube,
    ] {
        assert_eq!(
            preview(store(&[]), &cube, &grid("Lydia", page, None)),
            Err(ItemMoveError::CubeLeavesCharacter),
            "{page:?}"
        );
    }
    let archived = Destination {
        owner: owner("Archive", "Lydia"),
        target: Target::Grid {
            page: StoragePage::Stash,
            cell: None,
        },
    };
    assert_eq!(
        preview(store(&[]), &cube, &archived),
        Err(ItemMoveError::CubeLeavesCharacter)
    );
    let shared = Destination {
        owner: owner("", "ModernSharedStashSoftCoreV2.d2i"),
        target: Target::StashTab { tab: 2, cell: None },
    };
    assert_eq!(
        preview(store(&[]), &cube, &shared),
        Err(ItemMoveError::CubeLeavesCharacter)
    );
    assert_eq!(
        preview(
            store(&[]),
            &cube,
            &equip("Lydia", Wearer::Character, Slot::Head)
        ),
        Err(ItemMoveError::CubeLeavesCharacter)
    );
}

#[tag(integration)]
#[test]
fn the_horadric_cube_moves_between_the_inventory_and_the_stash_of_its_character() {
    let cube = item("Eikar", 17);
    let hash = hash(EIKAR, 17);
    for page in [StoragePage::Stash, StoragePage::Inventory] {
        let moved = preview(store(&[]), &cube, &grid("Eikar", page, None));
        assert!(
            matches!(moved, Ok(MovePreview { placement: Placement::Stored { page: to, .. }, item_hash, .. }) if to == page && item_hash == hash),
            "{page:?}: {moved:?}"
        );
    }
    // the cube is not worn: the rules of the equipment refuse it
    for wearer in [Wearer::Character, Wearer::Mercenary] {
        assert!(
            matches!(
                preview(store(&[]), &cube, &equip("Eikar", wearer, Slot::Head)),
                Err(ItemMoveError::Equip(_))
            ),
            "{wearer:?}"
        );
    }
}

#[tag(integration)]
#[test]
fn a_refused_move_of_the_horadric_cube_writes_nothing() {
    let cube = item("Eikar", 17);
    for destination in [
        grid("Lydia", StoragePage::Stash, None),
        grid("Eikar", StoragePage::Cube, None),
    ] {
        let executed = execute(&[], &cube, hash(EIKAR, 17), &destination);
        assert!(
            matches!(
                executed.result,
                Err(ItemMoveError::CubeLeavesCharacter | ItemMoveError::CubeIntoItself)
            ),
            "{destination:?}"
        );
        assert_files(&executed.files, &untouched(&[]));
        assert_eq!(executed.invalidations, 0);
    }
}

#[tag(integration)]
#[test]
fn a_grid_without_room_for_the_item_is_refused() {
    // Radament's Sphere, two columns by four rows
    let refused = preview(
        store(&[]),
        &item("TotoI", 27),
        &grid("Lydia", StoragePage::Inventory, None),
    );
    assert_eq!(refused, Err(ItemMoveError::NoRoom));
}

#[tag(integration)]
#[test]
fn inside_its_file_an_item_leaves_its_own_cells_and_slot() {
    // Eikar's grand charm is at (3, 1) of the inventory
    let same_cells = preview(
        store(&[]),
        &item("Eikar", 0),
        &grid("Eikar", StoragePage::Inventory, Some((3, 1))),
    );
    assert_eq!(
        same_cells,
        Ok(stored(hash(EIKAR, 0), StoragePage::Inventory, 3, 1))
    );
    // Lydia's Wizardspike is in slot 11; her base strength is 29, 32 with two small charms of
    // her inventory (+1, +2)
    let same_slot = preview(
        store(&[]),
        &item("Lydia", 48),
        &equip("Lydia", Wearer::Character, Slot::RightHandSwap),
    );
    assert_eq!(
        same_slot,
        Ok(MovePreview {
            placement: Placement::Equipped { slot: 11 },
            warnings: vec![EquipWarning::Strength {
                required: 38,
                actual: 32,
                base: 29
            }],
            item_hash: hash(LYDIA, 48),
        })
    );
}

#[tag(integration)]
#[test]
fn an_item_does_not_count_for_its_own_requirement() {
    // Eikar's boots (+14 strength), ethereal Scarabshell Boots, need 91 - 10; his strength is
    // 47, 68 with his active items, 54 without the boots
    let same_slot = preview(
        store(&[]),
        &item("Eikar", 24),
        &equip("Eikar", Wearer::Character, Slot::Feet),
    );
    assert_eq!(
        same_slot,
        Ok(MovePreview {
            placement: Placement::Equipped { slot: 9 },
            warnings: vec![EquipWarning::Strength {
                required: 81,
                actual: 54,
                base: 47
            }],
            item_hash: hash(EIKAR, 24),
        })
    );
}

#[tag(integration)]
#[test]
fn an_equipped_item_goes_to_a_grid() {
    // Eikar's Magefist, two by two, goes to the first free cell of Eikar's stash
    let moved = preview(
        store(&[]),
        &item("Eikar", 9),
        &grid("Eikar", StoragePage::Stash, None),
    );
    assert_eq!(moved, Ok(stored(hash(EIKAR, 9), StoragePage::Stash, 0, 0)));
}

#[tag(integration)]
#[test]
fn an_item_is_equipped_with_the_warnings_of_the_preview() {
    // Lycander's Aim, an amazon bow of level 42, for TotoI, a necromancer of level 1,
    // strength 15, dexterity 25
    let moved = preview(
        store(&[]),
        &item("Lydia", 2),
        &equip("TotoI", Wearer::Character, Slot::RightHand),
    );
    assert_eq!(
        moved,
        Ok(MovePreview {
            placement: Placement::Equipped { slot: 4 },
            warnings: vec![
                EquipWarning::Class {
                    required_class_id: 0
                },
                EquipWarning::Level {
                    required: 42,
                    actual: 1
                },
                EquipWarning::Strength {
                    required: 73,
                    actual: 15,
                    base: 15
                },
                EquipWarning::Dexterity {
                    required: 110,
                    actual: 25,
                    base: 25
                },
            ],
            item_hash: hash(LYDIA, 2),
        })
    );
}

#[tag(integration)]
#[test]
fn the_level_warning_is_against_the_complete_required_level() {
    // Lydia's Archer's War Gauntlets of Alacrity: base level 25, level 45 by their affixes;
    // TotoI is of level 1 and of strength 15, War Gauntlets need 110
    let moved = preview(
        store(&[]),
        &item("Lydia", 26),
        &equip("TotoI", Wearer::Character, Slot::Gloves),
    );
    assert_eq!(
        moved,
        Ok(MovePreview {
            placement: Placement::Equipped { slot: 10 },
            warnings: vec![
                EquipWarning::Level {
                    required: 45,
                    actual: 1
                },
                EquipWarning::Strength {
                    required: 110,
                    actual: 15,
                    base: 15
                },
            ],
            item_hash: hash(LYDIA, 26),
        })
    );
}

#[tag(integration)]
#[test]
fn the_required_level_of_the_move_is_the_one_of_the_description() {
    // every item of the character lists of the reference characters, with or without
    // requirement: Lydia's Lycander's Aim (2) requires 42, her Gauntlets of Alacrity (26) 45
    let describer = ItemDescriber::game(GameKind::Warlock);
    let mut levels = Vec::new();
    for save in [EIKAR, LYDIA, TOTO, MULE_III] {
        let character = read_d2s(save).unwrap();
        for item in character.items.iter().chain(&character.merc_items) {
            let described = describer
                .describe_item(item, i32::from(character.level), Language::En)
                .level_req
                .map(i32::unsigned_abs);
            assert_eq!(super::required_level(GameKind::Warlock, item), described);
            levels.push(described);
        }
    }
    let lydia = read_d2s(LYDIA).unwrap();
    assert_eq!(
        super::required_level(GameKind::Warlock, &lydia.items[2]),
        Some(42)
    );
    assert_eq!(
        super::required_level(GameKind::Warlock, &lydia.items[26]),
        Some(45)
    );
    assert!(levels.contains(&None));
}

#[tag(unit)]
#[test]
fn the_required_level_of_the_move_is_that_of_the_tables_of_the_kind_of_game() {
    // The Battlebranch requires level 25 in the Expansion, 17 in Reign of the Warlock
    let battlebranch = Item {
        code: "pax".to_owned(),
        quality: QualityData::Unique { row: 51 },
        ..Item::new(0)
    };
    assert_eq!(
        super::required_level(GameKind::Expansion, &battlebranch),
        Some(25)
    );
    assert_eq!(
        super::required_level(GameKind::Warlock, &battlebranch),
        Some(17)
    );
}

#[tag(unit)]
#[test]
fn a_save_is_of_the_kind_of_its_character_or_of_the_name_of_its_stash() {
    let character = |game_version| {
        Save::Character(Box::new(Character {
            game_version,
            ..Character::default()
        }))
    };
    let kind = |file: &str, save: &Save| super::save_kind((Path::new(file), save));
    assert_eq!(kind("A.d2s", &character(2)), GameKind::Expansion);
    assert_eq!(kind("A.d2s", &character(3)), GameKind::Warlock);
    // a character of an unknown game version is described as one of Reign of the Warlock
    assert_eq!(kind("A.d2s", &character(4)), GameKind::Warlock);
    let stash = Save::Stash(Vec::new());
    assert_eq!(
        kind("C:\\saves\\SharedStashSoftCoreV2.d2i", &stash),
        GameKind::Expansion
    );
    assert_eq!(
        kind("C:\\saves\\ModernSharedStashSoftCoreV2.d2i", &stash),
        GameKind::Warlock
    );
}

#[tag(integration)]
#[test]
fn a_slot_that_does_not_take_the_item_is_refused() {
    let amulet_on_the_head = preview(
        store(&[]),
        &item("Eikar", 16),
        &equip("TotoI", Wearer::Character, Slot::Head),
    );
    assert_eq!(
        amulet_on_the_head,
        Err(ItemMoveError::Equip(EquipRefusal::WrongSlot {
            accepted: vec![Slot::Neck]
        }))
    );
    let on_a_taken_neck = preview(
        store(&[]),
        &item("Eikar", 19),
        &equip("Lydia", Wearer::Character, Slot::Neck),
    );
    assert_eq!(
        on_a_taken_neck,
        Err(ItemMoveError::Equip(EquipRefusal::SlotTaken))
    );
}

#[tag(integration)]
#[test]
fn the_mercenary_is_equipped_by_its_own_rule() {
    // Eikar's helm on the free head of Lydia's mercenary, a desert mercenary
    let helm = preview(
        store(&[]),
        &item("Eikar", 13),
        &equip("Lydia", Wearer::Mercenary, Slot::Head),
    );
    assert_eq!(
        helm,
        Ok(MovePreview {
            placement: Placement::Equipped { slot: 1 },
            warnings: Vec::new(),
            item_hash: hash(EIKAR, 13),
        })
    );
    // a mercenary wears no amulet
    let amulet = preview(
        store(&[]),
        &item("Eikar", 16),
        &equip("Lydia", Wearer::Mercenary, Slot::Neck),
    );
    assert_eq!(
        amulet,
        Err(ItemMoveError::Equip(EquipRefusal::NotAMercenarySlot))
    );
}

/// Offset of the experience of the mercenary (32 bits) in the header of a `.d2s` of
/// version 105.
const MERCENARY_EXPERIENCE: usize = 171;

/// `save`, of version 105, with the experience of its mercenary set to `experience`.
fn with_mercenary_experience(save: &[u8], experience: u32) -> Vec<u8> {
    let mut bytes = save.to_vec();
    bytes[MERCENARY_EXPERIENCE..MERCENARY_EXPERIENCE + 4]
        .copy_from_slice(&experience.to_le_bytes());
    assert_eq!(
        read_d2s(&bytes).expect("readable").mercenary_experience,
        Some(experience)
    );
    bytes
}

#[tag(integration)]
#[test]
fn the_mercenary_is_warned_against_its_own_level() {
    // Eikar's Harlequin Crest requires level 62; Lydia's mercenary is of level 94, and of
    // level 1 once its experience is set to 0
    let veteran = preview(
        store(&[]),
        &item("Eikar", 13),
        &equip("Lydia", Wearer::Mercenary, Slot::Head),
    );
    assert_eq!(veteran.map(|preview| preview.warnings), Ok(Vec::new()));
    let beginner = preview(
        store(&[("Lydia.d2s", Ok(with_mercenary_experience(LYDIA, 0)))]),
        &item("Eikar", 13),
        &equip("Lydia", Wearer::Mercenary, Slot::Head),
    );
    assert_eq!(
        beginner,
        Ok(MovePreview {
            placement: Placement::Equipped { slot: 1 },
            warnings: vec![EquipWarning::Level {
                required: 62,
                actual: 1
            }],
            item_hash: hash(EIKAR, 13),
        })
    );
}

#[tag(integration)]
#[test]
fn an_item_of_the_mercenary_can_be_moved() {
    // Eikar's mercenary wears a copy of Eikar's helm: item 38, after the 38 of Eikar
    let helm = item_range(EIKAR, 13);
    let with_helm = insert_item(EIKAR, ListKind::Mercenary, &EIKAR[helm], 105).unwrap();
    let moved = preview(
        store(&[("Eikar.d2s", Ok(with_helm))]),
        &item("Eikar", 38),
        &grid("Eikar", StoragePage::Stash, None),
    );
    assert_eq!(moved, Ok(stored(hash(EIKAR, 13), StoragePage::Stash, 0, 0)));
}

#[tag(integration)]
#[test]
fn inside_its_file_an_item_of_the_mercenary_leaves_its_own_slot() {
    // Eikar's mercenary wears a copy of Eikar's helm on its head: item 38
    let helm = item_range(EIKAR, 13);
    let with_helm = insert_item(EIKAR, ListKind::Mercenary, &EIKAR[helm], 105).unwrap();
    let same_slot = preview(
        store(&[("Eikar.d2s", Ok(with_helm))]),
        &item("Eikar", 38),
        &equip("Eikar", Wearer::Mercenary, Slot::Head),
    );
    assert_eq!(
        same_slot,
        Ok(MovePreview {
            placement: Placement::Equipped { slot: 1 },
            warnings: Vec::new(),
            item_hash: hash(EIKAR, 13),
        })
    );
}

#[tag(integration)]
#[test]
fn files_of_different_versions_are_refused() {
    let refused = preview(
        store(&[]),
        &item("MuleItemIII", 16),
        &grid("Eikar", StoragePage::Inventory, None),
    );
    assert_eq!(
        refused,
        Err(ItemMoveError::VersionMismatch {
            source_version: 99,
            destination: 105
        })
    );
}

#[tag(integration)]
#[test]
fn an_unknown_character_or_item_is_not_found() {
    assert_eq!(
        preview(
            store(&[]),
            &item("Nobody", 0),
            &grid("Lydia", StoragePage::Stash, None)
        ),
        Err(ItemMoveError::CharacterNotFound(owner("", "Nobody")))
    );
    assert_eq!(
        preview(
            store(&[]),
            &item("Eikar", 0),
            &grid("Nobody", StoragePage::Stash, None)
        ),
        Err(ItemMoveError::CharacterNotFound(owner("", "Nobody")))
    );
    assert_eq!(
        preview(
            store(&[]),
            &item("Eikar", 38),
            &grid("Lydia", StoragePage::Stash, None)
        ),
        Err(ItemMoveError::ItemNotFound(item("Eikar", 38)))
    );
}

#[tag(integration)]
#[test]
fn a_save_that_cannot_be_read_is_reported() {
    let unreadable = preview(
        store(&[("Lydia.d2s", Err("locked"))]),
        &item("Lydia", 0),
        &grid("Eikar", StoragePage::Stash, None),
    );
    assert_eq!(
        unreadable,
        Err(ItemMoveError::Store(SaveStoreError::Unreadable {
            file: saves("Lydia.d2s"),
            reason: "locked".to_owned(),
        }))
    );
    // a folder that exists but cannot be listed is a failure of the disk, not a missing save
    let unlistable = preview(
        store(&[]).with_unlistable(""),
        &item("Lydia", 0),
        &grid("Eikar", StoragePage::Stash, None),
    );
    assert_eq!(
        unlistable,
        Err(ItemMoveError::Store(SaveStoreError::Unlistable {
            folder: PathBuf::from(SAVES),
            reason: "absent".to_owned(),
        }))
    );
}

#[tag(integration)]
#[test]
fn a_folder_that_is_not_an_archive_folder_or_does_not_exist_holds_no_save() {
    let in_an_invalid_folder = ItemId {
        owner: owner("Arch:ive", "Lydia"),
        number: 0,
    };
    assert_eq!(
        preview(
            store(&[]),
            &in_an_invalid_folder,
            &grid("Eikar", StoragePage::Stash, None)
        ),
        Err(ItemMoveError::CharacterNotFound(owner("Arch:ive", "Lydia")))
    );
    let in_a_missing_folder = ItemId {
        owner: owner("Missing", "Lydia"),
        number: 0,
    };
    assert_eq!(
        preview(
            store(&[]),
            &in_a_missing_folder,
            &grid("Eikar", StoragePage::Stash, None)
        ),
        Err(ItemMoveError::CharacterNotFound(owner("Missing", "Lydia")))
    );
    // nor a shared stash, as a source or as a destination
    let stash_in_a_missing_folder = ItemId {
        owner: owner("Missing", "ModernSharedStashSoftCoreV2.d2i"),
        number: 0,
    };
    assert_eq!(
        preview(
            store(&[]),
            &stash_in_a_missing_folder,
            &grid("Eikar", StoragePage::Stash, None)
        ),
        Err(ItemMoveError::StashNotFound(owner(
            "Missing",
            "ModernSharedStashSoftCoreV2.d2i"
        )))
    );
    let to_a_missing_folder = Destination {
        owner: owner("Missing", "Lydia"),
        target: Target::Grid {
            page: StoragePage::Stash,
            cell: None,
        },
    };
    assert_eq!(
        preview(store(&[]), &item("Eikar", 0), &to_a_missing_folder),
        Err(ItemMoveError::CharacterNotFound(owner("Missing", "Lydia")))
    );
}

#[tag(unit)]
#[test]
fn every_error_has_an_english_text_for_the_logs() {
    let unreadable = SaveStoreError::Unreadable {
        file: saves("Lydia.d2s"),
        reason: "locked".to_owned(),
    };
    let texts = [
        (ItemMoveError::GameRunning, "the game is running"),
        (
            ItemMoveError::CharacterNotFound(owner("Archive", "Lydia")),
            "no save of the character Archive/Lydia",
        ),
        (
            ItemMoveError::StashNotFound(owner("Archive", "ModernSharedStashSoftCoreV2.d2i")),
            "no shared stash Archive/ModernSharedStashSoftCoreV2.d2i",
        ),
        (
            ItemMoveError::TargetNotInSave(Target::StashTab { tab: 2, cell: None }),
            "the save has no such place: StashTab { tab: 2, cell: None }",
        ),
        (ItemMoveError::NoSuchTab(6), "the shared stash has no tab 6"),
        (
            ItemMoveError::Store(unreadable.clone()),
            "the saves could not be read",
        ),
        (
            ItemMoveError::Unreadable {
                file: PathBuf::from("Lydia.d2s"),
                error: ReadError::InvalidSignature { found: 1 },
            },
            "Lydia.d2s cannot be read entirely",
        ),
        (
            ItemMoveError::ItemNotFound(item("Eikar", 38)),
            "no item 38 for the character",
        ),
        (
            ItemMoveError::SourceNotAllowed(RefusedSource::Mode(Mode::Belt)),
            "the item cannot be moved from where it lies: Mode(Belt)",
        ),
        (
            ItemMoveError::VersionMismatch {
                source_version: 99,
                destination: 105,
            },
            "item of a save of version 99, destination of version 105",
        ),
        (
            ItemMoveError::UnknownSize,
            "the size of the item is unknown",
        ),
        (
            ItemMoveError::CubeLeavesCharacter,
            "the Horadric Cube cannot leave its character",
        ),
        (
            ItemMoveError::CubeIntoItself,
            "the Horadric Cube cannot go into itself",
        ),
        (ItemMoveError::NoCube, "the character has no Horadric Cube"),
        (
            ItemMoveError::UniqueCharmAlreadyInInventory(359, GameKind::Warlock),
            "the inventory already holds the unique charm 359",
        ),
        (ItemMoveError::NoRoom, "no room for the item"),
        (
            ItemMoveError::Cell(Refusal::Occupied),
            "the chosen cell is refused: Occupied",
        ),
        (
            ItemMoveError::Equip(EquipRefusal::SlotTaken),
            "the item cannot be equipped: SlotTaken",
        ),
        (
            ItemMoveError::ItemChanged(item("Eikar", 0)),
            "the item 0 changed since it was seen",
        ),
        (
            ItemMoveError::Graft(GraftError::ListFull(ListKind::Character)),
            "the item cannot be grafted",
        ),
        (
            ItemMoveError::RewriteCheckFailed {
                file: PathBuf::from("Lydia.d2s"),
            },
            "Lydia.d2s does not read back as expected once rewritten",
        ),
        (
            ItemMoveError::StashGraft(StashGraftError::NoTab(7)),
            "the item cannot be grafted in the shared stash",
        ),
        (
            ItemMoveError::Rewrite(RewriteError::Failed {
                step: RewriteStep::Replace,
                file: saves("Lydia.d2s"),
                cause: unreadable.clone(),
            }),
            "the saves could not be rewritten",
        ),
    ];
    for (error, text) in texts {
        assert_eq!(error.to_string(), text);
    }
}

#[tag(unit)]
#[test]
fn a_store_or_reading_error_is_given_as_the_source() {
    let unreadable = SaveStoreError::Unreadable {
        file: saves("Lydia.d2s"),
        reason: "locked".to_owned(),
    };
    let store = ItemMoveError::Store(unreadable.clone());
    assert_eq!(
        store.source().map(ToString::to_string),
        Some(unreadable.to_string())
    );
    let signature = ReadError::InvalidSignature { found: 1 };
    let reading = ItemMoveError::Unreadable {
        file: PathBuf::from("Lydia.d2s"),
        error: signature.clone(),
    };
    assert_eq!(
        reading.source().map(ToString::to_string),
        Some(signature.to_string())
    );
    let full = GraftError::ListFull(ListKind::Character);
    assert_eq!(
        ItemMoveError::Graft(full.clone())
            .source()
            .map(ToString::to_string),
        Some(full.to_string())
    );
    let no_tab = StashGraftError::NoTab(7);
    assert_eq!(
        ItemMoveError::StashGraft(no_tab.clone())
            .source()
            .map(ToString::to_string),
        Some(no_tab.to_string())
    );
    let failed = || RewriteError::Failed {
        step: RewriteStep::Replace,
        file: saves("Lydia.d2s"),
        cause: unreadable.clone(),
    };
    assert_eq!(
        ItemMoveError::Rewrite(failed())
            .source()
            .map(ToString::to_string),
        Some(failed().to_string())
    );
    assert!(ItemMoveError::NoRoom.source().is_none());
}

#[tag(integration)]
#[test]
fn a_source_or_destination_with_a_reading_error_is_refused() {
    let mut not_a_save = LYDIA.to_vec();
    not_a_save[0] = 0x54;
    let source = preview(
        store(&[("Lydia.d2s", Ok(not_a_save))]),
        &item("Lydia", 0),
        &grid("Eikar", StoragePage::Stash, None),
    );
    assert_eq!(
        source,
        Err(ItemMoveError::Unreadable {
            file: saves("Lydia.d2s"),
            error: ReadError::InvalidSignature { found: 0xAA55_AA54 },
        })
    );
    let mut broken_items = EIKAR.to_vec();
    broken_items[corpse_section(EIKAR)] = b'X';
    let destination = preview(
        store(&[("Eikar.d2s", Ok(broken_items))]),
        &item("Lydia", 0),
        &grid("Eikar", StoragePage::Stash, None),
    );
    assert_eq!(
        destination,
        Err(ItemMoveError::Unreadable {
            file: saves("Eikar.d2s"),
            error: ReadError::MissingSection {
                section: Section::Corpses
            },
        })
    );
}

#[tag(integration)]
#[test]
fn an_item_of_the_belt_of_the_cursor_or_of_another_page_is_not_moved() {
    let to_lydia = grid("Lydia", StoragePage::Stash, None);
    // Eikar's item 11 is a potion of the belt
    assert_eq!(
        preview(store(&[]), &item("Eikar", 11), &to_lydia),
        Err(ItemMoveError::SourceNotAllowed(RefusedSource::Mode(
            Mode::Belt
        )))
    );
    for (mode, refused) in [(4, Mode::Cursor), (5, Mode::Other(5))] {
        let changed = with_mode(EIKAR, 0, mode);
        assert_eq!(
            preview(
                store(&[("Eikar.d2s", Ok(changed))]),
                &item("Eikar", 0),
                &to_lydia
            ),
            Err(ItemMoveError::SourceNotAllowed(RefusedSource::Mode(
                refused
            )))
        );
    }
    let on_page_two = with_page(EIKAR, 0, 2);
    assert_eq!(
        preview(
            store(&[("Eikar.d2s", Ok(on_page_two))]),
            &item("Eikar", 0),
            &to_lydia
        ),
        Err(ItemMoveError::SourceNotAllowed(RefusedSource::Elsewhere))
    );
}

#[tag(integration)]
#[test]
fn an_item_of_a_corpse_or_of_the_golem_is_not_moved() {
    let charm = EIKAR[item_range(EIKAR, 2)].to_vec();
    let at = corpse_section(EIKAR);
    // one corpse (12 bytes) holding the charm, instead of no corpse
    let corpse = [b"JM\x01\x00".as_slice(), &[0; 12], b"JM\x01\x00", &charm].concat();
    let with_corpse = [&EIKAR[..at], &corpse, &EIKAR[at + 4..]].concat();
    // after the corpses: `jf`, the empty list of the mercenary, then `kf` and the golem flag
    let flag = at + 12;
    let with_golem = [&EIKAR[..flag], &[1], &charm, &EIKAR[flag + 1..]].concat();
    let to_lydia = grid("Lydia", StoragePage::Stash, None);
    for (save, refused) in [
        (with_corpse, RefusedSource::Corpse),
        (with_golem, RefusedSource::Golem),
    ] {
        assert_eq!(
            preview(
                store(&[("Eikar.d2s", Ok(save))]),
                &item("Eikar", 38),
                &to_lydia
            ),
            Err(ItemMoveError::SourceNotAllowed(refused))
        );
    }
}

#[tag(integration)]
#[test]
fn an_item_moves_to_another_character_after_a_safety_copy_of_both_files() {
    let charm = item_range(EIKAR, 0);
    let executed = execute(
        &[],
        &item("Eikar", 0),
        hash(EIKAR, 0),
        &grid("Lydia", StoragePage::Stash, Some((5, 5))),
    );
    assert_eq!(
        executed.result,
        Ok(stored(hash(EIKAR, 0), StoragePage::Stash, 5, 5))
    );
    let in_the_stash = Placement::Stored {
        page: StoragePage::Stash,
        x: 5,
        y: 5,
    };
    let placed = place_item(&EIKAR[charm.clone()], 105, in_the_stash).unwrap();
    let mut expected = untouched(&[]);
    expected.insert(
        saves("Eikar.d2s"),
        remove_item(EIKAR, ListKind::Character, charm).unwrap(),
    );
    expected.insert(saves("Eikar.d2s.bak"), EIKAR.to_vec());
    expected.insert(
        saves("Lydia.d2s"),
        insert_item(LYDIA, ListKind::Character, &placed, 105).unwrap(),
    );
    expected.insert(saves("Lydia.d2s.bak"), LYDIA.to_vec());
    assert_files(&executed.files, &expected);
    assert_eq!(executed.invalidations, 1);
    // read again: the charm is in Lydia's stash, no longer with Eikar
    let identifier = read_d2s(EIKAR).unwrap().items[0].identifier;
    let lydia = read_d2s(&executed.files[&saves("Lydia.d2s")]).unwrap();
    let moved = lydia.items.last().unwrap();
    assert_eq!(
        (moved.identifier, moved.page, moved.x, moved.y),
        (identifier, Some(4), 5, 5)
    );
    let eikar = read_d2s(&executed.files[&saves("Eikar.d2s")]).unwrap();
    assert!(eikar.items.iter().all(|item| item.identifier != identifier));
}

#[tag(integration)]
#[test]
fn inside_its_file_an_item_moves_in_place() {
    let to_the_stash = grid("Eikar", StoragePage::Stash, None);
    let seen = preview(store(&[]), &item("Eikar", 0), &to_the_stash).unwrap();
    let executed = execute(&[], &item("Eikar", 0), hash(EIKAR, 0), &to_the_stash);
    assert_eq!(executed.result, Ok(seen.clone()));
    let mut expected = untouched(&[]);
    expected.insert(
        saves("Eikar.d2s"),
        move_item(
            EIKAR,
            ListKind::Character,
            item_range(EIKAR, 0),
            seen.placement,
        )
        .unwrap(),
    );
    expected.insert(saves("Eikar.d2s.bak"), EIKAR.to_vec());
    assert_files(&executed.files, &expected);
    assert_eq!(executed.invalidations, 1);
}

#[tag(integration)]
#[test]
fn an_item_of_the_mercenary_moves_to_its_character() {
    // Eikar's mercenary wears a copy of Eikar's helm: item 38, after the 38 of Eikar
    let helm = item_range(EIKAR, 13);
    let with_helm = insert_item(EIKAR, ListKind::Mercenary, &EIKAR[helm.clone()], 105).unwrap();
    let changed = [("Eikar.d2s", Ok(with_helm.clone()))];
    let to_the_stash = grid("Eikar", StoragePage::Stash, None);
    let seen = preview(store(&changed), &item("Eikar", 38), &to_the_stash).unwrap();
    let executed = execute(&changed, &item("Eikar", 38), hash(EIKAR, 13), &to_the_stash);
    assert_eq!(executed.result, Ok(seen.clone()));
    let worn = read_d2s(&with_helm).unwrap().merc_items[0]
        .byte_range
        .clone();
    let without = remove_item(&with_helm, ListKind::Mercenary, worn).unwrap();
    let placed = place_item(&EIKAR[helm], 105, seen.placement).unwrap();
    let mut expected = untouched(&changed);
    expected.insert(
        saves("Eikar.d2s"),
        insert_item(&without, ListKind::Character, &placed, 105).unwrap(),
    );
    expected.insert(saves("Eikar.d2s.bak"), with_helm);
    assert_files(&executed.files, &expected);
    assert_eq!(executed.invalidations, 1);
}

#[tag(integration)]
#[test]
fn an_item_is_equipped_on_another_character() {
    // Lycander's Aim, an amazon bow, in TotoI's right hand
    let bow = item_range(LYDIA, 2);
    let executed = execute(
        &[],
        &item("Lydia", 2),
        hash(LYDIA, 2),
        &equip("TotoI", Wearer::Character, Slot::RightHand),
    );
    assert_eq!(
        executed.result.map(|done| done.placement),
        Ok(Placement::Equipped { slot: 4 })
    );
    let placed = place_item(&LYDIA[bow.clone()], 105, Placement::Equipped { slot: 4 }).unwrap();
    let mut expected = untouched(&[]);
    expected.insert(
        saves("Lydia.d2s"),
        remove_item(LYDIA, ListKind::Character, bow).unwrap(),
    );
    expected.insert(saves("Lydia.d2s.bak"), LYDIA.to_vec());
    expected.insert(
        saves("TotoI.d2s"),
        insert_item(TOTO, ListKind::Character, &placed, 105).unwrap(),
    );
    expected.insert(saves("TotoI.d2s.bak"), TOTO.to_vec());
    assert_files(&executed.files, &expected);
    assert_eq!(executed.invalidations, 1);
}

#[tag(integration)]
#[test]
fn an_item_is_equipped_on_the_mercenary_of_another_character() {
    // Eikar's helm on the free head of Lydia's mercenary
    let helm = item_range(EIKAR, 13);
    let executed = execute(
        &[],
        &item("Eikar", 13),
        hash(EIKAR, 13),
        &equip("Lydia", Wearer::Mercenary, Slot::Head),
    );
    assert_eq!(
        executed.result.map(|done| done.placement),
        Ok(Placement::Equipped { slot: 1 })
    );
    let placed = place_item(&EIKAR[helm.clone()], 105, Placement::Equipped { slot: 1 }).unwrap();
    let mut expected = untouched(&[]);
    expected.insert(
        saves("Eikar.d2s"),
        remove_item(EIKAR, ListKind::Character, helm).unwrap(),
    );
    expected.insert(saves("Eikar.d2s.bak"), EIKAR.to_vec());
    expected.insert(
        saves("Lydia.d2s"),
        insert_item(LYDIA, ListKind::Mercenary, &placed, 105).unwrap(),
    );
    expected.insert(saves("Lydia.d2s.bak"), LYDIA.to_vec());
    assert_files(&executed.files, &expected);
    assert_eq!(executed.invalidations, 1);
}

#[tag(integration)]
#[test]
fn a_refused_move_writes_nothing() {
    let while_the_game_runs = execute_with(
        Game(true),
        rewriter(&[]),
        &[],
        &item("Eikar", 0),
        hash(EIKAR, 0),
        &grid("Lydia", StoragePage::Stash, None),
    );
    assert_eq!(while_the_game_runs.result, Err(ItemMoveError::GameRunning));
    // Radament's Sphere, two columns by four rows, does not fit in Lydia's inventory
    let without_room = execute(
        &[],
        &item("TotoI", 27),
        hash(TOTO, 27),
        &grid("Lydia", StoragePage::Inventory, None),
    );
    assert_eq!(without_room.result, Err(ItemMoveError::NoRoom));
    for refused in [while_the_game_runs, without_room] {
        assert_files(&refused.files, &untouched(&[]));
        assert_eq!(refused.invalidations, 0);
    }
}

#[tag(integration)]
#[test]
fn an_item_that_changed_since_it_was_seen_is_not_moved() {
    // the item 0 of Eikar was seen with the hash of his item 1
    let executed = execute(
        &[],
        &item("Eikar", 0),
        hash(EIKAR, 1),
        &grid("Lydia", StoragePage::Stash, None),
    );
    assert_eq!(
        executed.result,
        Err(ItemMoveError::ItemChanged(item("Eikar", 0)))
    );
    assert_files(&executed.files, &untouched(&[]));
    assert_eq!(executed.invalidations, 0);
}

#[tag(integration)]
#[test]
fn a_full_destination_list_is_refused() {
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
        &item("Eikar", 0),
        hash(EIKAR, 0),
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
fn a_failed_rewrite_is_reported_and_changes_no_save() {
    let executed = execute_with(
        Game(false),
        rewriter(&[]).refusing(Operation::Replace, "saves/Lydia.d2s"),
        &[],
        &item("Eikar", 0),
        hash(EIKAR, 0),
        &grid("Lydia", StoragePage::Stash, Some((5, 5))),
    );
    assert_eq!(
        executed.result,
        Err(ItemMoveError::Rewrite(RewriteError::Failed {
            step: RewriteStep::Replace,
            file: saves("Lydia.d2s"),
            cause: SaveStoreError::Unwritable {
                path: saves("Lydia.d2s"),
                reason: "refused".to_owned(),
            },
        }))
    );
    // both saves untouched, with their safety copies
    let mut expected = untouched(&[]);
    expected.insert(saves("Eikar.d2s.bak"), EIKAR.to_vec());
    expected.insert(saves("Lydia.d2s.bak"), LYDIA.to_vec());
    assert_files(&executed.files, &expected);
    // the snapshot is invalidated once a rewrite was attempted
    assert_eq!(executed.invalidations, 1);
}

#[tag(integration)]
#[test]
fn a_rewritten_file_must_read_back_with_the_expected_items() {
    let file = saves("Eikar.d2s");
    let failed = || {
        Err(ItemMoveError::RewriteCheckFailed {
            file: saves("Eikar.d2s"),
        })
    };
    let without = remove_item(EIKAR, ListKind::Character, item_range(EIKAR, 0)).unwrap();
    let mut expected = lists(EIKAR);
    expected[0].remove(0);
    assert_eq!(verify_rewrite(&file, &without, &expected), Ok(()));
    // the item is still in the file
    assert_eq!(verify_rewrite(&file, EIKAR, &expected), failed());
    // the file cannot be read
    assert_eq!(verify_rewrite(&file, &without[..100], &expected), failed());
    // the items of the file cannot all be read
    let mut broken_items = EIKAR.to_vec();
    broken_items[corpse_section(EIKAR)] = b'X';
    assert_eq!(
        verify_rewrite(&file, &broken_items, &lists(EIKAR)),
        failed()
    );
}
