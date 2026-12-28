//! Launching the `xtask` binary: without arguments, it prints the help and exits with code 2.

use std::process::Command;

use d2r_test_tag::tag;

#[tag(integration)]
#[test]
fn without_arguments_the_binary_prints_the_help_and_exits_with_code_2() {
    let output = Command::new(env!("CARGO_BIN_EXE_xtask")).output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("\nUsage: cargo xtask <COMMAND>\n"), "{text}");
    assert!(text.contains("\n  mutants-check  "), "{text}");
}
