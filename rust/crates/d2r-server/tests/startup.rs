//! Startup of the `d2r-server` executable.

use std::process::Command;

#[test]
fn server_exits_successfully() {
    let status = Command::new(env!("CARGO_BIN_EXE_d2r-server"))
        .status()
        .expect("launching d2r-server");
    assert!(status.success(), "exit status: {status}");
}
