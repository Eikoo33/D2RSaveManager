//! Real runner: launches the tools as system processes, in the workspace root.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::verify::{Output, Runner};

/// Launches a program in `root`, captures its standard output and lets its standard error
/// through (tool progress).
#[derive(Debug, Clone)]
pub struct SystemCommand {
    root: PathBuf,
}

impl SystemCommand {
    pub fn new(root: &Path) -> SystemCommand {
        SystemCommand {
            root: root.to_path_buf(),
        }
    }
}

impl Runner for SystemCommand {
    fn run(&mut self, program: &str, args: &[String]) -> Result<Output, String> {
        let output = Command::new(program)
            .args(args)
            .current_dir(&self.root)
            .stderr(Stdio::inherit())
            .output()
            .map_err(|error| format!("{program}: cannot be launched ({error})"))?;
        Ok(Output {
            success: output.status.success(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use d2r_test_tag::tag;
    use std::fs;
    use tempfile::TempDir;

    fn arguments(values: &[&str]) -> Vec<String> {
        values.iter().map(|v| v.to_string()).collect()
    }

    #[tag(integration)]
    #[test]
    fn cargo_version_succeeds_and_its_output_is_captured() {
        let dir = TempDir::new().unwrap();
        let output = SystemCommand::new(dir.path())
            .run("cargo", &arguments(&["--version"]))
            .unwrap();
        assert!(output.success);
        assert!(output.stdout.contains("cargo"), "stdout: {}", output.stdout);
    }

    #[tag(integration)]
    #[test]
    fn the_program_is_launched_in_the_root() {
        let dir = TempDir::new().unwrap();
        fs::write(
            dir.path().join("Cargo.toml"),
            "[package]\nname = \"essai\"\nversion = \"0.1.0\"\n",
        )
        .unwrap();
        let name = dir
            .path()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_string();
        let output = SystemCommand::new(dir.path())
            .run(
                "cargo",
                &arguments(&["locate-project", "--message-format", "plain"]),
            )
            .unwrap();
        assert!(output.success);
        assert!(output.stdout.contains(&name), "stdout: {}", output.stdout);
    }

    #[tag(unit)]
    #[test]
    fn a_missing_program_is_an_error_naming_it() {
        let dir = TempDir::new().unwrap();
        let error = SystemCommand::new(dir.path())
            .run("missing-program-d2r", &[])
            .unwrap_err();
        assert!(
            error.starts_with("missing-program-d2r: cannot be launched ("),
            "message: {error}"
        );
    }

    #[tag(integration)]
    #[test]
    fn a_program_exiting_with_an_error_returns_a_failure() {
        let dir = TempDir::new().unwrap();
        let output = SystemCommand::new(dir.path())
            .run("cargo", &arguments(&["unknown-subcommand-d2r"]))
            .unwrap();
        assert!(!output.success);
    }
}
