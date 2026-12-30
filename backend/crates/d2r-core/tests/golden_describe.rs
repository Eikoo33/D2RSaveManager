//! Description of every item of the reference saves compared with
//! `backend/testdata/golden/describe/<language>/<name>.json`, to the character. The calls are
//! the same as the scan's: the level of the character (at least 1), 99 for a shared stash.
//! The JSON keys are those of the golden files (`camelCase`); the conversion lives here
//! only, the model has no serialization.
//!
//! With `D2R_GOLDEN_UPDATE=1`, each golden file is rewritten with the text produced instead of
//! being compared.

use std::path::{Path, PathBuf};

use d2r_core::describe::described_item::DescribedItem;
use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::game_mode::GameMode;
use d2r_game_data::codec_tables::Tier;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use d2r_save::character::read_d2s;
use d2r_save::item::Item;
use d2r_save::stash::read_d2i;
use d2r_test_tag::tag;
use serde_json::{Value, json};

/// Level passed to the description of the items of a shared stash, as by the scan.
const STASH_LEVEL: i32 = 99;

/// Folder `backend/testdata/`.
fn testdata() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata")
}

/// Name of a tier in the golden files.
fn tier_name(tier: Tier) -> &'static str {
    match tier {
        Tier::Normal => "normal",
        Tier::Exceptional => "exceptional",
        Tier::Elite => "elite",
    }
}

/// JSON of a described item: one key per field of `DescribedItem`, `null` for an
/// absent value, the badges and the rolls left out when there are none (as in the API), the
/// socketed items described the same way.
fn described_value(item: &DescribedItem) -> Value {
    let socketed: Vec<Value> = item.socketed.iter().map(described_value).collect();
    let mut value = json!({
        "baseName": item.base_name,
        "category": item.category.code(),
        "categoryLabel": item.category_label,
        "code": item.code,
        "defense": item.defense,
        "dexterityReq": item.dexterity_req,
        "durability": item.durability,
        "equipSlots": item.equip_slots,
        "ethereal": item.ethereal,
        "graphic": item.graphic,
        "identified": item.identified,
        "invHeight": item.inv_height,
        "invWidth": item.inv_width,
        "itemLevel": item.item_level,
        "levelReq": item.level_req,
        "maxDurability": item.max_durability,
        "name": item.name,
        "properties": item.properties,
        "quality": item.quality,
        "qualityLabel": item.quality_label,
        "quantity": item.quantity,
        "requiredClass": item.required_class,
        "runeword": item.runeword,
        "setBonuses": item.set_bonuses,
        "setItemId": item.set_item_id,
        "setKey": item.set_key,
        "socketed": socketed,
        "sockets": item.sockets,
        "strengthReq": item.strength_req,
        "tier": item.tier.map(tier_name),
        "uniqueId": item.unique_id,
    });
    if !item.badges.is_empty() {
        value["badges"] = json!(item.badges);
    }
    if !item.rolls.is_empty() {
        value["rolls"] = json!(item.rolls);
    }
    sorted(value)
}

/// `value` with the keys of its objects in alphabetical order, with or without the
/// `preserve_order` feature of serde_json (on with `cargo test --workspace`, off for a crate
/// alone).
fn sorted(value: Value) -> Value {
    match value {
        Value::Object(object) => {
            let mut fields: Vec<(String, Value)> = object.into_iter().collect();
            fields.sort_by(|(a, _), (b, _)| a.cmp(b));
            fields
                .into_iter()
                .map(|(key, value)| (key, sorted(value)))
                .collect()
        }
        Value::Array(values) => values.into_iter().map(sorted).collect(),
        other => other,
    }
}

/// Descriptions of `items` with the tables of `kind`.
fn describe_all(kind: GameKind, items: &[Item], language: Language, character_level: i32) -> Value {
    let describer = ItemDescriber::game(kind);
    Value::Array(
        items
            .iter()
            .map(|item| described_value(&describer.describe_item(item, character_level, language)))
            .collect(),
    )
}

fn character_document(bytes: &[u8], language: Language) -> Value {
    let character = read_d2s(bytes).unwrap();
    let level = i32::from(character.level.max(1));
    let kind = GameKind::describing(character.game_version);
    json!({
        "characterLevel": level,
        "corpseItems": describe_all(kind, &character.corpse_items, language, level),
        "golemItems": describe_all(kind, &character.golem_items, language, level),
        "items": describe_all(kind, &character.items, language, level),
        "mercItems": describe_all(kind, &character.merc_items, language, level),
    })
}

fn stash_document(name: &str, bytes: &[u8], language: Language) -> Value {
    let kind = GameMode::of_shared_stash(name).game_kind;
    let tabs: Vec<Value> = read_d2i(bytes)
        .iter()
        .map(|tab| {
            json!({
                "index": tab.index,
                "items": describe_all(kind, &tab.items, language, STASH_LEVEL),
                "type": tab.kind.byte(),
            })
        })
        .collect();
    json!({ "characterLevel": STASH_LEVEL, "tabs": tabs })
}

/// Text of a golden file: `to_string_pretty` (sorted keys) followed by a line feed.
fn golden_text(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap() + "\n"
}

/// Rewrites the golden files instead of comparing them when it is `1`.
const UPDATE_VARIABLE: &str = "D2R_GOLDEN_UPDATE";

/// Compares the text produced for `name` with its golden file in `folder`; on a difference,
/// names the first differing line and its number. In update mode, writes it to the golden file
/// instead.
fn assert_matches_golden(folder: &str, name: &str, produced: &str) {
    let path = testdata()
        .join("golden/describe")
        .join(folder)
        .join(format!("{name}.json"));
    if std::env::var_os(UPDATE_VARIABLE).is_some_and(|value| value == "1") {
        std::fs::write(&path, produced).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&path).unwrap();
    let lines = produced.lines().zip(expected.lines());
    for (number, (got, want)) in (1..).zip(lines) {
        assert_eq!(
            got, want,
            "{folder}/{name}: first difference with the golden file on line {number}"
        );
    }
    assert_eq!(
        produced, expected,
        "{folder}/{name}: same first lines as the golden file, different length or line endings"
    );
}

/// Compares the description of the save `name` in every language with its golden file of
/// that language (`golden/describe/<key>/<name>.json`).
fn check(name: &str) {
    let bytes = std::fs::read(testdata().join("saves").join(name)).unwrap();
    for language in Language::ALL {
        let document = if name.ends_with(".d2i") {
            stash_document(name, &bytes, language)
        } else {
            character_document(&bytes, language)
        };
        assert_matches_golden(language.key(), name, &golden_text(&document));
    }
}

#[tag(golden)]
#[test]
fn anjali_matches_its_golden_file_in_every_language() {
    check("Anjali.d2s");
}

#[tag(golden)]
#[test]
fn baltazar_matches_its_golden_file_in_every_language() {
    check("Baltazar.d2s");
}

#[tag(golden)]
#[test]
fn clood_matches_its_golden_file_in_every_language() {
    check("Clood.d2s");
}

#[tag(golden)]
#[test]
fn eikar_matches_its_golden_file_in_every_language() {
    check("Eikar.d2s");
}

#[tag(golden)]
#[test]
fn ilda_matches_its_golden_file_in_every_language() {
    check("Ilda.d2s");
}

#[tag(golden)]
#[test]
fn lydia_matches_its_golden_file_in_every_language() {
    check("Lydia.d2s");
}

#[tag(golden)]
#[test]
fn mule_one_hand_matches_its_golden_file_in_every_language() {
    check("Mule-OneHand.d2s");
}

#[tag(golden)]
#[test]
fn mule_item_iii_matches_its_golden_file_in_every_language() {
    check("MuleItemIII.d2s");
}

#[tag(golden)]
#[test]
fn mule_item_v_matches_its_golden_file_in_every_language() {
    check("MuleItemV.d2s");
}

#[tag(golden)]
#[test]
fn mule_item_vi_matches_its_golden_file_in_every_language() {
    check("MuleItemVI.d2s");
}

#[tag(golden)]
#[test]
fn picsou_matches_its_golden_file_in_every_language() {
    check("Picsou.d2s");
}

#[tag(golden)]
#[test]
fn qarom_matches_its_golden_file_in_every_language() {
    check("Qarom.d2s");
}

#[tag(golden)]
#[test]
fn toto_i_matches_its_golden_file_in_every_language() {
    check("TotoI.d2s");
}

#[tag(golden)]
#[test]
fn valhara_matches_its_golden_file_in_every_language() {
    check("Valhara.d2s");
}

#[tag(golden)]
#[test]
fn shared_stash_matches_its_golden_file_in_every_language() {
    check("ModernSharedStashSoftCoreV2.d2i");
}
