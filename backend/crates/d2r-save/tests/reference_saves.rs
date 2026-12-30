//! Reading of the reference saves (copies of real saves, read only), checked against a few
//! values of `backend/testdata/golden/parse/<name>.json`.

use std::path::Path;

use d2r_game_data::save_codec::CodecTables;
use d2r_save::bit_reader::BitReader;
use d2r_save::character::{
    Character, FIXED_POINT, QUEST_COUNT, SkillButtons, WAYPOINT_COUNT, read_d2s,
};
use d2r_save::chronicle::{Chronicle, ChronicleFind};
use d2r_save::item::{Item, ItemListSpan, Mode, QualityData, read_item};
use d2r_save::item_position::{Placement, StoragePage, place_item};
use d2r_save::stash::{TAB_SIZE_OFFSET, TabKind, read_d2i};
use d2r_save::weapon_set::WeaponSet;
use d2r_test_tag::tag;

/// Bytes of a save of `backend/testdata/saves/` (copies of real saves).
fn bytes(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/saves")
        .join(name);
    std::fs::read(&path).unwrap()
}

/// Reads a character of `backend/testdata/saves/`.
fn read(name: &str) -> Character {
    read_d2s(&bytes(name)).unwrap()
}

/// The save `bytes` whose header tells that the tab I was in hand: its slots and its buttons are
/// then read in the order of the file.
fn with_tab_i_in_hand(mut bytes: Vec<u8>) -> Vec<u8> {
    bytes[16..20].copy_from_slice(&0_u32.to_le_bytes());
    bytes
}

#[tag(integration)]
#[test]
fn reads_a_recent_character() {
    let character = read("Eikar.d2s");
    assert_eq!(character.version, 105);
    assert_eq!(character.name, "Eikar");
    assert_eq!(character.class_id, 7);
    assert_eq!(character.level, 95);
    assert!(character.dead);
    assert!(!character.hardcore);
    assert!(!character.ladder);
    assert!(character.expansion);
    assert_eq!(character.game_version, 3);
    assert_eq!(character.last_save_time, 1_795_638_781);
    assert_eq!(character.gold, 123_191);
    assert_eq!(character.stash_gold, 2_500_000);
    assert!(character.has_mercenary);
    assert_eq!(character.item_error, None);
    assert_eq!(character.items.len(), 38);
    assert!(character.corpse_items.is_empty());
    assert!(character.merc_items.is_empty());
    assert!(character.golem_items.is_empty());
    let first = &character.items[0];
    assert_eq!((first.code.as_str(), first.x, first.y), ("cm3", 3, 1));
    assert_eq!(first.quality, QualityData::Unique { row: 402 });
}

#[tag(integration)]
#[test]
fn reads_a_mule_without_mercenary() {
    let character = read("Mule-OneHand.d2s");
    assert_eq!(character.name, "Mule-OneHand");
    assert_eq!(character.class_id, 1);
    assert_eq!(character.level, 1);
    assert!(!character.dead);
    assert!(!character.has_mercenary);
    assert_eq!((character.gold, character.stash_gold), (0, 0));
    assert_eq!(character.items.len(), 26);
    assert_eq!(character.item_error, None);
}

#[tag(integration)]
#[test]
fn keeps_the_type_of_the_mercenary_of_the_reference_characters() {
    for (file, mercenary_type) in [
        ("Baltazar.d2s", Some(34)),
        ("Clood.d2s", Some(10)),
        ("Eikar.d2s", Some(34)),
        ("Ilda.d2s", Some(12)),
        ("Lydia.d2s", Some(11)),
        ("Mule-OneHand.d2s", None),
        ("MuleItemIII.d2s", None),
        ("MuleItemV.d2s", None),
        ("MuleItemVI.d2s", None),
        ("Picsou.d2s", Some(10)),
        ("Qarom.d2s", Some(11)),
        ("TotoI.d2s", None),
    ] {
        assert_eq!(read(file).mercenary_type, mercenary_type, "{file}");
    }
}

#[tag(integration)]
#[test]
fn keeps_the_experience_of_the_mercenary_of_the_reference_characters() {
    for (file, mercenary_experience) in [
        ("Baltazar.d2s", Some(83_669_480)),
        ("Clood.d2s", Some(91_452_864)),
        ("Eikar.d2s", Some(110_609_912)),
        ("Ilda.d2s", Some(96_746_406)),
        ("Lydia.d2s", Some(100_734_770)),
        ("Mule-OneHand.d2s", None),
        ("MuleItemIII.d2s", None),
        ("MuleItemV.d2s", None),
        ("MuleItemVI.d2s", None),
        ("Picsou.d2s", Some(51_303_788)),
        ("Qarom.d2s", Some(66_990_534)),
        ("TotoI.d2s", None),
    ] {
        assert_eq!(
            read(file).mercenary_experience,
            mercenary_experience,
            "{file}"
        );
    }
}

#[tag(integration)]
#[test]
fn reads_anya_s_scrolls_of_the_reference_characters() {
    // Ilda: the game shows her resistances with the three scrolls read
    for (file, anya_scrolls) in [
        ("Baltazar.d2s", [true; 3]),
        ("Clood.d2s", [true; 3]),
        ("Eikar.d2s", [true; 3]),
        ("Ilda.d2s", [true; 3]),
        ("Lydia.d2s", [true; 3]),
        ("Mule-OneHand.d2s", [false; 3]),
        ("MuleItemIII.d2s", [false; 3]),
        ("MuleItemV.d2s", [false; 3]),
        ("MuleItemVI.d2s", [false; 3]),
        ("Picsou.d2s", [true; 3]),
        ("Qarom.d2s", [true; 3]),
        ("TotoI.d2s", [false; 3]),
    ] {
        assert_eq!(read(file).anya_scrolls, anya_scrolls, "{file}");
    }
}

#[tag(integration)]
#[test]
fn reads_the_quests_and_waypoints_of_the_reference_characters() {
    let eikar = read("Eikar.d2s");
    // Normal: Sisters' Burial Grounds, Tools of the Trade; Nightmare: Sisters' Burial Grounds
    assert_eq!(
        (eikar.quests[0][1], eikar.quests[0][2], eikar.quests[1][1]),
        (0x101D, 0x804A, 0x000C)
    );
    // Hell waypoint bytes `ff ff ff ff 7f`: the 39 waypoints
    assert_eq!(read("Ilda.d2s").waypoints[2], [true; WAYPOINT_COUNT]);
    // the mules never left the Rogue Encampment
    let mut encampment_only = [false; WAYPOINT_COUNT];
    encampment_only[0] = true;
    for file in [
        "Mule-OneHand.d2s",
        "MuleItemIII.d2s",
        "MuleItemV.d2s",
        "MuleItemVI.d2s",
        "TotoI.d2s",
    ] {
        let mule = read(file);
        assert_eq!(mule.quests, [[0; QUEST_COUNT]; 3], "{file}");
        assert_eq!(mule.waypoints, [encampment_only; 3], "{file}");
    }
}

#[tag(integration)]
#[test]
fn reads_the_older_formats() {
    for (file, version, name, items, last_save_time) in [
        ("MuleItemIII.d2s", 99, "MuleItemIII", 32, 1_676_994_668),
        ("MuleItemVI.d2s", 98, "MuleItemVI", 36, 1_653_822_418),
        ("MuleItemV.d2s", 97, "MuleItemV", 36, 1_642_204_110),
    ] {
        let character = read(file);
        assert_eq!(character.version, version, "{file}");
        assert_eq!(character.name, name, "{file}");
        assert_eq!(character.class_id, 4, "{file}");
        assert_eq!(character.level, 1, "{file}");
        assert!(character.expansion, "{file}");
        assert_eq!(character.game_version, 3, "{file}");
        assert_eq!(character.last_save_time, last_save_time, "{file}");
        assert_eq!(character.items.len(), items, "{file}");
        assert_eq!(character.item_error, None, "{file}");
    }
}

/// Starting strength and dexterity of a sorceress and of a barbarian (`str` and `dex` of
/// `charstats.txt`, `d2r-game-data/donnees/excel/`): a level 1 character has spent no point.
const SORCERESS_START: (u32, u32) = (10, 25);
const BARBARIAN_START: (u32, u32) = (30, 20);
/// Starting strength and dexterity of the warlock (`charstats.txt`).
const WARLOCK_START: (u32, u32) = (15, 20);

#[tag(integration)]
#[test]
fn reads_the_base_strength_and_dexterity() {
    let base = |character: &Character| (character.strength, character.dexterity);
    assert_eq!(base(&read("Mule-OneHand.d2s")), SORCERESS_START);
    for file in ["MuleItemIII.d2s", "MuleItemVI.d2s", "MuleItemV.d2s"] {
        assert_eq!(base(&read(file)), BARBARIAN_START, "{file}");
    }
    // level 95: points spent, never below the start of the class
    let (strength, dexterity) = base(&read("Eikar.d2s"));
    assert!(strength >= WARLOCK_START.0, "strength {strength}");
    assert!(dexterity >= WARLOCK_START.1, "dexterity {dexterity}");
}

/// Vitality, energy, unused stat and skill points, maximum life, mana and stamina, and
/// experience of a character.
fn other_base_stats(character: &Character) -> (u32, u32, u32, u32, u32, u32, u32, u32) {
    (
        character.vitality,
        character.energy,
        character.unused_stat_points,
        character.unused_skill_points,
        character.max_life / FIXED_POINT,
        character.max_mana / FIXED_POINT,
        character.max_stamina / FIXED_POINT,
        character.experience,
    )
}

#[tag(integration)]
#[test]
fn reads_the_other_base_statistics() {
    // level 1 (`charstats.txt`): vitality `vit`, energy `int`, life `vit` + `hpadd` (30),
    // mana the energy, stamina `stamina`, no experience
    assert_eq!(
        other_base_stats(&read("Mule-OneHand.d2s")),
        (10, 35, 0, 0, 40, 35, 74, 0)
    );
    for file in ["MuleItemIII.d2s", "MuleItemVI.d2s", "MuleItemV.d2s"] {
        assert_eq!(
            other_base_stats(&read(file)),
            (25, 10, 0, 0, 55, 10, 92, 0),
            "{file}"
        );
    }
    assert_eq!(
        other_base_stats(&read("TotoI.d2s")),
        (15, 25, 0, 0, 45, 25, 79, 0)
    );
    // level 95 warlock and level 94 amazon: every point spent
    assert_eq!(
        other_base_stats(&read("Eikar.d2s")),
        (478, 20, 0, 0, 1_662, 161, 633, 2_494_362_172)
    );
    assert_eq!(
        other_base_stats(&read("Lydia.d2s")),
        (393, 15, 0, 0, 1_415, 154, 550, 2_300_584_801)
    );
}

/// First and last finds of a block of the Chronicle, and its number of finds.
fn ends(finds: &[ChronicleFind]) -> (usize, Option<&ChronicleFind>, Option<&ChronicleFind>) {
    (finds.len(), finds.first(), finds.last())
}

/// Find of the Chronicle.
fn find(id: u32, source: u16, minutes: u32) -> ChronicleFind {
    ChronicleFind {
        id,
        source,
        minutes,
    }
}

#[tag(integration)]
#[test]
fn reads_the_chronicle_of_the_reference_shared_stashes() {
    let tabs = read_d2i(&bytes("ModernSharedStashSoftCoreV2.d2i"));
    let tab = &tabs[6];
    // 64 bytes of tab header, 20 of chronicle header, 509 finds of 10 bytes, 64 of trailer
    assert_eq!(
        (tab.kind, &tab.byte_range),
        (TabKind::Chronicle, &(5_146..10_384))
    );
    assert_eq!(tab.error, None);
    let chronicle = tab.chronicle.as_ref().expect("a chronicle");
    assert_eq!(
        ends(&chronicle.set_items),
        (
            126,
            Some(&find(0, 2_974, 29_527_545)),
            Some(&find(32, 2_899, 29_516_940))
        )
    );
    assert_eq!(
        ends(&chronicle.uniques),
        (
            363,
            Some(&find(170, 2_950, 29_587_073)),
            Some(&find(344, 3_103, 29_618_819))
        )
    );
    assert_eq!(
        ends(&chronicle.runewords),
        (
            20,
            Some(&find(20_614, 0, 29_916_832)),
            Some(&find(20_578, 0, 29_514_963))
        )
    );
    // the other tabs have no chronicle
    assert!(tabs[..6].iter().all(|tab| tab.chronicle.is_none()));

    // hardcore: an empty chronicle (20 bytes of header, a trailer that is not zeros)
    let tabs = read_d2i(&bytes("ModernSharedStashHardCoreV2.d2i"));
    let tab = &tabs[6];
    assert_eq!((tab.kind, tab.byte_range.len()), (TabKind::Chronicle, 148));
    assert_eq!(
        (&tab.error, &tab.chronicle),
        (&None, &Some(Chronicle::default()))
    );

    // a stash of the expansion has no chronicle tab
    let tabs = read_d2i(&bytes("SharedStashHardCoreV2.d2i"));
    assert_eq!(tabs.len(), 3);
    assert!(tabs.iter().all(|tab| tab.chronicle.is_none()));
}

#[tag(integration)]
#[test]
fn reads_every_tab_of_the_shared_stash() {
    let tabs = read_d2i(&bytes("ModernSharedStashSoftCoreV2.d2i"));
    let summary: Vec<_> = tabs
        .iter()
        .map(|tab| (tab.index, tab.kind, tab.gold, tab.items.len(), &tab.error))
        .collect();
    assert_eq!(
        summary,
        [
            (0, TabKind::Normal, 2_500_000, 38, &None),
            (1, TabKind::Normal, 2_500_000, 24, &None),
            (2, TabKind::Normal, 2_500_000, 6, &None),
            (3, TabKind::Normal, 2_171_529, 0, &None),
            (4, TabKind::Normal, 0, 38, &None),
            (5, TabKind::Materials, 0, 91, &None),
            (6, TabKind::Chronicle, 0, 0, &None),
        ]
    );
    // first item of the stash: a unique amulet in (1, 7), on store page 4
    let amulet = &tabs[0].items[0];
    assert_eq!(
        (amulet.code.as_str(), amulet.quality),
        ("amu", QualityData::Unique { row: 302 })
    );
    assert_eq!((amulet.x, amulet.y), (1, 7));
    assert_eq!(amulet.page, Some(4));
    // materials tab: stacked gems
    let gem = &tabs[5].items[0];
    assert_eq!((gem.code.as_str(), gem.stack_size), ("glb", Some(21)));
}

/// The item and its socketed items, their byte ranges emptied.
fn without_ranges(item: &Item) -> Item {
    Item {
        byte_range: 0..0,
        socketed: item.socketed.iter().map(without_ranges).collect(),
        ..item.clone()
    }
}

/// Checks the byte ranges of a list of items read from `bytes`: not empty, contiguous in
/// the reading order, the socketed items following their parent's own bytes and ending
/// with it; each range, read alone, gives the same item and is entirely consumed, so every
/// item starts and ends on a byte boundary.
fn check_byte_ranges(file: &str, bytes: &[u8], version: u32, items: &[Item]) {
    for pair in items.windows(2) {
        assert_eq!(
            pair[0].byte_range.end, pair[1].byte_range.start,
            "{file}: {} then {}",
            pair[0].code, pair[1].code
        );
    }
    for item in items {
        let range = item.byte_range.clone();
        assert!(range.start < range.end, "{file}: {} {range:?}", item.code);
        let mut reader = BitReader::new(&bytes[range.clone()]);
        let alone = read_item(&mut reader, version, CodecTables::for_version(version));
        assert_eq!(
            alone.as_ref().map(without_ranges),
            Ok(without_ranges(item)),
            "{file}: {} {range:?}",
            item.code
        );
        assert_eq!(
            reader.bits_remaining(),
            0,
            "{file}: {} {range:?}",
            item.code
        );
        if let (Some(first), Some(last)) = (item.socketed.first(), item.socketed.last()) {
            assert!(
                range.start < first.byte_range.start,
                "{file}: {} {range:?}",
                item.code
            );
            assert_eq!(last.byte_range.end, range.end, "{file}: {}", item.code);
        }
        check_byte_ranges(file, bytes, version, &item.socketed);
    }
}

/// The reference characters.
const CHARACTERS: [&str; 11] = [
    "Baltazar.d2s",
    "Clood.d2s",
    "Eikar.d2s",
    "Lydia.d2s",
    "Mule-OneHand.d2s",
    "MuleItemIII.d2s",
    "MuleItemV.d2s",
    "MuleItemVI.d2s",
    "Picsou.d2s",
    "Qarom.d2s",
    "TotoI.d2s",
];

#[tag(integration)]
#[test]
fn every_item_of_the_reference_characters_occupies_whole_bytes() {
    for file in CHARACTERS {
        // an item read alone keeps the slot of the file, as with the tab I in hand
        let bytes = with_tab_i_in_hand(bytes(file));
        let character = read_d2s(&bytes).unwrap();
        assert!(!character.items.is_empty(), "{file}");
        for items in [
            &character.items,
            &character.corpse_items,
            &character.merc_items,
            &character.golem_items,
        ] {
            check_byte_ranges(file, &bytes, character.version, items);
        }
    }
}

#[tag(integration)]
#[test]
fn the_complete_items_of_the_reference_saves_have_an_identifier_and_the_compact_ones_none() {
    let mut identifiers = 0;
    for file in CHARACTERS {
        let character = read(file);
        for item in character.items.iter().chain(&character.merc_items) {
            assert_eq!(
                item.identifier.is_some(),
                !item.is_compact(),
                "{file}: {}",
                item.code
            );
            identifiers += usize::from(item.identifier.is_some());
        }
    }
    assert!(identifiers > 0);
}

#[tag(integration)]
#[test]
fn every_item_of_the_reference_shared_stash_occupies_whole_bytes() {
    let file = "ModernSharedStashSoftCoreV2.d2i";
    let bytes = bytes(file);
    for tab in read_d2i(&bytes) {
        check_byte_ranges(file, &bytes, tab.version, &tab.items);
    }
}

/// Checks where a list of `items` lies: the `JM` marker before the count, the count equal
/// to the number of items, the bytes of the items exactly covered (an empty range just
/// after the count for an empty list).
fn check_list_span(file: &str, bytes: &[u8], span: &ItemListSpan, items: &[Item]) {
    let at = span.count_offset;
    assert_eq!(&bytes[at - 2..at], b"JM", "{file}: {span:?}");
    let count = u16::from_le_bytes([bytes[at], bytes[at + 1]]);
    assert_eq!(usize::from(count), items.len(), "{file}: {span:?}");
    let expected = match (items.first(), items.last()) {
        (Some(first), Some(last)) => first.byte_range.start..last.byte_range.end,
        _ => at + 2..at + 2,
    };
    assert_eq!(span.items, expected, "{file}");
}

#[tag(integration)]
#[test]
fn the_item_lists_of_the_reference_characters_are_located() {
    for file in CHARACTERS {
        let bytes = bytes(file);
        let character = read_d2s(&bytes).unwrap();
        let span = character.item_list.as_ref().expect(file);
        check_list_span(file, &bytes, span, &character.items);
        // a mercenary list exists only for an expansion character with a mercenary
        let has_merc_list = character.expansion && character.has_mercenary;
        assert_eq!(character.merc_item_list.is_some(), has_merc_list, "{file}");
        if let Some(span) = &character.merc_item_list {
            check_list_span(file, &bytes, span, &character.merc_items);
        }
    }
}

#[tag(integration)]
#[test]
fn the_tabs_and_item_lists_of_the_reference_shared_stash_are_located() {
    let file = "ModernSharedStashSoftCoreV2.d2i";
    let bytes = bytes(file);
    let tabs = read_d2i(&bytes);
    // contiguous tabs, from the start to the end of the file
    assert_eq!(tabs[0].byte_range.start, 0);
    for pair in tabs.windows(2) {
        assert_eq!(pair[0].byte_range.end, pair[1].byte_range.start);
    }
    assert_eq!(tabs[tabs.len() - 1].byte_range.end, bytes.len());
    for tab in &tabs {
        let start = tab.byte_range.start;
        let size = u16::from_le_bytes([
            bytes[start + TAB_SIZE_OFFSET],
            bytes[start + TAB_SIZE_OFFSET + 1],
        ]);
        assert_eq!(usize::from(size), tab.byte_range.len(), "tab {}", tab.index);
        assert_eq!(tab.version, 105, "tab {}", tab.index);
        match &tab.item_list {
            Some(span) => check_list_span(file, &bytes, span, &tab.items),
            None => assert_eq!(tab.kind, TabKind::Chronicle, "tab {}", tab.index),
        }
    }
}

/// Positions tried on the reference items: each page, the limits of the columns and rows,
/// the first and last body locations.
const PLACEMENTS: [Placement; 5] = [
    Placement::Stored {
        page: StoragePage::Inventory,
        x: 0,
        y: 0,
    },
    Placement::Stored {
        page: StoragePage::Cube,
        x: 2,
        y: 3,
    },
    Placement::Stored {
        page: StoragePage::Stash,
        x: 15,
        y: 15,
    },
    Placement::Equipped { slot: 1 },
    Placement::Equipped { slot: 12 },
];

/// Bits 35 to 52 of an item: its mode, body location, column, row and page.
const POSITION_BITS: std::ops::Range<usize> = 35..53;

/// The item read alone at `placement`, as the game saves it: an equipped item has its body
/// location as its column, row 0 and no page; a stored one has no body location.
fn placed(item: &Item, placement: Placement) -> Item {
    let (mode, body_location, x, y, page) = match placement {
        Placement::Stored { page, x, y } => {
            let page = match page {
                StoragePage::Inventory => 0,
                StoragePage::Cube => 3,
                StoragePage::Stash => 4,
            };
            (Mode::Stored, 0, x, y, Some(page))
        }
        Placement::Equipped { slot } => (Mode::Equipped, slot, slot, 0, None),
    };
    Item {
        mode,
        body_location,
        x: u16::from(x),
        y: u16::from(y),
        page,
        ..without_ranges(item)
    }
}

/// Moves each item of `items` to each position: only the bits of its position differ, and
/// reading the result gives the item at its new position, its socketed items untouched.
fn check_moves(file: &str, bytes: &[u8], version: u32, items: &[Item]) {
    for item in items {
        let original = &bytes[item.byte_range.clone()];
        for placement in PLACEMENTS {
            let context = format!("{file}: {} {:?} {placement:?}", item.code, item.byte_range);
            let moved = place_item(original, version, placement).expect(&context);
            assert_eq!(moved.len(), original.len(), "{context}");
            for bit in (0..original.len() * 8).filter(|bit| !POSITION_BITS.contains(bit)) {
                let bit_of = |data: &[u8]| (data[bit / 8] >> (bit % 8)) & 1;
                assert_eq!(bit_of(&moved), bit_of(original), "{context}, bit {bit}");
            }
            let mut reader = BitReader::new(&moved);
            let read = read_item(&mut reader, version, CodecTables::for_version(version));
            assert_eq!(
                read.as_ref().map(without_ranges),
                Ok(placed(item, placement)),
                "{context}"
            );
        }
    }
}

#[tag(integration)]
#[test]
fn every_reference_item_moves_by_its_position_bits_alone() {
    for file in CHARACTERS {
        let bytes = bytes(file);
        let character = read_d2s(&bytes).unwrap();
        for items in [
            &character.items,
            &character.corpse_items,
            &character.merc_items,
            &character.golem_items,
        ] {
            check_moves(file, &bytes, character.version, items);
        }
    }
    let file = "ModernSharedStashSoftCoreV2.d2i";
    let bytes = bytes(file);
    for tab in read_d2i(&bytes) {
        check_moves(file, &bytes, tab.version, &tab.items);
    }
}

#[tag(integration)]
#[test]
fn keeps_the_name_number_and_the_state_of_the_mercenary_of_the_reference_characters() {
    for (file, name, dead) in [
        ("Baltazar.d2s", Some(17), Some(false)),
        ("Clood.d2s", Some(14), Some(false)),
        ("Eikar.d2s", Some(1), Some(false)),
        ("Ilda.d2s", Some(18), Some(false)),
        ("Lydia.d2s", Some(9), Some(false)),
        ("Mule-OneHand.d2s", None, None),
        ("MuleItemIII.d2s", None, None),
        ("MuleItemV.d2s", None, None),
        ("MuleItemVI.d2s", None, None),
        ("Picsou.d2s", Some(16), Some(false)),
        ("Qarom.d2s", Some(1), Some(false)),
        ("TotoI.d2s", None, None),
    ] {
        let character = read(file);
        assert_eq!(
            (character.mercenary_name, character.mercenary_dead),
            (name, dead),
            "{file}"
        );
    }
}

#[tag(integration)]
#[test]
fn reads_the_points_invested_in_the_skills_of_the_class() {
    // in the order of the class skills of `skills.txt`: for Eikar (Warlock, 373 to 402),
    // 20 in Ring of Fire, Flame Wave and Apocalypse; for Lydia (Amazon, 6 to 35), 20 in Fire,
    // Cold, Exploding and Freezing Arrow; for Ilda (Sorceress, 36 to 65), 20 in Charged
    // Bolt, Lightning, Chain Lightning and Lightning Mastery; for Picsou (Barbarian, 126 to
    // 155), 20 in Find Potion, Battle Orders and Berserk; for the Paladins (96 to 125), 20 in
    // Zeal, Resist Fire, Holy Fire and Salvation for Qarom, in Blessed Aim, Concentration,
    // Blessed Hammer and Vigor for Baltazar, in Holy Bolt, Holy Shock and Fist of the Heavens
    // for Clood, who keeps 9 points to spend
    let cases: [(&str, [u8; 30], u32); 7] = [
        (
            "Eikar.d2s",
            [
                1, 10, 0, 1, 16, 11, 0, 0, 1, 0, 0, 0, 1, 1, 0, 0, 1, 0, 0, 0, 1, 20, 0, 1, 0, 20,
                0, 1, 20, 0,
            ],
            0,
        ),
        (
            "Lydia.d2s",
            [
                1, 20, 1, 1, 0, 20, 1, 1, 0, 0, 20, 1, 1, 0, 0, 1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 20,
                12, 2, 0, 0,
            ],
            0,
        ),
        (
            "Ilda.d2s",
            [
                0, 1, 20, 0, 1, 0, 1, 1, 0, 0, 0, 0, 16, 20, 0, 0, 0, 20, 1, 0, 0, 1, 0, 0, 0, 0,
                0, 20, 0, 0,
            ],
            0,
        ),
        (
            "Picsou.d2s",
            [
                1, 1, 0, 0, 15, 20, 0, 0, 0, 0, 0, 0, 1, 1, 0, 1, 1, 0, 1, 1, 0, 0, 1, 20, 0, 0,
                20, 1, 0, 1,
            ],
            0,
        ),
        (
            "Qarom.d2s",
            [
                3, 1, 1, 0, 20, 1, 20, 0, 0, 0, 20, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 6, 0, 0, 0, 0, 0,
                0, 0, 20,
            ],
            0,
        ),
        (
            "Baltazar.d2s",
            [
                0, 1, 1, 1, 0, 1, 0, 0, 1, 0, 0, 1, 20, 1, 0, 0, 20, 20, 0, 20, 0, 10, 0, 0, 0, 0,
                0, 0, 0, 0,
            ],
            0,
        ),
        (
            "Clood.d2s",
            [
                1, 1, 1, 1, 6, 20, 1, 1, 1, 0, 1, 1, 0, 1, 6, 1, 1, 0, 1, 2, 1, 1, 20, 1, 0, 20, 0,
                1, 2, 0,
            ],
            9,
        ),
    ];
    for (name, skills, unused) in cases {
        let character = read(name);
        assert_eq!(character.skills, skills, "{name}");
        // every point, spent or not: one per level after the first, and the 12 of the quests
        // (Den of Evil, Radament's Lair, Izual, in the three difficulties)
        let invested: u32 = skills.iter().map(|&points| u32::from(points)).sum();
        assert_eq!(character.unused_skill_points, unused, "{name}");
        assert_eq!(
            invested + unused,
            u32::from(character.level) - 1 + 12,
            "{name}"
        );
    }
}

#[tag(integration)]
#[test]
fn a_level_1_character_has_no_point_invested() {
    // version 105 and the older versions 97 to 99
    for name in [
        "TotoI.d2s",
        "MuleItemV.d2s",
        "MuleItemVI.d2s",
        "MuleItemIII.d2s",
    ] {
        assert_eq!(read(name).skills, [0; 30], "{name}");
    }
}

/// The names of the reference saves of a character, in alphabetical order.
fn every_character() -> Vec<String> {
    let saves = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/saves");
    let mut names: Vec<String> = std::fs::read_dir(saves)
        .unwrap()
        .map(|file| file.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.ends_with(".d2s"))
        .collect();
    names.sort();
    names
}

#[tag(integration)]
#[test]
fn only_anjali_and_clood_were_saved_with_the_tab_ii_in_hand() {
    let saved_on_ii: Vec<String> = every_character()
        .into_iter()
        .filter(|name| read(name).weapon_set_in_hand == WeaponSet::Second)
        .collect();
    assert_eq!(saved_on_ii, ["Anjali.d2s", "Clood.d2s"]);
}

/// The slot and the code of each item in a hand of `character`, by slot.
fn hands(character: &Character) -> Vec<(u8, &str)> {
    let mut hands: Vec<(u8, &str)> = character
        .items
        .iter()
        .filter(|item| item.mode == Mode::Equipped)
        .filter(|item| [4, 5, 11, 12].contains(&item.body_location))
        .map(|item| (item.body_location, item.code.as_str()))
        .collect();
    hands.sort_unstable();
    hands
}

/// Seen in the game: the claws of Anjali are on her tab II, the shield of Clood is on his tab I.
#[tag(integration)]
#[test]
fn the_hands_and_the_buttons_are_those_of_the_tabs_of_the_game() {
    let [anjali, clood] = ["Anjali.d2s", "Clood.d2s"].map(|name| {
        let in_file = read_d2s(&with_tab_i_in_hand(bytes(name))).unwrap();
        (read(name), in_file)
    });
    let slots = |character: &Character| -> Vec<u8> {
        hands(character).iter().map(|&(slot, _)| slot).collect()
    };
    assert_eq!(
        (slots(&anjali.1), slots(&anjali.0)),
        (vec![4, 5], vec![11, 12])
    );
    assert_eq!(hands(&clood.1), [(12, "pa9")]);
    assert_eq!(hands(&clood.0), [(5, "pa9")]);
    let [first, second] = anjali.1.skill_buttons;
    assert_eq!(anjali.0.skill_buttons, [second, first]);
    // Dragon Talon and Attack, on the tab II
    let [_, on_ii] = anjali.0.skill_buttons;
    assert_eq!((on_ii.left, on_ii.right), (255, 0));
}

#[tag(integration)]
#[test]
fn reads_the_skill_buttons_of_the_reference_characters() {
    // left and right of weapon set I, left and right of weapon set II
    for (file, [left_1, right_1, left_2, right_2]) in [
        // Blessed Hammer, Concentration, Attack, Attack
        ("Baltazar.d2s", [112, 113, 0, 0]),
        // Fist of the Heavens, Holy Shield
        ("Clood.d2s", [121, 117, 121, 117]),
        // Attack, Flame Wave
        ("Eikar.d2s", [0, 398, 0, 0]),
        // Chain Lightning, Telekinesis
        ("Ilda.d2s", [53, 43, 53, 43]),
        // Freezing Arrow, Attack
        ("Lydia.d2s", [31, 0, 31, 0]),
        // Berserk, Battle Command
        ("Picsou.d2s", [152, 155, 152, 155]),
        // Zeal, Attack
        ("Qarom.d2s", [106, 0, 0, 0]),
        // Attack, Strafe
        ("Valhara.d2s", [0, 26, 0, 26]),
        ("Mule-OneHand.d2s", [0; 4]),
        ("TestClassic.d2s", [0; 4]),
        ("TotoI.d2s", [0; 4]),
        // versions 99, 97 and 98: the unassigned hotkeys before the buttons are 0xFFFF
        ("MuleItemIII.d2s", [0; 4]),
        ("MuleItemV.d2s", [0; 4]),
        ("MuleItemVI.d2s", [0; 4]),
    ] {
        assert_eq!(
            read(file).skill_buttons,
            [
                SkillButtons {
                    left: left_1,
                    right: right_1
                },
                SkillButtons {
                    left: left_2,
                    right: right_2
                },
            ],
            "{file}"
        );
    }
}
