//! Backend executable: reads the configuration, wires the adapters (constructor
//! injection), starts the schedulers and the HTTP server.

// Dependencies declared by the architecture (§ 2 of the plan), wired in later steps.
use d2r_app as _;
use d2r_core as _;
use d2r_http as _;
use d2r_infra as _;

fn main() {}
