//! Hand-written fakes for the xtask tests: programmable runner and temporary workspace
//! compliant with the gates.

use std::collections::HashMap;
use std::fs;
use std::net::{TcpListener, TcpStream};
use std::path::Path;

use tempfile::TempDir;

use crate::verify::{Output, Runner, Scope};

pub(crate) const TOOLCHAIN: &str = "nightly-2026-12-01";

/// Fake runner: records each call (`program args…`) and returns the output set for its
/// subcommand (first argument that does not start with `+`), otherwise a success with an
/// empty output.
#[derive(Default)]
pub(crate) struct FakeRunner {
    pub calls: Vec<String>,
    outputs: HashMap<&'static str, Output>,
    errors: HashMap<&'static str, String>,
}

impl FakeRunner {
    pub(crate) fn set_output(&mut self, subcommand: &'static str, success: bool, stdout: &str) {
        self.outputs.insert(
            subcommand,
            Output {
                success,
                stdout: stdout.to_string(),
            },
        );
    }

    /// Makes the launch of `subcommand` return `Err(message)`.
    pub(crate) fn set_error(&mut self, subcommand: &'static str, message: &str) {
        self.errors.insert(subcommand, message.to_string());
    }

    pub(crate) fn subcommands(&self) -> Vec<String> {
        self.calls
            .iter()
            .map(|call| {
                call.split(' ')
                    .skip(1)
                    .find(|arg| !arg.starts_with('+'))
                    .unwrap_or_default()
                    .to_string()
            })
            .collect()
    }
}

impl Runner for FakeRunner {
    fn run(&mut self, program: &str, args: &[String]) -> Result<Output, String> {
        self.calls.push(
            format!("{program} {}", args.join(" "))
                .trim_end()
                .to_string(),
        );
        let subcommand = args
            .iter()
            .find(|arg| !arg.starts_with('+'))
            .map(String::as_str)
            .unwrap_or_default();
        if let Some(message) = self.errors.get(subcommand) {
            return Err(message.clone());
        }
        Ok(self.outputs.get(subcommand).cloned().unwrap_or(Output {
            success: true,
            stdout: String::new(),
        }))
    }
}

/// Compliant temporary workspace: coverage toolchain, empty ledgers, mutation report
/// without gaps, sources of `d2r-app` that follow their layers; the fake runner returns a coverage summary without files.
pub(crate) struct Workspace {
    dir: TempDir,
    pub runner: FakeRunner,
}

impl Workspace {
    pub(crate) fn new() -> Workspace {
        let mut workspace = Workspace {
            dir: TempDir::new().unwrap(),
            runner: FakeRunner::default(),
        };
        workspace.write(
            "rust-toolchain-coverage.toml",
            &format!("# comment\n[toolchain]\nchannel = \"{TOOLCHAIN}\"\nprofile = \"minimal\"\n"),
        );
        workspace.write("quality/coverage-ledger.txt", "# coverage ledger\n");
        workspace.write("quality/mutants-survivors.txt", "# survivors\n");
        workspace.write(
            "crates/d2r-app/src/lib.rs",
            "pub mod scan;\npub mod time;\n",
        );
        workspace.write("crates/d2r-app/src/time.rs", "");
        workspace.write("crates/d2r-app/src/scan.rs", "use crate::time::Clock;\n");
        workspace.write("quality/app-layers.txt", "# layers\ntime | 0\nscan | 1\n");
        workspace.write("quality/app-layers-ledger.txt", "# layers ledger\n");
        workspace.write("target/mutants.out/outcomes.json", &mutation_report(&[]));
        workspace.set_coverage(&[]);
        workspace
    }

    pub(crate) fn root(&self) -> &Path {
        self.dir.path()
    }

    pub(crate) fn write(&self, relative: &str, content: &str) {
        let path = self.root().join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    pub(crate) fn remove(&self, relative: &str) {
        fs::remove_file(self.root().join(relative)).unwrap();
    }

    /// Coverage summary: `(relative path, lines, covered, branches, covered)`.
    pub(crate) fn set_coverage(&mut self, files: &[(&str, u64, u64, u64, u64)]) {
        let files: Vec<serde_json::Value> = files
            .iter()
            .map(
                |(relative, lines, covered_lines, branches, covered_branches)| {
                    serde_json::json!({
                        "filename": self.root().join(relative).to_string_lossy(),
                        "summary": {
                            "lines": { "count": lines, "covered": covered_lines },
                            "branches": { "count": branches, "covered": covered_branches }
                        }
                    })
                },
            )
            .collect();
        let json = serde_json::json!({ "data": [{ "files": files }] }).to_string();
        self.runner.set_output("llvm-cov", true, &json);
    }

    pub(crate) fn verify(&mut self) -> Vec<String> {
        let root = self.dir.path().to_path_buf();
        crate::verify::verify(&root, &mut self.runner, Scope::All)
    }

    pub(crate) fn verify_without_mutants(&mut self) -> Vec<String> {
        let root = self.dir.path().to_path_buf();
        crate::verify::verify(&root, &mut self.runner, Scope::WithoutMutants)
    }
}

/// cargo-mutants report: successful baseline then `(file, description, summary)`.
pub(crate) fn mutation_report(mutants: &[(&str, &str, &str)]) -> String {
    let mut issues = vec![serde_json::json!({ "scenario": "Baseline", "summary": "Success" })];
    for (file, description, summary) in mutants {
        issues.push(serde_json::json!({
            "scenario": { "Mutant": {
                "name": format!("{file}:10:5: {description}"),
                "file": file
            } },
            "summary": summary
        }));
    }
    serde_json::json!({ "outcomes": issues }).to_string()
}

/// A local port where nothing listens, kept so while the value lives: it is the local port
/// of an open connection, so the system neither hands it out to another listener (a released
/// port could be given to a test running in parallel, which would then answer) nor accepts a
/// connection on it.
pub(crate) struct ClosedPort {
    pub port: u16,
    _connection: (TcpStream, TcpStream),
}

impl ClosedPort {
    pub(crate) fn new() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (server, _) = listener.accept().unwrap();
        Self {
            port: client.local_addr().unwrap().port(),
            _connection: (client, server),
        }
    }

    /// `127.0.0.1:port`.
    pub(crate) fn authority(&self) -> String {
        format!("127.0.0.1:{}", self.port)
    }
}
