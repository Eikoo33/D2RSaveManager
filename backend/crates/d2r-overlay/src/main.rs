//! Executable of the overlay shown above the game, without a console: it would open over the
//! game.

#![windows_subsystem = "windows"]

use std::process::ExitCode;

fn main() -> ExitCode {
    d2r_overlay::launch()
}
