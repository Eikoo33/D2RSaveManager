//! Sequence of the quality gates of `cargo xtask verify`: layers of the modules of `d2r-app`
//! compared to their ledger, types of the tests, format, lints, tests, coverage compared to its
//! ledger, mutations compared to their ledger, licenses.

use std::fs;
use std::path::Path;

use crate::layers::{self, Layers};
use crate::ledger::{self, Ledger};
use crate::{coverage, mutations, tags};

const APP_SOURCES: &str = "crates/d2r-app/src";
const LAYERS_FILE: &str = "quality/app-layers.txt";
const LAYERS_LEDGER: &str = "quality/app-layers-ledger.txt";
const TOOLCHAIN_FILE: &str = "rust-toolchain-coverage.toml";
const COVERAGE_LEDGER: &str = "quality/coverage-ledger.txt";
const MUTANTS_LEDGER: &str = "quality/mutants-survivors.txt";
const MUTANTS_REPORT: &str = "target/mutants.out/outcomes.json";

/// Output of a program launched by a [`Runner`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    pub success: bool,
    pub stdout: String,
}

/// Port that runs the tools; the working directory is the workspace root.
pub trait Runner {
    fn run(&mut self, program: &str, args: &[String]) -> Result<Output, String>;
}

/// Gates run by [`verify`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// Every gate.
    All,
    /// Every gate but the mutations, run by shards on the CI (`crate::shards`).
    WithoutMutants,
}

/// Runs the gates of `scope` in order and returns the gaps found (empty if everything is
/// compliant). A failing tool stops the verification; layer, tag, coverage and mutation gaps do
/// not.
pub fn verify(root: &Path, runner: &mut dyn Runner, scope: Scope) -> Vec<String> {
    let mut gaps = Vec::new();
    if let Err(error) = gates(root, runner, scope, &mut gaps) {
        gaps.push(error);
    }
    gaps
}

/// Chains the gates, adding their gaps to `gaps`; `Err` stops the rest.
fn gates(
    root: &Path,
    runner: &mut dyn Runner,
    scope: Scope,
    gaps: &mut Vec<String>,
) -> Result<(), String> {
    gaps.extend(layer_gaps(root));
    gaps.extend(tags::check(root).err().unwrap_or_default());
    tool(runner, "fmt", &["--all", "--check"])?;
    tool(
        runner,
        "clippy",
        &["--workspace", "--all-targets", "--", "-D", "warnings"],
    )?;
    tool(runner, "test", &["--workspace"])?;

    let toolchain = coverage_toolchain(root)?;
    let summary = run_cargo(
        runner,
        &[
            &format!("+{toolchain}"),
            "llvm-cov",
            "--branch",
            "--workspace",
            "--json",
            "--summary-only",
        ],
    )?;
    if !summary.success {
        return Err(failure("llvm-cov"));
    }
    let coverage = coverage::gaps(&summary.stdout, &root.to_string_lossy())?;
    let keys: Vec<String> = coverage.iter().map(|gap| gap.key.clone()).collect();
    for message in compare_to_ledger(root, COVERAGE_LEDGER, &keys) {
        let detail = message
            .strip_prefix(ledger::UNLISTED_GAP)
            .and_then(|key| coverage.iter().find(|gap| gap.key == key))
            .map(|gap| {
                format!(
                    " (missed lines: {}, missed branches: {})",
                    gap.missed_lines, gap.missed_branches
                )
            })
            .unwrap_or_default();
        gaps.push(format!("coverage: {message}{detail}"));
    }

    if scope == Scope::All {
        let target = root.join("target").to_string_lossy().to_string();
        run_mutants(runner, &["--output", &target])?;
        let report = read_report(root, MUTANTS_REPORT)?;
        gaps.extend(mutation_gaps(root, &report.survivors));
    }

    tool(runner, "deny", &["check"])
}

/// Runs `cargo mutants --workspace --jobs 2 <args…>`. Its exit code is not a failure: 2
/// reports missed mutants. Two mutants run at a time (the CI runner has 4 cores).
pub(crate) fn run_mutants(runner: &mut dyn Runner, args: &[&str]) -> Result<(), String> {
    let mut all = vec!["mutants", "--workspace", "--jobs", "2"];
    all.extend_from_slice(args);
    run_cargo(runner, &all).map(drop)
}

/// Reads the cargo-mutants report `report` (relative to `root`, or absolute); an
/// unreadable report or a failed baseline is an error naming it.
pub(crate) fn read_report(root: &Path, report: &str) -> Result<mutations::Report, String> {
    let text = fs::read_to_string(root.join(report))
        .map_err(|error| format!("{report} unreadable ({error})"))?;
    mutations::read(&text).map_err(|error| format!("{report}: {error}"))
}

/// Gaps between the `survivors` and the survivors ledger, as `mutations: ` messages.
pub(crate) fn mutation_gaps(root: &Path, survivors: &[String]) -> Vec<String> {
    compare_to_ledger(root, MUTANTS_LEDGER, survivors)
        .into_iter()
        .map(|message| format!("mutations: {message}"))
        .collect()
}

/// Runs `cargo <args…>`.
fn run_cargo(runner: &mut dyn Runner, args: &[&str]) -> Result<Output, String> {
    let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
    runner.run("cargo", &args)
}

/// Runs `cargo <subcommand> <args…>`; a failure stops the verification.
fn tool(runner: &mut dyn Runner, subcommand: &str, args: &[&str]) -> Result<(), String> {
    let mut all = vec![subcommand];
    all.extend_from_slice(args);
    if run_cargo(runner, &all)?.success {
        Ok(())
    } else {
        Err(failure(subcommand))
    }
}

fn failure(subcommand: &str) -> String {
    format!("cargo {subcommand} failed")
}

/// Value of the `channel = "…"` line of the coverage toolchain file.
fn coverage_toolchain(root: &Path) -> Result<String, String> {
    let text = fs::read_to_string(root.join(TOOLCHAIN_FILE))
        .map_err(|error| format!("{TOOLCHAIN_FILE} unreadable ({error})"))?;
    text.lines()
        .find_map(|line| {
            line.trim()
                .strip_prefix("channel")?
                .trim_start()
                .strip_prefix('=')?
                .trim()
                .strip_prefix('"')?
                .strip_suffix('"')
        })
        .map(str::to_string)
        .ok_or_else(|| format!("{TOOLCHAIN_FILE}: missing line channel = \"…\""))
}

/// Gaps of the layers of the top-level modules of `d2r-app`, as `layers: ` messages: the
/// errors of the layers, then the links compared to their ledger, an unlisted link followed by
/// its detail. An unreadable layers file or source folder is a gap of its own.
fn layer_gaps(root: &Path) -> Vec<String> {
    let layers = match fs::read_to_string(root.join(LAYERS_FILE))
        .map_err(|error| error.to_string())
        .and_then(|text| Layers::parse(&text))
    {
        Ok(layers) => layers,
        Err(error) => return vec![format!("layers: {LAYERS_FILE}: {error}")],
    };
    let files = match layers::read_sources(&root.join(APP_SOURCES)) {
        Ok(files) => files,
        Err(error) => return vec![format!("layers: {APP_SOURCES} unreadable ({error})")],
    };
    let judgement = layers::judge(&layers, &files);
    let keys: Vec<String> = judgement.gaps.iter().map(|gap| gap.key.clone()).collect();
    let ledger_messages = compare_to_ledger(root, LAYERS_LEDGER, &keys)
        .into_iter()
        .map(|message| {
            let detail = message
                .strip_prefix(ledger::UNLISTED_GAP)
                .and_then(|key| judgement.gaps.iter().find(|gap| gap.key == key))
                .map(layers::LinkGap::detail)
                .unwrap_or_default();
            format!("{message}{detail}")
        });
    judgement
        .errors
        .iter()
        .cloned()
        .chain(ledger_messages)
        .map(|message| format!("layers: {message}"))
        .collect()
}

/// Messages of `ledger::compare` for the `relative` ledger, or the error reading it
/// (missing or unreadable file), which is a gap that does not stop the verification.
fn compare_to_ledger(root: &Path, relative: &str, found: &[String]) -> Vec<String> {
    fs::read_to_string(root.join(relative))
        .map_err(|error| error.to_string())
        .and_then(|text| Ledger::parse(&text))
        .map(|ledger| ledger::compare(found, &ledger))
        .unwrap_or_else(|error| vec![format!("{relative}: {error}")])
}

#[cfg(test)]
mod tests {
    use std::fs;

    use d2r_test_tag::tag;

    use crate::fakes::{TOOLCHAIN, Workspace, mutation_report};

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|v| v.to_string()).collect()
    }

    const ALL: [&str; 6] = ["fmt", "clippy", "test", "llvm-cov", "mutants", "deny"];

    #[tag(unit)]
    #[test]
    fn when_everything_passes_the_commands_run_in_order_without_gaps() {
        let mut workspace = Workspace::new();
        let target = workspace
            .root()
            .join("target")
            .to_string_lossy()
            .to_string();
        assert_eq!(workspace.verify(), Vec::<String>::new());
        assert_eq!(
            workspace.runner.calls,
            strings(&[
                "cargo fmt --all --check",
                "cargo clippy --workspace --all-targets -- -D warnings",
                "cargo test --workspace",
                &format!("cargo +{TOOLCHAIN} llvm-cov --branch --workspace --json --summary-only"),
                &format!("cargo mutants --workspace --jobs 2 --output {target}"),
                "cargo deny check",
            ])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_launch_error_stops_the_verification_with_its_message() {
        let mut workspace = Workspace::new();
        workspace
            .runner
            .set_error("clippy", "cargo: cannot be launched");
        assert_eq!(workspace.verify(), ["cargo: cannot be launched"]);
        assert_eq!(workspace.runner.subcommands(), ["fmt", "clippy"]);
    }

    #[tag(unit)]
    #[test]
    fn a_fmt_failure_stops_the_verification() {
        let mut workspace = Workspace::new();
        workspace.runner.set_output("fmt", false, "");
        assert_eq!(workspace.verify(), ["cargo fmt failed"]);
        assert_eq!(workspace.runner.subcommands(), ["fmt"]);
    }

    #[tag(unit)]
    #[test]
    fn a_clippy_failure_stops_the_verification() {
        let mut workspace = Workspace::new();
        workspace.runner.set_output("clippy", false, "");
        assert_eq!(workspace.verify(), ["cargo clippy failed"]);
        assert_eq!(workspace.runner.subcommands(), ["fmt", "clippy"]);
    }

    #[tag(unit)]
    #[test]
    fn a_test_failure_stops_the_verification() {
        let mut workspace = Workspace::new();
        workspace.runner.set_output("test", false, "");
        assert_eq!(workspace.verify(), ["cargo test failed"]);
        assert_eq!(workspace.runner.subcommands(), ["fmt", "clippy", "test"]);
    }

    #[tag(unit)]
    #[test]
    fn the_coverage_toolchain_is_read_from_its_file() {
        let mut workspace = Workspace::new();
        workspace.write(
            "rust-toolchain-coverage.toml",
            "[toolchain]\ncomponents = [\"llvm-tools-preview\"]\n  channel   =   \"nightly-2099-01-31\"  \n",
        );
        assert_eq!(workspace.verify(), Vec::<String>::new());
        assert_eq!(
            workspace.runner.calls[3],
            "cargo +nightly-2099-01-31 llvm-cov --branch --workspace --json --summary-only"
        );
    }

    #[tag(unit)]
    #[test]
    fn a_missing_toolchain_file_is_an_error() {
        let mut workspace = Workspace::new();
        workspace.remove("rust-toolchain-coverage.toml");
        let gaps = workspace.verify();
        assert!(
            gaps.iter()
                .any(|e| e.starts_with("rust-toolchain-coverage.toml unreadable (")),
            "gaps: {gaps:?}"
        );
        assert!(
            !workspace
                .runner
                .subcommands()
                .contains(&"llvm-cov".to_string())
        );
    }

    #[tag(unit)]
    #[test]
    fn a_toolchain_file_without_channel_is_an_error() {
        let mut workspace = Workspace::new();
        workspace.write(
            "rust-toolchain-coverage.toml",
            "[toolchain]\nprofile = \"minimal\"\n",
        );
        let gaps = workspace.verify();
        assert_eq!(
            gaps,
            ["rust-toolchain-coverage.toml: missing line channel = \"…\""]
        );
        assert!(
            !workspace
                .runner
                .subcommands()
                .contains(&"llvm-cov".to_string())
        );
    }

    #[tag(unit)]
    #[test]
    fn an_llvm_cov_failure_stops_the_verification() {
        let mut workspace = Workspace::new();
        workspace.runner.set_output("llvm-cov", false, "");
        assert_eq!(workspace.verify(), ["cargo llvm-cov failed"]);
        assert_eq!(
            workspace.runner.subcommands(),
            ["fmt", "clippy", "test", "llvm-cov"]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_invalid_coverage_summary_is_an_error() {
        let mut workspace = Workspace::new();
        workspace.runner.set_output("llvm-cov", true, "{ not json");
        let gaps = workspace.verify();
        assert!(gaps.iter().any(|e| e.contains("JSON")), "gaps: {gaps:?}");
    }

    #[tag(unit)]
    #[test]
    fn a_coverage_gap_is_reported_with_its_counts_without_stopping() {
        let mut workspace = Workspace::new();
        workspace.set_coverage(&[
            ("xtask/src/main.rs", 5, 3, 4, 3),
            ("xtask/src/lib.rs", 2, 2, 0, 0),
        ]);
        assert_eq!(
            workspace.verify(),
            [
                "coverage: gap missing from the ledger: xtask/src/main.rs (missed lines: 2, missed branches: 1)"
            ]
        );
        assert_eq!(workspace.runner.subcommands(), ALL);
    }

    #[tag(unit)]
    #[test]
    fn a_stale_coverage_ledger_line_is_reported() {
        let mut workspace = Workspace::new();
        workspace.write(
            "quality/coverage-ledger.txt",
            "xtask/src/main.rs | entry point launched by cargo\n",
        );
        assert_eq!(
            workspace.verify(),
            ["coverage: stale ledger line (to remove): xtask/src/main.rs"]
        );
        assert_eq!(workspace.runner.subcommands(), ALL);
    }

    #[tag(unit)]
    #[test]
    fn a_gap_listed_in_the_coverage_ledger_is_compliant() {
        let mut workspace = Workspace::new();
        workspace.set_coverage(&[("xtask/src/main.rs", 1, 0, 0, 0)]);
        workspace.write(
            "quality/coverage-ledger.txt",
            "xtask/src/main.rs | entry point launched by cargo\n",
        );
        assert_eq!(workspace.verify(), Vec::<String>::new());
    }

    /// A ledger error is reported (message containing each of `fragments`) without stopping
    /// the verification: every command is run.
    fn assert_ledger_error_without_stop(workspace: &mut Workspace, fragments: &[&str]) {
        let gaps = workspace.verify();
        assert!(
            gaps.iter()
                .any(|e| fragments.iter().all(|fragment| e.contains(fragment))),
            "gaps: {gaps:?}"
        );
        assert_eq!(workspace.runner.subcommands(), ALL);
    }

    #[tag(unit)]
    #[test]
    fn a_missing_coverage_ledger_is_an_error() {
        let mut workspace = Workspace::new();
        workspace.remove("quality/coverage-ledger.txt");
        assert_ledger_error_without_stop(
            &mut workspace,
            &["coverage: quality/coverage-ledger.txt: "],
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unreadable_coverage_ledger_is_an_error() {
        let mut workspace = Workspace::new();
        workspace.write("quality/coverage-ledger.txt", "xtask/src/main.rs | DEBT\n");
        assert_ledger_error_without_stop(
            &mut workspace,
            &[
                "coverage: quality/coverage-ledger.txt: line 1: a DEBT justification is no longer allowed",
            ],
        );
    }

    #[tag(unit)]
    #[test]
    fn a_missing_mutants_ledger_is_an_error() {
        let mut workspace = Workspace::new();
        workspace.remove("quality/mutants-survivors.txt");
        assert_ledger_error_without_stop(
            &mut workspace,
            &["mutations: quality/mutants-survivors.txt: "],
        );
    }

    #[tag(unit)]
    #[test]
    fn a_missed_mutant_is_reported_without_stopping() {
        let mut workspace = Workspace::new();
        workspace.write(
            "target/mutants.out/outcomes.json",
            &mutation_report(&[
                ("xtask/src/a.rs", "replace > with >= in f", "MissedMutant"),
                (
                    "xtask/src/a.rs",
                    "replace f -> bool with true",
                    "CaughtMutant",
                ),
            ]),
        );
        assert_eq!(
            workspace.verify(),
            ["mutations: gap missing from the ledger: xtask/src/a.rs: replace > with >= in f"]
        );
        assert_eq!(workspace.runner.subcommands(), ALL);
    }

    #[tag(unit)]
    #[test]
    fn a_compliant_mutants_ledger_reports_nothing() {
        let mut workspace = Workspace::new();
        workspace.write(
            "target/mutants.out/outcomes.json",
            &mutation_report(&[("xtask/src/a.rs", "replace > with >= in f", "MissedMutant")]),
        );
        workspace.write(
            "quality/mutants-survivors.txt",
            "xtask/src/a.rs: replace > with >= in f | equivalent: justification\n",
        );
        assert_eq!(workspace.verify(), Vec::<String>::new());
    }

    #[tag(unit)]
    #[test]
    fn the_mutants_exit_code_is_not_a_failure() {
        let mut workspace = Workspace::new();
        workspace.runner.set_output("mutants", false, "");
        assert_eq!(workspace.verify(), Vec::<String>::new());
        assert_eq!(workspace.runner.subcommands(), ALL);
    }

    #[tag(unit)]
    #[test]
    fn a_missing_mutation_report_stops_the_verification() {
        let mut workspace = Workspace::new();
        workspace.remove("target/mutants.out/outcomes.json");
        let gaps = workspace.verify();
        assert!(
            gaps.iter()
                .any(|e| e.starts_with("target/mutants.out/outcomes.json unreadable (")),
            "gaps: {gaps:?}"
        );
        assert!(!workspace.runner.subcommands().contains(&"deny".to_string()));
    }

    #[tag(unit)]
    #[test]
    fn a_failed_mutation_baseline_scenario_is_an_error() {
        let mut workspace = Workspace::new();
        workspace.write(
            "target/mutants.out/outcomes.json",
            r#"{"outcomes":[{"scenario":"Baseline","summary":"Failure"}]}"#,
        );
        let gaps = workspace.verify();
        assert_eq!(
            gaps,
            [
                "target/mutants.out/outcomes.json: mutation report: the baseline scenario failed (Failure)"
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn without_mutants_every_other_gate_runs_in_order() {
        let mut workspace = Workspace::new();
        workspace.remove("target/mutants.out/outcomes.json");
        assert_eq!(workspace.verify_without_mutants(), Vec::<String>::new());
        assert_eq!(
            workspace.runner.subcommands(),
            ["fmt", "clippy", "test", "llvm-cov", "deny"]
        );
    }

    #[tag(unit)]
    #[test]
    fn without_mutants_the_coverage_gaps_are_still_reported() {
        let mut workspace = Workspace::new();
        workspace.set_coverage(&[("xtask/src/main.rs", 5, 3, 4, 3)]);
        assert_eq!(
            workspace.verify_without_mutants(),
            [
                "coverage: gap missing from the ledger: xtask/src/main.rs (missed lines: 2, missed branches: 1)"
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_deny_failure_is_reported() {
        let mut workspace = Workspace::new();
        workspace.runner.set_output("deny", false, "");
        assert_eq!(workspace.verify(), ["cargo deny failed"]);
        assert_eq!(workspace.runner.subcommands(), ALL);
    }

    #[tag(unit)]
    #[test]
    fn a_layer_gap_is_reported_with_its_detail_without_stopping() {
        let mut workspace = Workspace::new();
        workspace.write("crates/d2r-app/src/time.rs", "use crate::scan::Snapshot;\n");
        workspace.write(
            "crates/d2r-app/src/time/clock.rs",
            "use crate::scan::Clock;\n",
        );
        workspace.write("crates/d2r-app/src/time/notes.md", "crate::unknown::X\n");
        assert_eq!(
            workspace.verify(),
            [
                "layers: gap missing from the ledger: time -> scan (layers 0 -> 1, cited by time.rs, time/clock.rs)"
            ]
        );
        assert_eq!(workspace.runner.subcommands(), ALL);
    }

    #[tag(unit)]
    #[test]
    fn a_layer_gap_listed_in_its_ledger_is_compliant() {
        let mut workspace = Workspace::new();
        workspace.write("crates/d2r-app/src/time.rs", "use crate::scan::Snapshot;\n");
        workspace.write(
            "quality/app-layers-ledger.txt",
            "time -> scan | Snapshot, removed by TASK-1\n",
        );
        assert_eq!(workspace.verify(), Vec::<String>::new());
    }

    #[tag(unit)]
    #[test]
    fn a_stale_layers_ledger_line_is_reported() {
        let mut workspace = Workspace::new();
        workspace.write(
            "quality/app-layers-ledger.txt",
            "time -> scan | Snapshot, removed by TASK-1\n",
        );
        assert_eq!(
            workspace.verify(),
            ["layers: stale ledger line (to remove): time -> scan"]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_errors_of_the_layers_are_reported() {
        let mut workspace = Workspace::new();
        workspace.write("quality/app-layers.txt", "time | 0\n");
        assert_eq!(
            workspace.verify(),
            ["layers: module \"scan\" is missing from the layers file"]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_layers_gate_runs_first_and_does_not_stop_the_others() {
        let mut workspace = Workspace::new();
        workspace.write("quality/app-layers.txt", "time | 0\n");
        workspace.runner.set_output("fmt", false, "");
        assert_eq!(
            workspace.verify(),
            [
                "layers: module \"scan\" is missing from the layers file",
                "cargo fmt failed"
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_missing_layers_file_is_an_error() {
        let mut workspace = Workspace::new();
        workspace.remove("quality/app-layers.txt");
        assert_ledger_error_without_stop(&mut workspace, &["layers: quality/app-layers.txt: "]);
    }

    #[tag(unit)]
    #[test]
    fn an_invalid_layers_file_is_an_error() {
        let mut workspace = Workspace::new();
        workspace.write("quality/app-layers.txt", "time | 0\ntime | 1\n");
        assert_ledger_error_without_stop(
            &mut workspace,
            &["layers: quality/app-layers.txt: line 2: module \"time\" listed twice"],
        );
    }

    #[tag(unit)]
    #[test]
    fn a_missing_layers_ledger_is_an_error() {
        let mut workspace = Workspace::new();
        workspace.remove("quality/app-layers-ledger.txt");
        assert_ledger_error_without_stop(
            &mut workspace,
            &["layers: quality/app-layers-ledger.txt: "],
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unreadable_source_folder_is_an_error() {
        let mut workspace = Workspace::new();
        fs::remove_dir_all(workspace.root().join("crates/d2r-app/src")).unwrap();
        assert_ledger_error_without_stop(
            &mut workspace,
            &["layers: crates/d2r-app/src unreadable ("],
        );
    }

    #[tag(unit)]
    #[test]
    fn without_mutants_the_layer_gaps_are_still_reported() {
        let mut workspace = Workspace::new();
        workspace.write("crates/d2r-app/src/time.rs", "use crate::scan::Snapshot;\n");
        assert_eq!(
            workspace.verify_without_mutants(),
            ["layers: gap missing from the ledger: time -> scan (layers 0 -> 1, cited by time.rs)"]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_test_without_its_tag_is_reported_without_stopping() {
        let mut workspace = Workspace::new();
        workspace.write("xtask/src/a.rs", "#[test]\nfn b() {}\n");
        let expected = ["tags: xtask/src/a.rs: b: no tag"];
        assert_eq!(workspace.verify(), expected);
        assert_eq!(workspace.runner.subcommands(), ALL);
        assert_eq!(workspace.verify_without_mutants(), expected);
    }

    #[tag(unit)]
    #[test]
    fn the_tags_gate_runs_after_the_layers_and_does_not_stop_the_others() {
        let mut workspace = Workspace::new();
        workspace.write("quality/app-layers.txt", "time | 0\n");
        workspace.write("xtask/src/a.rs", "#[test]\nfn b() {}\n");
        workspace.runner.set_output("fmt", false, "");
        assert_eq!(
            workspace.verify(),
            [
                "layers: module \"scan\" is missing from the layers file",
                "tags: xtask/src/a.rs: b: no tag",
                "cargo fmt failed"
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_source_that_cannot_be_read_for_its_tags_is_an_error() {
        let mut workspace = Workspace::new();
        fs::create_dir_all(workspace.root().join("xtask/src")).unwrap();
        fs::write(workspace.root().join("xtask/src/a.rs"), [0xff]).unwrap();
        assert_ledger_error_without_stop(&mut workspace, &["tags: xtask/src unreadable ("]);
    }
}
