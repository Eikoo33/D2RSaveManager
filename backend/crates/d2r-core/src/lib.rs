//! Pure domain, without input-output: item description, search index and syntax, facets,
//! grouping, free space and naming rules (mules, Windows folders). The game tables live in
//! `d2r-game-data`, and the binary reading of the saves in `d2r-save`.

pub mod collection_catalogue;
pub mod describe;
pub mod game_mode;
pub mod known_items;
pub mod language;
pub mod mercenary_identity;
pub mod move_buffer;
pub mod placement;
pub mod quest_status;
pub mod rune_upgrades;
pub mod save_files;
pub mod scan_labels;
pub mod search;
pub mod spare_copies;
pub mod statistics;
pub mod text;
pub mod translations;
