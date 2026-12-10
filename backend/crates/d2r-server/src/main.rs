//! Backend executable: reads the configuration, wires the adapters (constructor
//! injection), starts the schedulers, the HTTP server and the icon of the notification area,
//! until Ctrl+C, Ctrl+Break, the console, the session or the system closing, or Quit in the
//! menu of the icon, or `--quit`. Launched again on the same data folder, it opens the
//! interface of the running one in the browser; launched with `--quit`, it stops the running
//! one. With `--open`, it opens its interface in the browser once it listens.

use std::process::ExitCode;

fn main() -> ExitCode {
    d2r_server::startup::launch()
}
