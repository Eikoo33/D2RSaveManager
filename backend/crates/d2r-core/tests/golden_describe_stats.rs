//! Description of the stats compared with `golden/describe/stats/<language>.json` (output of
//! the Java `StatsGolden`, copied byte for byte into `backend/testdata/golden/describe/stats/`),
//! to the character. The cases are read back from the golden file (identifier, layer, value,
//! character level, combinations) and each one is described again by `describe_stats`; the
//! lines produced must equal the lines of the golden file.

use std::path::{Path, PathBuf};

use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::language::Language;
use d2r_save::item::ItemStat;
use serde_json::Value;

/// Stats described one by one in the golden file: identifiers 0 to 519.
const STAT_COUNT: usize = 520;
/// Combinations of stats described together in the golden file.
const COMBINATION_COUNT: usize = 24;

/// Golden file of the stats in `language`.
fn golden(language: Language) -> Value {
    let name = match language {
        Language::En => "en",
        Language::Fr => "fr",
    };
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/golden/describe/stats")
        .join(format!("{name}.json"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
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
                stats: vec![stat(id, layer, value)],
                character_level: level,
                expected: lines(case),
            });
        }
    }
    for (index, combination) in combinations.iter().enumerate() {
        let stats: Vec<ItemStat> = combination["stats"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| stat(int(s, "id"), int(s, "layer"), int(s, "value")))
            .collect();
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

/// Describes every case of the golden file in `language`; on differences, prints them all
/// and fails on the first one, with its context.
fn check(language: Language) {
    let describer = ItemDescriber::game();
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

#[test]
fn stats_match_their_english_golden_file() {
    check(Language::En);
}

#[test]
fn stats_match_their_french_golden_file() {
    check(Language::Fr);
}
