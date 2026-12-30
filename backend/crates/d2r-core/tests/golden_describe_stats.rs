//! Description of the stats compared with `backend/testdata/golden/describe/stats/<language>.json`,
//! to the character. The cases are read back from the golden file (identifier, layer, value,
//! character level, combinations) and each one is described again by `describe_stats`; the
//! lines produced must equal the lines of the golden file.
//!
//! With `D2R_GOLDEN_UPDATE=1`, the lines of each case of the golden file are rewritten with the
//! lines produced instead of being compared; the cases themselves stay as they are.

use std::path::{Path, PathBuf};

use d2r_core::describe::item_describer::ItemDescriber;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::item_stat::ItemStat;
use d2r_game_data::language::Language;
use d2r_test_tag::tag;
use serde_json::Value;

/// Stats described one by one in the golden file: identifiers 0 to 519.
const STAT_COUNT: usize = 520;
/// Combinations of stats described together in the golden file.
const COMBINATION_COUNT: usize = 24;

/// Rewrites the golden files instead of comparing them when it is `1`.
const UPDATE_VARIABLE: &str = "D2R_GOLDEN_UPDATE";

/// Path of the golden file of the stats in `language`.
fn golden_path(language: Language) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/golden/describe/stats")
        .join(format!("{}.json", language.key()))
}

/// Golden file of the stats in `language`.
fn golden(language: Language) -> Value {
    serde_json::from_str(&std::fs::read_to_string(golden_path(language)).unwrap()).unwrap()
}

fn int(value: &Value, key: &str) -> i32 {
    i32::try_from(value[key].as_i64().unwrap()).unwrap()
}

fn lines(value: &Value) -> Vec<String> {
    value["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|line| line.as_str().unwrap().to_owned())
        .collect()
}

fn stat(id: i32, layer: i32, value: i32) -> ItemStat {
    ItemStat { id, layer, value }
}

/// A case of the golden file: its context, the stats described and the expected lines.
struct Case {
    context: String,
    stats: Vec<ItemStat>,
    character_level: i32,
    expected: Vec<String>,
}

/// Every case of the golden file: each stat alone, then the combinations.
fn cases(golden: &Value) -> Vec<Case> {
    let stats = golden["stats"].as_array().unwrap();
    let combinations = golden["combinations"].as_array().unwrap();
    assert_eq!(stats.len(), STAT_COUNT, "stats of the golden file");
    assert_eq!(
        combinations.len(),
        COMBINATION_COUNT,
        "combinations of the golden file"
    );
    let mut all = Vec::new();
    for entry in stats {
        let id = int(entry, "id");
        for case in entry["cases"].as_array().unwrap() {
            let (layer, value, level) = (
                int(case, "layer"),
                int(case, "value"),
                int(case, "characterLevel"),
            );
            all.push(Case {
                context: format!("id {id}, layer {layer}, value {value}, level {level}"),
                stats: case_stats(Some(id), case),
                character_level: level,
                expected: lines(case),
            });
        }
    }
    for (index, combination) in combinations.iter().enumerate() {
        let stats = case_stats(None, combination);
        let level = int(combination, "characterLevel");
        all.push(Case {
            context: format!("combination {index} {stats:?}, level {level}"),
            stats,
            character_level: level,
            expected: lines(combination),
        });
    }
    all
}

/// Stats of a case or a combination of the golden file.
fn case_stats(id: Option<i32>, case: &Value) -> Vec<ItemStat> {
    match id {
        Some(id) => vec![stat(id, int(case, "layer"), int(case, "value"))],
        None => case["stats"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| stat(int(s, "id"), int(s, "layer"), int(s, "value")))
            .collect(),
    }
}

/// Rewrites the lines of every case of the golden file in `language` with the lines produced,
/// in the format of the golden files (`to_string_pretty` followed by a line feed).
fn update(language: Language) {
    let describer = ItemDescriber::game(GameKind::Warlock);
    let mut golden = golden(language);
    let describe = |id: Option<i32>, case: &mut Value| {
        let stats = case_stats(id, case);
        let lines = describer.describe_stats(&stats, int(case, "characterLevel"), language);
        case["lines"] = Value::from(lines);
    };
    for entry in golden["stats"].as_array_mut().unwrap() {
        let id = int(entry, "id");
        for case in entry["cases"].as_array_mut().unwrap() {
            describe(Some(id), case);
        }
    }
    for combination in golden["combinations"].as_array_mut().unwrap() {
        describe(None, combination);
    }
    let text = serde_json::to_string_pretty(&golden).unwrap() + "\n";
    std::fs::write(golden_path(language), text).unwrap();
}

/// Describes every case of the golden file in `language`; on differences, prints them all
/// and fails on the first one, with its context. In update mode, rewrites the golden file
/// instead ([`update`]).
fn check(language: Language) {
    if std::env::var_os(UPDATE_VARIABLE).is_some_and(|value| value == "1") {
        update(language);
        return;
    }
    let describer = ItemDescriber::game(GameKind::Warlock);
    let differences: Vec<String> = cases(&golden(language))
        .iter()
        .filter_map(|case| {
            let produced = describer.describe_stats(&case.stats, case.character_level, language);
            (produced != case.expected).then(|| {
                format!(
                    "{language:?}, {}: expected {:?}, produced {produced:?}",
                    case.context, case.expected
                )
            })
        })
        .collect();
    for difference in &differences {
        eprintln!("{difference}");
    }
    assert!(
        differences.is_empty(),
        "{} difference(s) with the golden file of the stats, first: {}",
        differences.len(),
        differences[0]
    );
}

#[tag(golden)]
#[test]
fn stats_match_their_golden_file_in_every_language() {
    for language in Language::ALL {
        check(language);
    }
}
