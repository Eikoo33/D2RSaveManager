//! The reference description of some unique and set items compared with
//! `backend/testdata/golden/describe/reference/<language>.json`, to the character.
//!
//! With `D2R_GOLDEN_UPDATE=1`, each golden file is rewritten with the text produced instead of
//! being compared.

use std::path::Path;

use d2r_core::describe::item_describer::ItemDescriber;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use d2r_test_tag::tag;
use serde_json::{Value, json};

/// Rewrites the golden files instead of comparing them when it is `1`.
const UPDATE_VARIABLE: &str = "D2R_GOLDEN_UPDATE";

/// Ironstone, whose code `*enr` is unknown to the tables.
const EXPANSION: [&str; 1] = ["unique:22"];

const WARLOCK: [&str; 11] = [
    // Arkaine's Valor: values in a range and a value per level
    "unique:251",
    // Crown of Ages: 1 to 2 sockets
    "unique:344",
    // Ethereal Edge and Wraithflight, always ethereal, the first one indestructible
    "unique:324",
    "unique:386",
    // Titan's Revenge, a throwing weapon of the Amazon
    "unique:281",
    // Hellfire Torch: a class picked at random, and charges
    "unique:400",
    // Ormus' Robes: a skill picked at random
    "unique:358",
    // Grim's Burning Dead: a monster without name
    "unique:182",
    // Immortal King's Stone Crusher: own, partial and full bonuses
    "set:75",
    // Civerb's Ward: own bonuses that need a given piece
    "set:0",
    // Civerb's Cudgel: an own bonus that always counts, among its properties
    "set:2",
];

/// `value` with the keys of its objects in alphabetical order, with or without the
/// `preserve_order` feature of serde_json.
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

fn described(kind: GameKind, keys: &[&str], language: Language) -> Value {
    let describer = ItemDescriber::game(kind);
    keys.iter()
        .map(|key| {
            let item = describer.describe_reference(key, language).expect(key);
            sorted(json!(item))
        })
        .collect()
}

#[tag(golden)]
#[test]
fn some_reference_items_match_their_golden_file_in_every_language() {
    for language in Language::ALL {
        let document = json!({
            "expansion": described(GameKind::Expansion, &EXPANSION, language),
            "warlock": described(GameKind::Warlock, &WARLOCK, language),
        });
        let produced = serde_json::to_string_pretty(&document).unwrap() + "\n";
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../testdata/golden/describe/reference")
            .join(format!("{}.json", language.key()));
        if std::env::var_os(UPDATE_VARIABLE).is_some_and(|value| value == "1") {
            std::fs::write(&path, produced).unwrap();
            continue;
        }
        let expected = std::fs::read_to_string(&path).unwrap();
        for (number, (got, want)) in (1..).zip(produced.lines().zip(expected.lines())) {
            assert_eq!(got, want, "{language:?}: first difference on line {number}");
        }
        assert_eq!(produced, expected, "{language:?}: another length");
    }
}
