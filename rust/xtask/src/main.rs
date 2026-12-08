//! Development tasks: quality gates (cargo xtask verify).

use std::path::Path;
use std::process::ExitCode;

use xtask::cli::run;
use xtask::command::SystemCommand;

// The code is returned by `main` (and not through `std::process::exit`) so that the coverage
// of the binary, launched by the integration test, is recorded when it exits.
fn main() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    ExitCode::from(run(
        &std::env::args().skip(1).collect::<Vec<_>>(),
        root,
        &mut SystemCommand::new(root),
        &mut std::io::stdout(),
    ))
}
