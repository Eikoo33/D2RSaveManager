//! Assembly of the backend: configuration, adapters wired by constructor injection, timers
//! of the schedulers and HTTP server.

pub mod config;
#[cfg(test)]
mod http_client;
pub mod logging;
pub mod server;
pub mod services;
pub mod shared;
pub mod startup;
#[cfg(test)]
mod temp_dir;
pub mod timer;
