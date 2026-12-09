//! Inbound HTTP adapter: `/api/*` routes, parameters, serialization, translation of errors
//! into `{ code, message }` and the front end's static files.

#[cfg(test)]
mod fakes;
mod params;
pub mod ports;
pub mod router;

// Validator of the API contract, for the tests (feature `contract`).
#[cfg(feature = "contract")]
pub mod contract;
