//! Inbound HTTP adapter: `/api/*` routes, parameters, serialization, translation of errors
//! into `{ code, message }` and the front end's static files.

// Dependency declared by the architecture (§ 2 of the plan), used in later steps.
use d2r_app as _;

// Validator of the API contract, for the tests (feature `contract`).
#[cfg(feature = "contract")]
pub mod contract;
