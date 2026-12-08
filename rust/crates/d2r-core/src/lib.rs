//! Pure domain, without input-output: embedded game tables, item description, search index
//! and syntax, facets, grouping, free space and naming rules (mules, Windows folders). Binary
//! reading of the saves lives in `d2r-save`.

// Dependency declared by the architecture (§ 2 of the plan), used in later steps.
use d2r_save as _;

pub mod language;
pub mod string_table;
