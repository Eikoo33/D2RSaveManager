//! Backend executable launched at logon: the same backend as `d2r-server`, without a console.

#![windows_subsystem = "windows"]

use std::process::ExitCode;

fn main() -> ExitCode {
    d2r_server::startup::launch()
}
