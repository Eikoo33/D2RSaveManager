//! Mutation tests split over several CI runners: `cargo xtask mutants --shard k/n` runs one
//! shard of the mutants, `cargo xtask mutants-check <reports…>` gathers the survivors of every
//! shard and compares them to the survivors ledger.

use std::fmt;
use std::path::Path;

use crate::ledger;
use crate::mutations::Tally;
use crate::verify::{self, Runner};

/// Shard `index` (from 0) of `count`, as written to `--shard` of cargo-mutants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shard {
    pub index: u32,
    pub count: u32,
}

impl Shard {
    /// Parses `k/n` (`k < n`); `None` otherwise.
    pub fn parse(text: &str) -> Option<Shard> {
        let (index, count) = text.split_once('/')?;
        let shard = Shard {
            index: index.parse().ok()?,
            count: count.parse().ok()?,
        };
        (shard.index < shard.count).then_some(shard)
    }
}

impl fmt::Display for Shard {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}/{}", self.index, self.count)
    }
}

/// Runs the mutants of `shard` (round-robin, to balance the runners) into
/// `target/mutants-<index>`; the gaps are the errors (launch, missing report, failed
/// baseline) and the survivors missing from the ledger. The stale ledger lines are left to
/// [`check`], a shard seeing only part of the mutants.
pub fn run_shard(root: &Path, runner: &mut dyn Runner, shard: Shard) -> Vec<String> {
    let folder = format!("mutants-{}", shard.index);
    let output = root.join("target").join(&folder);
    let output = output.to_string_lossy();
    let shard = shard.to_string();
    let args = [
        "--shard",
        &shard,
        "--sharding",
        "round-robin",
        "--output",
        &output,
    ];
    let report = format!("target/{folder}/mutants.out/outcomes.json");
    match verify::run_mutants(runner, &args).and_then(|()| verify::read_report(root, &report)) {
        Ok(found) => verify::mutation_gaps(root, &found.survivors)
            .into_iter()
            .filter(|gap| !gap.contains(ledger::STALE_LINE))
            .collect(),
        Err(error) => vec![error],
    }
}

/// Gathers the survivors of the `reports` (paths relative to `root`, or absolute) and
/// compares them to the survivors ledger; returns the total count of the mutants (`None`
/// if a report is unreadable, which stops the check) and the gaps.
pub fn check(root: &Path, reports: &[String]) -> (Option<Tally>, Vec<String>) {
    let mut survivors = Vec::new();
    let mut total = Tally::default();
    for report in reports {
        match verify::read_report(root, report) {
            Ok(found) => {
                survivors.extend(found.survivors);
                total += found.tally;
            }
            Err(error) => return (None, vec![error]),
        }
    }
    (Some(total), verify::mutation_gaps(root, &survivors))
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::*;
    use crate::fakes::{Workspace, mutation_report};

    const REPORT_1: &str = "target/mutants-1/mutants.out/outcomes.json";

    fn shard(index: u32, count: u32) -> Shard {
        Shard { index, count }
    }

    fn run(workspace: &mut Workspace, shard: Shard) -> Vec<String> {
        let root = workspace.root().to_path_buf();
        run_shard(&root, &mut workspace.runner, shard)
    }

    fn check_gaps(root: &Path, reports: &[String]) -> Vec<String> {
        check(root, reports).1
    }

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|v| v.to_string()).collect()
    }

    #[tag(unit)]
    #[test]
    fn a_shard_is_parsed_from_k_slash_n() {
        assert_eq!(Shard::parse("0/4"), Some(shard(0, 4)));
        assert_eq!(Shard::parse("3/4"), Some(shard(3, 4)));
        assert_eq!(Shard::parse("12/20"), Some(shard(12, 20)));
    }

    #[tag(unit)]
    #[test]
    fn an_invalid_shard_is_refused() {
        for text in [
            "4/4", "5/4", "0/0", "a/4", "1/b", "1", "", "/4", "1/", "1/4/2", "-1/4", " 1/4",
        ] {
            assert_eq!(Shard::parse(text), None, "{text:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_shard_runs_cargo_mutants_round_robin_into_its_own_folder() {
        let mut workspace = Workspace::new();
        workspace.write(REPORT_1, &mutation_report(&[]));
        let output = workspace
            .root()
            .join("target")
            .join("mutants-1")
            .to_string_lossy()
            .to_string();
        assert_eq!(run(&mut workspace, shard(1, 4)), Vec::<String>::new());
        assert_eq!(
            workspace.runner.calls,
            [format!(
                "cargo mutants --workspace --jobs 2 --shard 1/4 --sharding round-robin --output {output}"
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_exit_code_of_cargo_mutants_is_not_a_failure_of_the_shard() {
        let mut workspace = Workspace::new();
        workspace.write(REPORT_1, &mutation_report(&[]));
        workspace.runner.set_output("mutants", false, "");
        assert_eq!(run(&mut workspace, shard(1, 4)), Vec::<String>::new());
    }

    #[tag(unit)]
    #[test]
    fn a_survivor_missing_from_the_ledger_fails_the_shard() {
        let mut workspace = Workspace::new();
        workspace.write(
            REPORT_1,
            &mutation_report(&[
                ("xtask/src/a.rs", "replace > with >= in f", "MissedMutant"),
                ("xtask/src/b.rs", "replace g -> bool with true", "Timeout"),
                (
                    "xtask/src/c.rs",
                    "replace h -> bool with true",
                    "CaughtMutant",
                ),
            ]),
        );
        assert_eq!(
            run(&mut workspace, shard(1, 4)),
            [
                "mutations: gap missing from the ledger: xtask/src/a.rs: replace > with >= in f",
                "mutations: gap missing from the ledger: xtask/src/b.rs: replace g -> bool with true",
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_shard_ignores_the_ledger_lines_of_the_other_shards() {
        let mut workspace = Workspace::new();
        workspace.write(
            REPORT_1,
            &mutation_report(&[("xtask/src/a.rs", "replace > with >= in f", "MissedMutant")]),
        );
        workspace.write(
            "quality/mutants-survivors.txt",
            "xtask/src/a.rs: replace > with >= in f | equivalent: justification\n\
             xtask/src/z.rs: replace z -> bool with true | equivalent: justification\n",
        );
        assert_eq!(run(&mut workspace, shard(1, 4)), Vec::<String>::new());
    }

    #[tag(unit)]
    #[test]
    fn a_launch_error_of_a_shard_is_returned() {
        let mut workspace = Workspace::new();
        workspace.write(REPORT_1, &mutation_report(&[]));
        workspace
            .runner
            .set_error("mutants", "cargo: cannot be launched");
        assert_eq!(
            run(&mut workspace, shard(1, 4)),
            ["cargo: cannot be launched"]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_shard_without_report_is_an_error() {
        // cargo-mutants writes no outcomes.json (nor baseline) for a shard without mutants.
        let mut workspace = Workspace::new();
        let gaps = run(&mut workspace, shard(1, 4));
        assert_eq!(gaps.len(), 1, "gaps: {gaps:?}");
        assert!(
            gaps[0].starts_with("target/mutants-1/mutants.out/outcomes.json unreadable ("),
            "gaps: {gaps:?}"
        );
    }

    #[tag(unit)]
    #[test]
    fn a_failed_baseline_of_a_shard_is_an_error_naming_its_report() {
        let mut workspace = Workspace::new();
        workspace.write(
            REPORT_1,
            r#"{"outcomes":[{"scenario":"Baseline","summary":"Failure"}]}"#,
        );
        assert_eq!(
            run(&mut workspace, shard(1, 4)),
            [
                "target/mutants-1/mutants.out/outcomes.json: mutation report: the baseline scenario failed (Failure)"
            ]
        );
    }

    /// Workspace with two shard reports: `a` missed in the first, `b` in the second.
    fn two_reports() -> (Workspace, Vec<String>) {
        let workspace = Workspace::new();
        workspace.write(
            "shards/rust-mutants-0/outcomes.json",
            &mutation_report(&[
                ("xtask/src/a.rs", "replace > with >= in a", "MissedMutant"),
                (
                    "xtask/src/a.rs",
                    "replace a -> bool with true",
                    "CaughtMutant",
                ),
            ]),
        );
        workspace.write(
            "shards/rust-mutants-1/outcomes.json",
            &mutation_report(&[("xtask/src/b.rs", "replace > with >= in b", "Timeout")]),
        );
        let reports = strings(&[
            "shards/rust-mutants-0/outcomes.json",
            "shards/rust-mutants-1/outcomes.json",
        ]);
        (workspace, reports)
    }

    #[tag(unit)]
    #[test]
    fn the_survivors_of_every_report_are_compared_to_the_ledger() {
        let (workspace, reports) = two_reports();
        workspace.write(
            "quality/mutants-survivors.txt",
            "xtask/src/a.rs: replace > with >= in a | equivalent: justification\n\
             xtask/src/c.rs: replace f -> bool with true | equivalent: justification\n",
        );
        assert_eq!(
            check_gaps(workspace.root(), &reports),
            [
                "mutations: gap missing from the ledger: xtask/src/b.rs: replace > with >= in b",
                "mutations: stale ledger line (to remove): xtask/src/c.rs: replace f -> bool with true",
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn survivors_spread_over_the_reports_and_all_listed_are_compliant() {
        let (workspace, reports) = two_reports();
        workspace.write(
            "quality/mutants-survivors.txt",
            "xtask/src/b.rs: replace > with >= in b | equivalent: justification\n\
             xtask/src/a.rs: replace > with >= in a | equivalent: justification\n",
        );
        assert_eq!(check_gaps(workspace.root(), &reports), Vec::<String>::new());
    }

    #[tag(unit)]
    #[test]
    fn an_absolute_report_path_is_read_as_is() {
        let (workspace, _) = two_reports();
        let report = workspace
            .root()
            .join("shards/rust-mutants-1/outcomes.json")
            .to_string_lossy()
            .to_string();
        workspace.write(
            "quality/mutants-survivors.txt",
            "xtask/src/b.rs: replace > with >= in b | equivalent: justification\n",
        );
        assert_eq!(
            check_gaps(workspace.root(), &[report]),
            Vec::<String>::new()
        );
    }

    #[tag(unit)]
    #[test]
    fn the_check_adds_up_the_counts_of_every_report() {
        let (workspace, reports) = two_reports();
        assert_eq!(
            check(workspace.root(), &reports).0,
            Some(Tally {
                caught: 1,
                unviable: 0,
                missed: 2
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn a_check_stopped_by_an_unreadable_report_has_no_count() {
        let (workspace, mut reports) = two_reports();
        reports.push("shards/rust-mutants-2/outcomes.json".to_string());
        assert_eq!(check(workspace.root(), &reports).0, None);
    }

    #[tag(unit)]
    #[test]
    fn a_missing_report_stops_the_check_with_its_path() {
        let (workspace, mut reports) = two_reports();
        reports.push("shards/rust-mutants-2/outcomes.json".to_string());
        let gaps = check_gaps(workspace.root(), &reports);
        assert_eq!(gaps.len(), 1, "gaps: {gaps:?}");
        assert!(
            gaps[0].starts_with("shards/rust-mutants-2/outcomes.json unreadable ("),
            "gaps: {gaps:?}"
        );
    }

    #[tag(unit)]
    #[test]
    fn a_report_with_a_failed_baseline_stops_the_check_with_its_path() {
        let (workspace, reports) = two_reports();
        workspace.write(
            "shards/rust-mutants-0/outcomes.json",
            r#"{"outcomes":[{"scenario":"Baseline","summary":"Failure"}]}"#,
        );
        assert_eq!(
            check_gaps(workspace.root(), &reports),
            [
                "shards/rust-mutants-0/outcomes.json: mutation report: the baseline scenario failed (Failure)"
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_missing_survivors_ledger_is_a_gap() {
        let (workspace, reports) = two_reports();
        workspace.remove("quality/mutants-survivors.txt");
        let gaps = check_gaps(workspace.root(), &reports);
        assert_eq!(gaps.len(), 1, "gaps: {gaps:?}");
        assert!(
            gaps[0].starts_with("mutations: quality/mutants-survivors.txt: "),
            "gaps: {gaps:?}"
        );
    }
}
