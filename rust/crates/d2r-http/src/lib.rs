//! Inbound HTTP adapter: `/api/*` routes, parameters, serialization, translation of errors
//! into `{ code, message }` and the front end's static files.

mod api_error;
#[cfg(test)]
mod fakes;
mod json_time;
mod params;
pub mod ports;
pub mod router;
mod views;

// Validator of the API contract, for the tests (feature `contract`).
#[cfg(feature = "contract")]
pub mod contract;
