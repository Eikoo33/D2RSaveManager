//! Library for the Diablo II: Resurrected save format, without input-output (it takes and
//! returns bytes, not files): `BitReader`, Huffman, reading of `.d2s` v97 to v105 and of
//! `.d2i` (materials tab included), and the codec tables needed for reading. Writing is
//! designed but not implemented.

#![warn(clippy::cast_possible_truncation)]

pub mod bit_reader;
#[cfg(test)]
mod bit_writer;
pub mod character;
pub mod codec_tables;
pub mod error;
pub mod huffman;
pub mod item;
pub mod stash;
pub mod txt_table;
