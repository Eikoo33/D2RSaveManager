//! Outbound adapters, implementing the ports of `d2r-app`: file system (atomic move,
//! temporary file then rename), database, disk cache, `git` process, `D2R.exe` detection,
//! system clock and `settings.json`.

// Dependency declared by the architecture (§ 2 of the plan), used in later steps.
use d2r_app as _;
