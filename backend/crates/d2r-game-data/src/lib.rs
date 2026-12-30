//! Tables and texts of the game, embedded in the binary: its files, and what the other crates
//! read in them, with the languages and the kinds of game. No input-output, and no link to any
//! crate of the application.

pub mod affixes;
pub mod chronicle_sources;
pub mod codec_sources;
pub mod codec_tables;
pub mod elements;
pub mod experience;
pub mod game_kind;
pub mod gems;
pub mod item_stat;
pub mod language;
pub mod mercenaries;
pub mod missiles;
mod per_kind;
pub mod properties;
pub mod quest_names;
pub mod runewords;
pub mod save_codec;
pub mod skill_buttons;
pub mod skill_description;
pub mod skill_effects;
pub mod skill_formulas;
pub mod skill_screen;
pub mod skill_use;
pub mod skills_and_classes;
pub mod states;
pub mod string_table;
pub mod txt_table;
pub mod uniques_and_sets;
