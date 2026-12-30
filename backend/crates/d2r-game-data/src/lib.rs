//! Tables of the game, embedded in the binary: the texts of its files, and what the other
//! crates read in them. No input-output, and no link to any crate of the application.

pub mod codec_sources;
pub mod item_stat;
pub mod save_codec;
pub mod txt_table;
