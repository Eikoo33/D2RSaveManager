//! Use cases (scan, list, search, archive, back up, configure) and the ports (traits) they
//! need: `SaveStore`, `ScanRepository`, `ParseCacheStore`, `GameProcess`, `Clock`,
//! `GitClient`, `SettingsStore`, `BackupTarget`. Also holds the API DTOs and the typed
//! business errors.

// Dependency declared by the architecture (§ 2 of the plan), used in later steps.
use d2r_core as _;
