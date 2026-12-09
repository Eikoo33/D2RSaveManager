//! Launching the `xtask` binary: without arguments, it prints the usage and exits with code 2.

use std::process::Command;

#[test]
fn without_arguments_the_binary_prints_the_usage_and_exits_with_code_2() {
    let output = Command::new(env!("CARGO_BIN_EXE_xtask")).output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text, format!("{}\n", xtask::cli::USAGE));
    assert!(text.contains("cargo xtask mutants --shard k/n"), "{text}");
}
