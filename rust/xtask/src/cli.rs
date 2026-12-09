//! Entry point of `cargo xtask`: reads the arguments, runs the command and reports.

use std::io::Write;
use std::path::Path;

use crate::shards::{self, Shard};
use crate::verify::{Runner, Scope, verify};

/// Text printed for an incorrect usage.
pub const USAGE: &str = "\
usage: cargo xtask verify [--without-mutants]
         every quality gate; --without-mutants: all of them but the mutations
       cargo xtask mutants --shard k/n
         mutants of shard k (from 0) of n, report in target/mutants-k/mutants.out
       cargo xtask mutants-check <outcomes.json>...
         survivors of the shard reports compared to quality/mutants-survivors.txt";

/// Printed when the gates of `verify` or `mutants-check` pass.
const GATES_OK: &str = "GATES OK";

/// Runs `cargo xtask <args>` and returns the exit code: 0 if the command succeeds, 1 if
/// gaps remain, 2 for an incorrect usage.
pub fn run(args: &[String], root: &Path, runner: &mut dyn Runner, output: &mut dyn Write) -> u8 {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let (gaps, success) = match words[..] {
        ["verify"] => (verify(root, runner, Scope::All), GATES_OK.to_string()),
        ["verify", "--without-mutants"] => (
            verify(root, runner, Scope::WithoutMutants),
            GATES_OK.to_string(),
        ),
        ["mutants", "--shard", shard] if let Some(shard) = Shard::parse(shard) => (
            shards::run_shard(root, runner, shard),
            format!("SHARD {shard} OK"),
        ),
        ["mutants-check", _, ..] => {
            let (total, gaps) = shards::check(root, &args[1..]);
            if let Some(total) = total {
                let _ = writeln!(output, "{total}");
            }
            (gaps, GATES_OK.to_string())
        }
        _ => {
            let _ = writeln!(output, "{USAGE}");
            return 2;
        }
    };
    for gap in &gaps {
        let _ = writeln!(output, "{gap}");
    }
    if gaps.is_empty() {
        let _ = writeln!(output, "{success}");
        0
    } else {
        let _ = writeln!(output, "{} gap(s)", gaps.len());
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fakes::{Workspace, mutation_report};

    fn invoke(workspace: &mut Workspace, args: &[&str]) -> (u8, String) {
        let args: Vec<String> = args.iter().map(|v| v.to_string()).collect();
        let root = workspace.root().to_path_buf();
        let mut text = Vec::new();
        let code = run(&args, &root, &mut workspace.runner, &mut text);
        (code, String::from_utf8(text).unwrap())
    }

    #[test]
    fn verify_without_gaps_prints_gates_ok() {
        let mut workspace = Workspace::new();
        assert_eq!(
            invoke(&mut workspace, &["verify"]),
            (0, "GATES OK\n".to_string())
        );
        assert_eq!(workspace.runner.calls.len(), 6);
    }

    #[test]
    fn verify_prints_each_gap_then_their_count() {
        let mut workspace = Workspace::new();
        workspace.remove("quality/coverage-ledger.txt");
        workspace.runner.set_output("deny", false, "");
        let (code, text) = invoke(&mut workspace, &["verify"]);
        assert_eq!(code, 1);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 3, "text: {text}");
        assert!(lines[0].starts_with("coverage: quality/coverage-ledger.txt: "));
        assert_eq!(lines[1..], ["cargo deny failed", "2 gap(s)"]);
    }

    const EXPECTED_USAGE: &str = "\
usage: cargo xtask verify [--without-mutants]
         every quality gate; --without-mutants: all of them but the mutations
       cargo xtask mutants --shard k/n
         mutants of shard k (from 0) of n, report in target/mutants-k/mutants.out
       cargo xtask mutants-check <outcomes.json>...
         survivors of the shard reports compared to quality/mutants-survivors.txt
";

    #[test]
    fn without_arguments_the_usage_is_printed() {
        let mut workspace = Workspace::new();
        let (code, text) = invoke(&mut workspace, &[]);
        assert_eq!(code, 2);
        assert_eq!(text, EXPECTED_USAGE);
        assert!(workspace.runner.calls.is_empty());
    }

    #[test]
    fn another_argument_prints_the_usage() {
        for args in [
            &["other"][..],
            &["verify", "extra"][..],
            &["verify", "--without-mutants", "extra"][..],
            &["mutants"][..],
            &["mutants", "--shard"][..],
            &["mutants", "--shard", "4/4"][..],
            &["mutants", "--other", "1/4"][..],
            &["mutants", "--shard", "1/4", "extra"][..],
            &["mutants-check"][..],
        ] {
            let mut workspace = Workspace::new();
            let (code, text) = invoke(&mut workspace, args);
            assert_eq!((code, text.as_str()), (2, EXPECTED_USAGE), "{args:?}");
            assert!(workspace.runner.calls.is_empty(), "{args:?}");
        }
    }

    #[test]
    fn verify_without_mutants_skips_the_mutations() {
        let mut workspace = Workspace::new();
        assert_eq!(
            invoke(&mut workspace, &["verify", "--without-mutants"]),
            (0, "GATES OK\n".to_string())
        );
        assert!(
            !workspace
                .runner
                .subcommands()
                .contains(&"mutants".to_string())
        );
        assert_eq!(workspace.runner.calls.len(), 5);
    }

    #[test]
    fn a_shard_without_gaps_prints_shard_ok() {
        let mut workspace = Workspace::new();
        workspace.write(
            "target/mutants-2/mutants.out/outcomes.json",
            &mutation_report(&[("xtask/src/a.rs", "replace > with >= in f", "CaughtMutant")]),
        );
        assert_eq!(
            invoke(&mut workspace, &["mutants", "--shard", "2/4"]),
            (0, "SHARD 2/4 OK\n".to_string())
        );
        assert_eq!(workspace.runner.subcommands(), ["mutants"]);
        assert!(workspace.runner.calls[0].contains(" --shard 2/4 "));
    }

    #[test]
    fn a_shard_without_report_prints_the_error_and_fails() {
        let mut workspace = Workspace::new();
        let (code, text) = invoke(&mut workspace, &["mutants", "--shard", "3/4"]);
        assert_eq!(code, 1);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 2, "text: {text}");
        assert!(lines[0].starts_with("target/mutants-3/mutants.out/outcomes.json unreadable ("));
        assert_eq!(lines[1], "1 gap(s)");
    }

    #[test]
    fn a_compliant_check_prints_gates_ok_without_running_anything() {
        let mut workspace = Workspace::new();
        workspace.write(
            "shards/0/outcomes.json",
            &mutation_report(&[("xtask/src/a.rs", "replace > with >= in f", "CaughtMutant")]),
        );
        workspace.write(
            "shards/1/outcomes.json",
            &mutation_report(&[("xtask/src/b.rs", "replace g -> bool with true", "Unviable")]),
        );
        assert_eq!(
            invoke(
                &mut workspace,
                &[
                    "mutants-check",
                    "shards/0/outcomes.json",
                    "shards/1/outcomes.json"
                ]
            ),
            (
                0,
                "mutants: 1 caught, 1 unviable, 0 missed\nGATES OK\n".to_string()
            )
        );
        assert!(workspace.runner.calls.is_empty());
    }

    #[test]
    fn a_check_reads_every_report_given() {
        let mut workspace = Workspace::new();
        workspace.write("shards/0/outcomes.json", &mutation_report(&[]));
        let (code, text) = invoke(
            &mut workspace,
            &[
                "mutants-check",
                "shards/0/outcomes.json",
                "shards/1/outcomes.json",
            ],
        );
        assert_eq!(code, 1);
        assert!(
            text.starts_with("shards/1/outcomes.json unreadable ("),
            "text: {text}"
        );
        assert!(text.ends_with("\n1 gap(s)\n"), "text: {text}");
    }

    #[test]
    fn a_check_prints_the_ledger_gaps_and_fails() {
        let mut workspace = Workspace::new();
        workspace.write(
            "shards/0/outcomes.json",
            &mutation_report(&[("xtask/src/a.rs", "replace > with >= in f", "MissedMutant")]),
        );
        assert_eq!(
            invoke(&mut workspace, &["mutants-check", "shards/0/outcomes.json"]),
            (
                1,
                "mutants: 0 caught, 0 unviable, 1 missed\n\
                 mutations: gap missing from the ledger: xtask/src/a.rs: replace > with >= in f\n\
                 1 gap(s)\n"
                    .to_string()
            )
        );
    }
}
