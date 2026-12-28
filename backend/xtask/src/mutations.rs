//! Reading of the `cargo mutants` report (`mutants.out/outcomes.json`, version 27.1.0): the
//! missed or timed-out mutants, keys of the survivors ledger.

use std::fmt;
use std::ops::AddAssign;

use serde_json::Value;

/// Number of mutants per outcome; `missed` counts the missed and timed-out mutants.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Tally {
    pub caught: usize,
    pub unviable: usize,
    pub missed: usize,
}

impl fmt::Display for Tally {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "mutants: {} caught, {} unviable, {} missed",
            self.caught, self.unviable, self.missed
        )
    }
}

impl AddAssign for Tally {
    fn add_assign(&mut self, other: Tally) {
        self.caught += other.caught;
        self.unviable += other.unviable;
        self.missed += other.missed;
    }
}

/// What a cargo-mutants report tells: the survivors (missed or timed-out mutants, keys of
/// the survivors ledger) and the count of the mutants per outcome.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Report {
    pub survivors: Vec<String>,
    pub tally: Tally,
}

/// Reads `outcomes_json`: survivors sorted, duplicates kept, each key being
/// `<relative file, '/' separators>: <description shown by cargo-mutants>`, without line
/// nor column. A failed baseline scenario is an error.
pub fn read(outcomes_json: &str) -> Result<Report, String> {
    let report: Value = serde_json::from_str(outcomes_json)
        .map_err(|error| format!("mutation report: invalid JSON ({error})"))?;
    let issues = report
        .get("outcomes")
        .and_then(Value::as_array)
        .ok_or_else(unexpected_format)?;
    let mut found = Report::default();
    for issue in issues {
        let summary = issue
            .get("summary")
            .and_then(Value::as_str)
            .ok_or_else(unexpected_format)?;
        match issue.get("scenario") {
            Some(Value::String(scenario)) if scenario == "Baseline" => {
                if summary != "Success" {
                    return Err(format!(
                        "mutation report: the baseline scenario failed ({summary})"
                    ));
                }
            }
            Some(Value::Object(scenario)) if scenario.contains_key("Mutant") => match summary {
                "MissedMutant" | "Timeout" => {
                    let key = mutant_key(&scenario["Mutant"]).ok_or_else(unexpected_format)?;
                    found.survivors.push(key);
                    found.tally.missed += 1;
                }
                "CaughtMutant" => found.tally.caught += 1,
                "Unviable" => found.tally.unviable += 1,
                _ => {}
            },
            _ => return Err(unexpected_format()),
        }
    }
    found.survivors.sort();
    Ok(found)
}

fn unexpected_format() -> String {
    "mutation report: unexpected format (expected outcomes[], scenario, summary and Mutant.name / file)"
        .to_string()
}

/// `<file>: <description>` from `name` (`<file>:<line>:<column>: <description>`).
fn mutant_key(mutant: &Value) -> Option<String> {
    let file = mutant.get("file")?.as_str()?;
    let name = mutant.get("name")?.as_str()?;
    let position = name.strip_prefix(file)?.strip_prefix(':')?;
    let (_line, rest) = position.split_once(':')?;
    let (_column, description) = rest.split_once(": ")?;
    Some(format!("{}: {description}", file.replace('\\', "/")))
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::*;

    fn gaps(outcomes_json: &str) -> Result<Vec<String>, String> {
        read(outcomes_json).map(|report| report.survivors)
    }

    #[tag(unit)]
    #[test]
    fn the_mutants_are_counted_by_outcome() {
        let json = report(vec![
            baseline("Success"),
            mutant("a.rs", 1, 1, DESCRIPTION, "CaughtMutant"),
            mutant("a.rs", 2, 1, DESCRIPTION, "CaughtMutant"),
            mutant("a.rs", 3, 1, DESCRIPTION, "CaughtMutant"),
            mutant("a.rs", 4, 1, DESCRIPTION, "Unviable"),
            mutant("a.rs", 5, 1, DESCRIPTION, "Unviable"),
            mutant("a.rs", 6, 1, DESCRIPTION, "MissedMutant"),
            mutant("a.rs", 7, 1, DESCRIPTION, "Timeout"),
            mutant("a.rs", 8, 1, DESCRIPTION, "Timeout"),
            mutant("a.rs", 9, 1, DESCRIPTION, "Timeout"),
            mutant("a.rs", 10, 1, DESCRIPTION, "Timeout"),
        ]);
        assert_eq!(
            read(&json).unwrap().tally,
            Tally {
                caught: 3,
                unviable: 2,
                missed: 5
            }
        );
    }

    /// Baseline scenario in the observed format, `summary` being `Success` or `Failure`.
    fn baseline(summary: &str) -> serde_json::Value {
        serde_json::json!({
            "scenario": "Baseline",
            "summary": summary,
            "log_path": "log/baseline.log",
            "diff_path": null,
            "phase_results": []
        })
    }

    /// Mutant in the observed format; `file` fills the `file` field and the start of `name`.
    fn mutant(
        file: &str,
        line: u64,
        column: u64,
        description: &str,
        summary: &str,
    ) -> serde_json::Value {
        serde_json::json!({
            "scenario": {
                "Mutant": {
                    "name": format!("{file}:{line}:{column}: {description}"),
                    "package": "xtask",
                    "file": file,
                    "function": {
                        "function_name": "compare",
                        "return_type": "-> Vec<String>",
                        "span": { "start": { "line": 51, "column": 1 }, "end": { "line": 71, "column": 2 } }
                    },
                    "span": {
                        "start": { "line": line, "column": column },
                        "end": { "line": line, "column": column + 1 }
                    },
                    "replacement": ">=",
                    "genre": "BinaryOperator"
                }
            },
            "summary": summary,
            "log_path": "log/mutant.log",
            "diff_path": "diff/mutant.diff",
            "phase_results": []
        })
    }

    fn report(issues: Vec<serde_json::Value>) -> String {
        serde_json::json!({
            "outcomes": issues,
            "total_mutants": 0,
            "missed": 0,
            "caught": 0,
            "timeout": 0,
            "unviable": 0,
            "success": 0,
            "cargo_mutants_version": "27.1.0"
        })
        .to_string()
    }

    const DESCRIPTION: &str = "replace > with >= in compare";

    #[tag(unit)]
    #[test]
    fn a_tally_is_shown_as_its_three_counts() {
        let tally = Tally {
            caught: 120,
            unviable: 7,
            missed: 2,
        };
        assert_eq!(
            tally.to_string(),
            "mutants: 120 caught, 7 unviable, 2 missed"
        );
    }

    #[tag(unit)]
    #[test]
    fn tallies_are_added_count_by_count() {
        let mut total = Tally {
            caught: 1,
            unviable: 2,
            missed: 3,
        };
        total += Tally {
            caught: 10,
            unviable: 20,
            missed: 30,
        };
        assert_eq!(
            total,
            Tally {
                caught: 11,
                unviable: 22,
                missed: 33
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn a_caught_mutant_is_ignored() {
        let json = report(vec![
            baseline("Success"),
            mutant("xtask/src/ledger.rs", 62, 32, DESCRIPTION, "CaughtMutant"),
        ]);
        assert_eq!(gaps(&json).unwrap(), Vec::<String>::new());
    }

    #[tag(unit)]
    #[test]
    fn a_missed_mutant_makes_a_gap_without_line_nor_column() {
        let json = report(vec![
            baseline("Success"),
            mutant("xtask/src/ledger.rs", 62, 32, DESCRIPTION, "MissedMutant"),
        ]);
        assert_eq!(
            gaps(&json).unwrap(),
            ["xtask/src/ledger.rs: replace > with >= in compare"]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_timed_out_mutant_makes_a_gap() {
        let json = report(vec![
            baseline("Success"),
            mutant(
                "xtask/src/ledger.rs",
                19,
                9,
                "replace Ledger::parse -> Result<Ledger, String> with Ok(Default::default())",
                "Timeout",
            ),
        ]);
        assert_eq!(
            gaps(&json).unwrap(),
            [
                "xtask/src/ledger.rs: replace Ledger::parse -> Result<Ledger, String> with Ok(Default::default())"
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unviable_mutant_is_ignored() {
        let json = report(vec![
            baseline("Success"),
            mutant("xtask/src/coverage.rs", 17, 5, DESCRIPTION, "Unviable"),
        ]);
        assert_eq!(gaps(&json).unwrap(), Vec::<String>::new());
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_mutant_outcome_is_neither_counted_nor_a_survivor() {
        let json = report(vec![
            baseline("Success"),
            mutant("xtask/src/coverage.rs", 17, 5, DESCRIPTION, "Failure"),
        ]);
        assert_eq!(read(&json).unwrap(), Report::default());
    }

    #[tag(unit)]
    #[test]
    fn a_failed_baseline_scenario_is_an_error() {
        let json = report(vec![
            baseline("Failure"),
            mutant("xtask/src/ledger.rs", 62, 32, DESCRIPTION, "MissedMutant"),
        ]);
        let error = gaps(&json).unwrap_err();
        assert_eq!(
            error,
            "mutation report: the baseline scenario failed (Failure)"
        );
    }

    #[tag(unit)]
    #[test]
    fn duplicates_are_kept() {
        let json = report(vec![
            baseline("Success"),
            mutant("xtask/src/ledger.rs", 62, 32, DESCRIPTION, "MissedMutant"),
            mutant("xtask/src/ledger.rs", 64, 18, DESCRIPTION, "MissedMutant"),
        ]);
        assert_eq!(
            gaps(&json).unwrap(),
            [
                "xtask/src/ledger.rs: replace > with >= in compare",
                "xtask/src/ledger.rs: replace > with >= in compare"
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_windows_path_is_normalized() {
        let json = report(vec![
            baseline("Success"),
            mutant(
                r"crates\d2r-core\src\lib.rs",
                3,
                7,
                DESCRIPTION,
                "MissedMutant",
            ),
        ]);
        assert_eq!(
            gaps(&json).unwrap(),
            ["crates/d2r-core/src/lib.rs: replace > with >= in compare"]
        );
    }

    #[tag(unit)]
    #[test]
    fn invalid_json_is_refused() {
        let error = gaps("{ not json").unwrap_err();
        assert!(
            error.starts_with("mutation report: invalid JSON ("),
            "message: {error}"
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unexpected_format_is_refused() {
        let without_name = {
            let mut m = mutant("a.rs", 1, 1, DESCRIPTION, "MissedMutant");
            m["scenario"]["Mutant"]
                .as_object_mut()
                .unwrap()
                .remove("name");
            m
        };
        let without_file = {
            let mut m = mutant("a.rs", 1, 1, DESCRIPTION, "MissedMutant");
            m["scenario"]["Mutant"]
                .as_object_mut()
                .unwrap()
                .remove("file");
            m
        };
        let name_without_position = {
            let mut m = mutant("a.rs", 1, 1, DESCRIPTION, "MissedMutant");
            m["scenario"]["Mutant"]["name"] =
                serde_json::json!("a.rs: replace > with >= in compare");
            m
        };
        let without_summary = {
            let mut m = mutant("a.rs", 1, 1, DESCRIPTION, "MissedMutant");
            m.as_object_mut().unwrap().remove("summary");
            m
        };
        let unknown_scenario = serde_json::json!({ "scenario": 42, "summary": "MissedMutant" });
        let unknown_string_scenario =
            serde_json::json!({ "scenario": "Other", "summary": "Success" });
        let object_scenario_without_mutant =
            serde_json::json!({ "scenario": { "Other": {} }, "summary": "CaughtMutant" });
        let mut cases = vec!["{}".to_string(), r#"{"outcomes":{}}"#.to_string()];
        for issue in [
            without_name,
            without_file,
            name_without_position,
            without_summary,
            unknown_scenario,
            unknown_string_scenario,
            object_scenario_without_mutant,
        ] {
            cases.push(report(vec![baseline("Success"), issue]));
        }
        for json in cases {
            let error = gaps(&json).unwrap_err();
            assert_eq!(
                error,
                "mutation report: unexpected format (expected outcomes[], scenario, summary and Mutant.name / file)",
                "{json}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn gaps_are_sorted() {
        let json = report(vec![
            mutant("xtask/src/ledger.rs", 62, 32, DESCRIPTION, "MissedMutant"),
            baseline("Success"),
            mutant(
                "crates/d2r-core/src/lib.rs",
                9,
                1,
                "replace f -> bool with true",
                "Timeout",
            ),
            mutant(
                "crates/d2r-core/src/lib.rs",
                2,
                1,
                "replace f -> bool with false",
                "MissedMutant",
            ),
        ]);
        assert_eq!(
            gaps(&json).unwrap(),
            [
                "crates/d2r-core/src/lib.rs: replace f -> bool with false",
                "crates/d2r-core/src/lib.rs: replace f -> bool with true",
                "xtask/src/ledger.rs: replace > with >= in compare"
            ]
        );
    }
}
