//! Assembly of the backend: configuration, adapters wired by constructor injection, timers
//! of the schedulers and HTTP server.

pub mod browser;
pub mod config;
#[cfg(test)]
mod http_client;
pub mod logging;
pub mod notification_area;
pub mod quit;
pub mod server;
pub mod services;
pub mod shared;
pub mod single_instance;
pub mod startup;
pub mod stop_signal;
#[cfg(test)]
mod temp_dir;
pub mod timer;
pub mod tray;
pub mod tray_loop;
