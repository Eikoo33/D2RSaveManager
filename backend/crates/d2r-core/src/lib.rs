//! Pure domain, without input-output: embedded game tables, item description, search index
//! and syntax, facets, grouping, free space and naming rules (mules, Windows folders). Binary
//! reading of the saves lives in `d2r-save`.

pub mod affixes;
pub mod chronicle_sources;
pub mod codec_tables;
pub mod collection_catalogue;
pub mod describe;
pub mod elements;
pub mod experience;
pub mod game_kind;
pub mod game_mode;
pub mod gems;
pub mod known_items;
pub mod language;
pub mod mercenaries;
pub mod mercenary_identity;
pub mod missiles;
pub mod move_buffer;
mod per_kind;
pub mod placement;
pub mod properties;
pub mod quest_names;
pub mod quest_status;
pub mod rune_upgrades;
pub mod runewords;
pub mod save_files;
pub mod scan_labels;
pub mod search;
pub mod skill_buttons;
pub mod skill_description;
pub mod skill_effects;
pub mod skill_formulas;
pub mod skill_screen;
pub mod skill_use;
pub mod skills_and_classes;
pub mod spare_copies;
pub mod states;
pub mod statistics;
pub mod string_table;
pub mod text;
pub mod translations;
pub mod uniques_and_sets;
