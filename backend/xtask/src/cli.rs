//! Entry point of `cargo xtask`: reads the arguments, runs the command and reports.

use std::io::Write;
use std::path::Path;

use clap::{Parser, Subcommand};

use crate::compare::{self, Exhaustive, Mode, Server};
use crate::measure;
use crate::shards::{self, Shard};
use crate::tags;
use crate::verify::{Runner, Scope, verify};

/// Arguments of `cargo xtask`.
#[derive(Parser)]
#[command(
    name = "xtask",
    bin_name = "cargo xtask",
    about = "Development tasks: quality gates and mutation shards",
    arg_required_else_help = true,
    disable_help_subcommand = true
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Every quality gate
    Verify {
        /// All the gates but the mutations
        #[arg(long)]
        without_mutants: bool,
    },
    /// Mutants of shard k (from 0) of n, report in target/mutants-k/mutants.out
    Mutants {
        /// Shard k/n, with k < n
        #[arg(long, value_name = "k/n", value_parser = parse_shard)]
        shard: Shard,
    },
    /// Survivors of the shard reports compared to quality/mutants-survivors.txt
    MutantsCheck {
        /// Reports of the shards
        #[arg(value_name = "outcomes.json", required = true)]
        reports: Vec<String>,
    },
    /// Number of tests of each type
    TestTypes,
    /// Start-up time, scan duration and peak memory of a server command
    Measure(measure::Arguments),
    /// Responses of a reference and a candidate server compared on the same API requests
    Compare {
        /// Base URL of the reference server, http://host:port
        #[arg(long, value_name = "URL", value_parser = Server::parse)]
        reference: Server,
        /// Base URL of the candidate server, http://host:port
        #[arg(long, value_name = "URL", value_parser = Server::parse)]
        candidate: Server,
        /// Also send the writes of the golden files, then the reads again. They change the
        /// saves, the settings and the backups of the servers: start both on disposable COPIES
        /// of the saves only
        #[arg(long)]
        writes: bool,
        /// Also compare every character, stash, page of items, unique and set, and a search per
        /// item name, found in the responses of the reference, in the four combinations of
        /// languages (en/en, fr/fr, en/fr, fr/en). It changes the languages of the servers, given
        /// back at the end: start both on disposable COPIES of the saves only
        #[arg(long)]
        exhaustive: bool,
        /// Searches per item name in each combination of languages, at most, spread over the
        /// sorted names
        #[arg(long, value_name = "N", default_value_t = 500, requires = "exhaustive")]
        max_searches: usize,
    },
}

fn parse_shard(text: &str) -> Result<Shard, String> {
    Shard::parse(text).ok_or_else(|| "expected k/n with k < n".to_string())
}

/// Gaps of `compare` printed, at most: the others are only counted.
const SHOWN_GAPS: usize = 200;

/// Printed when the gates of `verify` or `mutants-check` pass.
const GATES_OK: &str = "GATES OK";

/// Runs `cargo xtask <args>` and returns the exit code: 0 if the command succeeds (or the help
/// is asked for), 1 if gaps remain, 2 for an incorrect usage (the error and the usage are
/// printed).
pub fn run(args: &[String], root: &Path, runner: &mut dyn Runner, output: &mut dyn Write) -> u8 {
    let cli = match Cli::try_parse_from(
        std::iter::once("xtask").chain(args.iter().map(String::as_str)),
    ) {
        Ok(cli) => cli,
        Err(error) => {
            let _ = write!(output, "{}", error.render());
            return if error.exit_code() == 0 { 0 } else { 2 };
        }
    };
    let mut shown = usize::MAX;
    let (gaps, success) = match cli.command {
        Command::Verify { without_mutants } => {
            let scope = if without_mutants {
                Scope::WithoutMutants
            } else {
                Scope::All
            };
            (verify(root, runner, scope), GATES_OK.to_string())
        }
        Command::Mutants { shard } => (
            shards::run_shard(root, runner, shard),
            format!("SHARD {shard} OK"),
        ),
        Command::MutantsCheck { reports } => {
            let (total, gaps) = shards::check(root, &reports);
            if let Some(total) = total {
                let _ = writeln!(output, "{total}");
            }
            (gaps, GATES_OK.to_string())
        }
        Command::TestTypes => match tags::check(root) {
            Ok(counts) => (Vec::new(), tags::table(&counts)),
            Err(gaps) => (gaps, String::new()),
        },
        Command::Measure(arguments) => return measure::run(&arguments, output),
        Command::Compare {
            reference,
            candidate,
            writes,
            exhaustive,
            max_searches,
        } => {
            let golden_dir = root.join("testdata/golden/api/en");
            let mode = if writes { Mode::Writes } else { Mode::Reads };
            let exhaustive = exhaustive.then_some(Exhaustive { max_searches });
            let found = compare::compare(
                &golden_dir,
                &d2r_replay::API_REQUESTS,
                &reference,
                &candidate,
                mode,
                exhaustive.as_ref(),
            );
            for skipped in &found.skipped {
                let _ = writeln!(output, "{skipped}");
            }
            for tally in &found.summary {
                let _ = writeln!(
                    output,
                    "{} {}: {} compared, {} identical, {} different",
                    tally.label,
                    tally.family,
                    tally.compared,
                    tally.compared - tally.different,
                    tally.different
                );
            }
            shown = SHOWN_GAPS;
            (
                found.gaps,
                format!("SAME RESPONSES ({} requests)", found.count),
            )
        }
    };
    for gap in gaps.iter().take(shown) {
        let _ = writeln!(output, "{gap}");
    }
    let hidden = gaps.len().saturating_sub(shown);
    if hidden > 0 {
        let _ = writeln!(output, "{hidden} more gaps not shown");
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
    use d2r_test_tag::tag;

    use super::*;
    use crate::fakes::{ClosedPort, Workspace, mutation_report};

    fn invoke(workspace: &mut Workspace, args: &[&str]) -> (u8, String) {
        let args: Vec<String> = args.iter().map(|v| v.to_string()).collect();
        let root = workspace.root().to_path_buf();
        let mut text = Vec::new();
        let code = run(&args, &root, &mut workspace.runner, &mut text);
        (code, String::from_utf8(text).unwrap())
    }

    #[tag(unit)]
    #[test]
    fn verify_without_gaps_prints_gates_ok() {
        let mut workspace = Workspace::new();
        assert_eq!(
            invoke(&mut workspace, &["verify"]),
            (0, "GATES OK\n".to_string())
        );
        assert_eq!(workspace.runner.calls.len(), 6);
    }

    #[tag(unit)]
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

    const EXPECTED_HELP: &str = "\
Development tasks: quality gates and mutation shards

Usage: cargo xtask <COMMAND>

Commands:
  verify         Every quality gate
  mutants        Mutants of shard k (from 0) of n, report in target/mutants-k/mutants.out
  mutants-check  Survivors of the shard reports compared to quality/mutants-survivors.txt
  test-types     Number of tests of each type
  measure        Start-up time, scan duration and peak memory of a server command
  compare        Responses of a reference and a candidate server compared on the same API requests

Options:
  -h, --help  Print help
";

    #[tag(unit)]
    #[test]
    fn without_arguments_the_help_is_printed_as_an_incorrect_usage() {
        let mut workspace = Workspace::new();
        assert_eq!(invoke(&mut workspace, &[]), (2, EXPECTED_HELP.to_string()));
        assert!(workspace.runner.calls.is_empty());
    }

    #[tag(unit)]
    #[test]
    fn the_help_flag_prints_the_help_and_succeeds() {
        let mut workspace = Workspace::new();
        assert_eq!(
            invoke(&mut workspace, &["--help"]),
            (0, EXPECTED_HELP.to_string())
        );
        assert!(workspace.runner.calls.is_empty());
    }

    #[tag(unit)]
    #[test]
    fn the_help_of_a_subcommand_describes_its_options() {
        let mut workspace = Workspace::new();
        assert_eq!(
            invoke(&mut workspace, &["verify", "--help"]),
            (
                0,
                "Every quality gate\n\n\
                 Usage: cargo xtask verify [OPTIONS]\n\n\
                 Options:\n      \
                 --without-mutants  All the gates but the mutations\n  \
                 -h, --help             Print help\n"
                    .to_string()
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_or_missing_argument_prints_the_error_and_the_usage() {
        for (args, usage) in [
            (&["other"][..], "cargo xtask <COMMAND>"),
            (&["verify", "extra"][..], "cargo xtask verify [OPTIONS]"),
            (
                &["verify", "--without-mutants", "extra"][..],
                "cargo xtask verify [OPTIONS]",
            ),
            (&["mutants"][..], "cargo xtask mutants --shard <k/n>"),
            (
                &["mutants", "--other", "1/4"][..],
                "cargo xtask mutants --shard <k/n>",
            ),
            (
                &["mutants", "--shard", "1/4", "extra"][..],
                "cargo xtask mutants --shard <k/n>",
            ),
            (
                &["mutants-check"][..],
                "cargo xtask mutants-check <outcomes.json>...",
            ),
        ] {
            let mut workspace = Workspace::new();
            let (code, text) = invoke(&mut workspace, args);
            assert_eq!(code, 2, "{args:?}: {text}");
            assert!(text.starts_with("error: "), "{args:?}: {text}");
            assert!(
                text.ends_with(&format!(
                    "\n\nUsage: {usage}\n\nFor more information, try '--help'.\n"
                )),
                "{args:?}: {text}"
            );
            assert!(workspace.runner.calls.is_empty(), "{args:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_missing_shard_value_prints_the_error() {
        let mut workspace = Workspace::new();
        assert_eq!(
            invoke(&mut workspace, &["mutants", "--shard"]),
            (
                2,
                "error: a value is required for '--shard <k/n>' but none was supplied\n\n\
                 For more information, try '--help'.\n"
                    .to_string()
            )
        );
        assert!(workspace.runner.calls.is_empty());
    }

    #[tag(unit)]
    #[test]
    fn an_invalid_shard_is_explained() {
        let mut workspace = Workspace::new();
        assert_eq!(
            invoke(&mut workspace, &["mutants", "--shard", "4/4"]),
            (
                2,
                "error: invalid value '4/4' for '--shard <k/n>': expected k/n with k < n\n\n\
                 For more information, try '--help'.\n"
                    .to_string()
            )
        );
        assert!(workspace.runner.calls.is_empty());
    }

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn test_types_prints_the_number_of_tests_of_each_type() {
        let mut workspace = Workspace::new();
        workspace.write("xtask/src/a.rs", "#[tag(golden)]\n#[test]\nfn b() {}\n");
        assert_eq!(
            invoke(&mut workspace, &["test-types"]),
            (
                0,
                "type        | tests\n\
                 unit        |     0\n\
                 integration |     0\n\
                 golden      |     1\n\
                 measure     |     0\n"
                    .to_string()
            )
        );
        assert!(workspace.runner.calls.is_empty());
    }

    #[tag(unit)]
    #[test]
    fn test_types_names_the_tests_it_cannot_count_and_fails() {
        let mut workspace = Workspace::new();
        workspace.write("xtask/src/a.rs", "#[test]\nfn b() {}\n");
        assert_eq!(
            invoke(&mut workspace, &["test-types"]),
            (1, "tags: xtask/src/a.rs: b: no tag\n1 gap(s)\n".to_string())
        );
    }

    #[tag(unit)]
    #[test]
    fn test_types_without_sources_is_an_error() {
        let mut workspace = Workspace::new();
        std::fs::remove_dir_all(workspace.root().join("crates")).unwrap();
        let (code, text) = invoke(&mut workspace, &["test-types"]);
        assert_eq!(code, 1);
        assert!(text.starts_with("tags: crates unreadable ("), "{text}");
        assert!(text.ends_with(")\n1 gap(s)\n"), "{text}");
    }

    #[tag(unit)]
    #[test]
    fn measure_reports_a_server_that_cannot_be_launched() {
        let port = ClosedPort::new();
        let mut workspace = Workspace::new();
        let (code, text) = invoke(
            &mut workspace,
            &[
                "measure",
                "--port",
                &port.port.to_string(),
                "--",
                "missing-program-d2r",
                "-jar",
            ],
        );
        assert_eq!(code, 1);
        assert!(
            text.starts_with("measure failed: missing-program-d2r: cannot be launched ("),
            "{text}"
        );
        assert!(workspace.runner.calls.is_empty());
    }

    #[tag(unit)]
    #[test]
    fn measure_refuses_port_8080_an_invalid_variable_or_a_missing_command() {
        for (args, error) in [
            (
                &["measure", "--port", "8080", "--", "d2r-server.exe"][..],
                "invalid value '8080' for '--port <PORT>': \
                 8080 is the port of the installed application",
            ),
            (
                &[
                    "measure",
                    "--port",
                    "18191",
                    "--env",
                    "NAME",
                    "--",
                    "d2r-server.exe",
                ][..],
                "invalid value 'NAME' for '--env <NAME=VALUE>': expected NAME=VALUE",
            ),
            (
                &["measure", "--port", "18191"][..],
                "the following required arguments were not provided:",
            ),
            (
                &["measure", "--", "d2r-server.exe"][..],
                "the following required arguments were not provided:",
            ),
        ] {
            let mut workspace = Workspace::new();
            let (code, text) = invoke(&mut workspace, args);
            assert_eq!(code, 2, "{args:?}: {text}");
            assert!(
                text.starts_with(&format!("error: {error}")),
                "{args:?}: {text}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn the_help_of_measure_describes_its_options() {
        let mut workspace = Workspace::new();
        assert_eq!(
            invoke(&mut workspace, &["measure", "--help"]),
            (
                0,
                "Start-up time, scan duration and peak memory of a server command\n\n\
                 Usage: cargo xtask measure [OPTIONS] --port <PORT> -- <COMMAND>...\n\n\
                 Arguments:\n  \
                 <COMMAND>...  Server command and its arguments\n\n\
                 Options:\n      \
                 --port <PORT>       Port the server listens on (D2R_PORT is set to it), 8080 refused\n      \
                 --env <NAME=VALUE>  Variable added to the environment of the server\n  \
                 -h, --help              Print help\n"
                    .to_string()
            )
        );
    }
}
