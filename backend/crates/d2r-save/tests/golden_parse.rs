//! Reading of the reference saves compared with `backend/testdata/golden/parse/<name>.json`, to
//! the character. The JSON keys are those of the golden files, in the format recorded by
//! earlier versions (`ParsedCharacter`, `ParsedItem`, `StashTab`); the conversion lives here only,
//! the model has no serialization.
//!
//! With `D2R_GOLDEN_UPDATE=1`, each golden file is rewritten with the text produced instead of
//! being compared.

use std::path::{Path, PathBuf};

use d2r_game_data::item_stat::ItemStat;
use d2r_save::character::{Character, read_d2s};
use d2r_save::error::ReadError;
use d2r_save::item::{CharmAffix, Item, QualityData, RareName};
use d2r_save::stash::{StashTab, read_d2i};
use d2r_test_tag::tag;
use serde_json::{Map, Value, json};

/// Folder `backend/testdata/`.
fn testdata() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata")
}

/// `None` becomes `null`; a reading error makes the test fail, every golden has `null`.
fn error_value(error: &Option<ReadError>) -> Value {
    if let Some(error) = error {
        panic!("unexpected reading error: {error:?}");
    }
    Value::Null
}

fn stat_value(stat: &ItemStat) -> Value {
    json!({ "id": stat.id, "layer": stat.layer, "value": stat.value })
}

fn stats_value(stats: &[ItemStat]) -> Value {
    Value::Array(stats.iter().map(stat_value).collect())
}

fn items_value(items: &[Item]) -> Value {
    Value::Array(items.iter().map(item_value).collect())
}

/// Row of the quality's table (inferior, superior, set, unique), -1 without.
fn file_index(data: QualityData) -> i32 {
    match data {
        QualityData::Inferior { row } => row.map_or(-1, i32::from),
        QualityData::Superior { row } => i32::from(row),
        QualityData::Set { row } | QualityData::Unique { row } => i32::from(row),
        _ => -1,
    }
}

/// Magic prefix and suffix, of a magic item or a normal charm, 0 without.
fn magic_affixes(data: QualityData) -> (u16, u16) {
    match data {
        QualityData::Magic { prefix, suffix } => (prefix, suffix),
        QualityData::Normal {
            charm_affix: Some(CharmAffix::Prefix(prefix)),
        } => (prefix, 0),
        QualityData::Normal {
            charm_affix: Some(CharmAffix::Suffix(suffix)),
        } => (0, suffix),
        _ => (0, 0),
    }
}

/// Name words of a rare, crafted or tempered item, 0 without.
fn rare_name(data: QualityData) -> RareName {
    match data {
        QualityData::Rare(affixes) | QualityData::Crafted(affixes) => affixes.name,
        QualityData::Tempered(name) => name,
        _ => RareName {
            first: 0,
            second: 0,
        },
    }
}

/// Prefixes and suffixes of a rare or crafted item, 0 for an absent one.
fn rare_affixes(data: QualityData) -> ([u16; 3], [u16; 3]) {
    match data {
        QualityData::Rare(affixes) | QualityData::Crafted(affixes) => (
            affixes.prefixes.map(|affix| affix.unwrap_or(0)),
            affixes.suffixes.map(|affix| affix.unwrap_or(0)),
        ),
        _ => ([0; 3], [0; 3]),
    }
}

fn item_value(item: &Item) -> Value {
    let (magic_prefix, magic_suffix) = magic_affixes(item.quality);
    let rare_name = rare_name(item.quality);
    let (rare_prefixes, rare_suffixes) = rare_affixes(item.quality);
    let mut map = Map::new();
    let mut put = |key: &str, value: Value| {
        map.insert(key.to_string(), value);
    };
    put("bodyLocation", json!(item.body_location));
    put("code", json!(item.code));
    put("compact", json!(item.is_compact()));
    put("defense", json!(item.defense));
    put("durability", json!(item.durability));
    put("earLevel", json!(item.ear_level));
    put("earName", json!(item.ear_name));
    put("fileIndex", json!(file_index(item.quality)));
    put("filledSockets", json!(item.filled_sockets));
    put("flags", json!(item.flags.bits()));
    put("graphic", json!(item.graphic.map_or(-1, i32::from)));
    put("level", json!(item.level));
    put("magicPrefix", json!(magic_prefix));
    put("magicSuffix", json!(magic_suffix));
    put("maxDurability", json!(item.max_durability));
    put("mode", json!(u8::from(item.mode)));
    put("personalizedName", json!(item.personalized_name));
    put("quality", json!(u8::from(item.quality.kind())));
    put("quantity", json!(item.quantity));
    put(
        "questDifficulty",
        json!(item.quest_difficulty.unwrap_or(-1)),
    );
    put("rareName1", json!(rare_name.first));
    put("rareName2", json!(rare_name.second));
    put("rarePrefixes", json!(rare_prefixes));
    put("rareSuffixes", json!(rare_suffixes));
    put("runewordId", json!(item.runeword_id.map_or(-1, i32::from)));
    put("runewordStats", stats_value(&item.runeword_stats));
    put(
        "setBonusStats",
        Value::Array(
            item.set_bonus_stats
                .iter()
                .map(|s| stats_value(s))
                .collect(),
        ),
    );
    put("socketed", items_value(&item.socketed));
    put("stackSize", json!(item.stack_size));
    put("stats", stats_value(&item.stats));
    put("storePage", json!(item.page.map_or(-1, i32::from)));
    put("totalSockets", json!(item.total_sockets));
    put("x", json!(item.x));
    put("y", json!(item.y));
    Value::Object(map)
}

fn character_value(character: &Character) -> Value {
    json!({
        "classId": character.class_id,
        "corpseItems": items_value(&character.corpse_items),
        "dead": character.dead,
        "expansion": character.expansion,
        "gameVersion": character.game_version,
        "gold": character.gold,
        "golemItems": items_value(&character.golem_items),
        "hardcore": character.hardcore,
        "hasMercenary": character.has_mercenary,
        "itemError": error_value(&character.item_error),
        "items": items_value(&character.items),
        "ladder": character.ladder,
        "lastSaveTime": character.last_save_time,
        "level": character.level,
        "mercItems": items_value(&character.merc_items),
        "name": character.name,
        "stashGold": character.stash_gold,
        "version": character.version,
    })
}

fn tab_value(tab: &StashTab) -> Value {
    json!({
        "error": error_value(&tab.error),
        "gold": tab.gold,
        "index": tab.index,
        "items": items_value(&tab.items),
        "type": tab.kind.byte(),
    })
}

/// Text of a golden file: `to_string_pretty` (sorted keys) followed by a line feed.
fn golden_text(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap() + "\n"
}

/// Rewrites the golden files instead of comparing them when it is `1`.
const UPDATE_VARIABLE: &str = "D2R_GOLDEN_UPDATE";

/// Compares the text produced for `name` with its golden file; on a difference, names the
/// first differing line and its number. In update mode, writes it to the golden file instead.
fn assert_matches_golden(name: &str, produced: &str) {
    let path = testdata().join("golden/parse").join(format!("{name}.json"));
    if std::env::var_os(UPDATE_VARIABLE).is_some_and(|value| value == "1") {
        std::fs::write(&path, produced).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&path).unwrap();
    let lines = produced.lines().zip(expected.lines());
    for (number, (got, want)) in (1..).zip(lines) {
        assert_eq!(
            got, want,
            "{name}: first difference with the golden file on line {number}"
        );
    }
    assert_eq!(
        produced, expected,
        "{name}: same first lines as the golden file, different length or line endings"
    );
}

fn check_character(name: &str) {
    let bytes = std::fs::read(testdata().join("saves").join(name)).unwrap();
    let character = read_d2s(&bytes).unwrap();
    assert_matches_golden(name, &golden_text(&character_value(&character)));
}

#[tag(golden)]
#[test]
fn anjali_matches_its_golden_file() {
    check_character("Anjali.d2s");
}

#[tag(golden)]
#[test]
fn baltazar_matches_its_golden_file() {
    check_character("Baltazar.d2s");
}

#[tag(golden)]
#[test]
fn clood_matches_its_golden_file() {
    check_character("Clood.d2s");
}

#[tag(golden)]
#[test]
fn eikar_matches_its_golden_file() {
    check_character("Eikar.d2s");
}

#[tag(golden)]
#[test]
fn ilda_matches_its_golden_file() {
    check_character("Ilda.d2s");
}

#[tag(golden)]
#[test]
fn lydia_matches_its_golden_file() {
    check_character("Lydia.d2s");
}

#[tag(golden)]
#[test]
fn mule_one_hand_matches_its_golden_file() {
    check_character("Mule-OneHand.d2s");
}

#[tag(golden)]
#[test]
fn mule_item_iii_matches_its_golden_file() {
    check_character("MuleItemIII.d2s");
}

#[tag(golden)]
#[test]
fn mule_item_v_matches_its_golden_file() {
    check_character("MuleItemV.d2s");
}

#[tag(golden)]
#[test]
fn mule_item_vi_matches_its_golden_file() {
    check_character("MuleItemVI.d2s");
}

#[tag(golden)]
#[test]
fn picsou_matches_its_golden_file() {
    check_character("Picsou.d2s");
}

#[tag(golden)]
#[test]
fn qarom_matches_its_golden_file() {
    check_character("Qarom.d2s");
}

#[tag(golden)]
#[test]
fn toto_i_matches_its_golden_file() {
    check_character("TotoI.d2s");
}

#[tag(golden)]
#[test]
fn valhara_matches_its_golden_file() {
    check_character("Valhara.d2s");
}

#[tag(golden)]
#[test]
fn shared_stash_matches_its_golden_file() {
    let name = "ModernSharedStashSoftCoreV2.d2i";
    let bytes = std::fs::read(testdata().join("saves").join(name)).unwrap();
    let tabs: Vec<Value> = read_d2i(&bytes).iter().map(tab_value).collect();
    assert_matches_golden(name, &golden_text(&json!({ "tabs": tabs })));
}
