//! Backend executable: reads the configuration, wires the adapters (constructor
//! injection), starts the schedulers and the HTTP server, until Ctrl+C, Ctrl+Break or the
//! console, the session or the system closing. Launched again on the same data folder, it
//! opens the interface of the running one in the browser.

use std::process::ExitCode;
use std::sync::Arc;

use d2r_infra::game_probe::ProcessProbe;
use d2r_server::browser;
use d2r_server::logging::install_globally;
use d2r_server::startup::run;
use d2r_server::stop_signal::until_console_stops;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    run(
        &args,
        &|name| std::env::var(name).ok(),
        Arc::new(ProcessProbe::d2r()),
        install_globally,
        &browser::DEFAULT,
        until_console_stops,
    )
}
