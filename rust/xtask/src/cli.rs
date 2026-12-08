//! Entry point of `cargo xtask`: reads the arguments, runs the verification and reports.

use std::io::Write;
use std::path::Path;

use crate::verify::{Runner, verify};

const USAGE: &str = "usage : cargo xtask verify (lance toutes les barrières de qualité)";

/// Runs `cargo xtask <args>` and returns the exit code: 0 if the gates pass, 1 if gaps
/// remain, 2 for an incorrect usage.
pub fn run(args: &[String], root: &Path, runner: &mut dyn Runner, output: &mut dyn Write) -> u8 {
    if args != ["verify"] {
        let _ = writeln!(output, "{USAGE}");
        return 2;
    }
    let gaps = verify(root, runner);
    for gap in &gaps {
        let _ = writeln!(output, "{gap}");
    }
    if gaps.is_empty() {
        let _ = writeln!(output, "BARRIÈRES OK");
        0
    } else {
        let _ = writeln!(output, "{} écart(s)", gaps.len());
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fakes::Workspace;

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
            (0, "BARRIÈRES OK\n".to_string())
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
        assert!(lines[0].starts_with("couverture : quality/coverage-ledger.txt : "));
        assert_eq!(lines[1..], ["cargo deny a échoué", "2 écart(s)"]);
    }

    #[test]
    fn without_arguments_the_usage_is_printed() {
        let mut workspace = Workspace::new();
        let (code, text) = invoke(&mut workspace, &[]);
        assert_eq!(code, 2);
        assert!(text.contains("usage"), "text: {text}");
        assert!(text.contains("verify"), "text: {text}");
        assert!(workspace.runner.calls.is_empty());
    }

    #[test]
    fn another_argument_prints_the_usage() {
        for args in [&["other"][..], &["verify", "extra"][..]] {
            let mut workspace = Workspace::new();
            let (code, text) = invoke(&mut workspace, args);
            assert_eq!(code, 2, "{args:?}");
            assert!(text.contains("usage"), "{args:?}: {text}");
            assert!(workspace.runner.calls.is_empty(), "{args:?}");
        }
    }
}
