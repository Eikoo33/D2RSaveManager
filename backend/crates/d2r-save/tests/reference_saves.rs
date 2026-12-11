//! Reading of the reference saves (copies of real saves, read only), checked against a few
//! values of `backend/testdata/golden/parse/<name>.json`.

#![warn(clippy::cast_possible_truncation)]

use std::path::Path;

use d2r_save::character::{Character, read_d2s};
use d2r_save::item::Quality;
use d2r_save::stash::{TabKind, read_d2i};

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
    assert_eq!(first.file_index, Some(402));
}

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
        ("amu", Quality::Unique)
    );
    assert_eq!((amulet.file_index, amulet.x, amulet.y), (Some(302), 1, 7));
    assert_eq!(amulet.page, Some(4));
    // materials tab: stacked gems
    let gem = &tabs[5].items[0];
    assert_eq!((gem.code.as_str(), gem.stack_size), ("glb", Some(21)));
}
