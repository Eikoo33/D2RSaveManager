//! Save reading errors. Each variant carries its data (number of bits, position…), so that
//! adapters can write the message in their own language. Their `Display` is an English text
//! for the logs.

use std::fmt::{self, Display, Formatter};

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Error while reading a save.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Error)]
pub enum ReadError {
    /// Reading more than 32 bits at once.
    #[error("cannot read {count} bits at once (32 at most)")]
    InvalidBitCount {
        /// Requested number of bits.
        count: u32,
    },
    /// Reading past the end of the data.
    #[error("unexpected end of data at bit {bit}")]
    EndOfFile {
        /// Position, in bits, of the refused read.
        bit: u64,
    },
    /// No Huffman code matches the bits read, or the code runs past the end of the data.
    #[error("invalid Huffman code")]
    InvalidHuffmanCode,
    /// Stat missing from the codec tables of the version being read.
    #[error("unknown stat {id}")]
    UnknownStat {
        /// Stat identifier.
        id: u32,
    },
    /// Item code missing from the codec tables of the version being read.
    #[error("unknown item code '{code}'")]
    UnknownItem {
        /// Item code, as it was looked up.
        code: String,
    },
    /// Item that could not be read: code read so far (empty if the code could not be read),
    /// read position at the time of the failure, and its cause (its `source()`).
    #[error("unreadable item '{code}' at bit {bit}")]
    UnreadableItem {
        /// Item code, without spaces.
        code: String,
        /// Position, in bits, at the time of the failure.
        bit: u64,
        /// Original error.
        #[source]
        cause: Box<ReadError>,
    },
    /// Item list without its `JM` marker (0x4D4A).
    #[error("item list marker JM (0x4d4a) expected, found 0x{found:x}")]
    ItemListExpected {
        /// The 16 bits read instead of the marker.
        found: u16,
    },
    /// Chronicle tab without its marker (bytes `c0 ed ea c0`).
    #[error("chronicle marker 0xc0eaedc0 expected, found 0x{found:08x}")]
    ChronicleExpected {
        /// The 32 bits read instead of the marker, little-endian.
        found: u32,
    },
    /// File without the save signature (0xAA55AA55).
    #[error("save signature 0xaa55aa55 expected, found 0x{found:08x}")]
    InvalidSignature {
        /// The 32 bits read instead of the signature.
        found: u32,
    },
    /// Save format version not supported (before 97).
    #[error("unsupported save version {version}")]
    UnsupportedVersion {
        /// Version read.
        version: u32,
    },
    /// Section of a character file not found: its marker is not where expected.
    #[error("{section} section not found")]
    MissingSection {
        /// The section.
        section: Section,
    },
}

/// Section of a character file (`.d2s`), found by its marker.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Section {
    /// Quests (`Woo!`).
    Quests,
    /// Waypoints (`WS`).
    Waypoints,
    /// NPCs (0x7701).
    Npcs,
    /// Stats (`gf`).
    Stats,
    /// Skills (`if`).
    Skills,
    /// Corpses (`JM`).
    Corpses,
    /// Mercenary (`jf`), in the expansion only.
    Mercenary,
}

/// English name of the section, for the logs.
impl Display for Section {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Quests => "quests",
            Self::Waypoints => "waypoints",
            Self::Npcs => "NPCs",
            Self::Stats => "stats",
            Self::Skills => "skills",
            Self::Corpses => "corpses",
            Self::Mercenary => "mercenary",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{ReadError, Section};
    use std::error::Error;

    use d2r_test_tag::tag;

    #[tag(unit)]
    #[test]
    fn every_error_has_an_english_text_for_the_logs() {
        let texts = [
            (
                ReadError::InvalidBitCount { count: 33 },
                "cannot read 33 bits at once (32 at most)",
            ),
            (
                ReadError::EndOfFile { bit: 7 },
                "unexpected end of data at bit 7",
            ),
            (ReadError::InvalidHuffmanCode, "invalid Huffman code"),
            (ReadError::UnknownStat { id: 512 }, "unknown stat 512"),
            (
                ReadError::UnknownItem {
                    code: "xyz".to_owned(),
                },
                "unknown item code 'xyz'",
            ),
            (
                ReadError::UnreadableItem {
                    code: "hp1".to_owned(),
                    bit: 96,
                    cause: Box::new(ReadError::EndOfFile { bit: 120 }),
                },
                "unreadable item 'hp1' at bit 96",
            ),
            (
                ReadError::ItemListExpected { found: 0x1234 },
                "item list marker JM (0x4d4a) expected, found 0x1234",
            ),
            (
                ReadError::ChronicleExpected { found: 0x0403_0201 },
                "chronicle marker 0xc0eaedc0 expected, found 0x04030201",
            ),
            (
                ReadError::InvalidSignature { found: 7 },
                "save signature 0xaa55aa55 expected, found 0x00000007",
            ),
            (
                ReadError::UnsupportedVersion { version: 96 },
                "unsupported save version 96",
            ),
            (
                ReadError::MissingSection {
                    section: Section::Npcs,
                },
                "NPCs section not found",
            ),
        ];
        for (error, text) in texts {
            assert_eq!(error.to_string(), text);
        }
    }

    #[tag(unit)]
    #[test]
    fn every_section_has_an_english_name() {
        let names = [
            (Section::Quests, "quests"),
            (Section::Waypoints, "waypoints"),
            (Section::Npcs, "NPCs"),
            (Section::Stats, "stats"),
            (Section::Skills, "skills"),
            (Section::Corpses, "corpses"),
            (Section::Mercenary, "mercenary"),
        ];
        for (section, name) in names {
            assert_eq!(section.to_string(), name);
        }
    }

    #[tag(unit)]
    #[test]
    fn an_unreadable_item_gives_its_cause_as_source() {
        let error = ReadError::UnreadableItem {
            code: "hp1".to_owned(),
            bit: 96,
            cause: Box::new(ReadError::UnknownStat { id: 510 }),
        };
        let source = error.source().expect("a source");
        assert_eq!(source.to_string(), "unknown stat 510");
        assert!(source.source().is_none());
    }

    #[tag(unit)]
    #[test]
    fn the_other_errors_have_no_source() {
        let errors = [
            ReadError::InvalidBitCount { count: 33 },
            ReadError::EndOfFile { bit: 7 },
            ReadError::InvalidHuffmanCode,
            ReadError::UnknownStat { id: 512 },
            ReadError::UnknownItem {
                code: "xyz".to_owned(),
            },
            ReadError::ItemListExpected { found: 0x1234 },
            ReadError::ChronicleExpected { found: 7 },
            ReadError::InvalidSignature { found: 7 },
            ReadError::UnsupportedVersion { version: 96 },
            ReadError::MissingSection {
                section: Section::Quests,
            },
        ];
        for error in errors {
            assert!(error.source().is_none(), "{error:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn every_error_is_written_in_json_with_its_data_and_read_back() {
        let errors = [
            ReadError::InvalidBitCount { count: 33 },
            ReadError::EndOfFile { bit: 7 },
            ReadError::InvalidHuffmanCode,
            ReadError::UnknownStat { id: 512 },
            ReadError::UnknownItem {
                code: "xyz".to_owned(),
            },
            ReadError::UnreadableItem {
                code: "hp1".to_owned(),
                bit: 96,
                cause: Box::new(ReadError::EndOfFile { bit: 120 }),
            },
            ReadError::ItemListExpected { found: 0x1234 },
            ReadError::ChronicleExpected { found: 7 },
            ReadError::InvalidSignature { found: 7 },
            ReadError::UnsupportedVersion { version: 96 },
        ]
        .into_iter()
        .chain(
            [
                Section::Quests,
                Section::Waypoints,
                Section::Npcs,
                Section::Stats,
                Section::Skills,
                Section::Corpses,
                Section::Mercenary,
            ]
            .map(|section| ReadError::MissingSection { section }),
        );
        for error in errors {
            let json = serde_json::to_string(&error).expect("written");
            assert_eq!(
                serde_json::from_str::<ReadError>(&json).expect("read"),
                error
            );
        }
        let json = serde_json::to_string(&ReadError::UnreadableItem {
            code: "hp1".to_owned(),
            bit: 96,
            cause: Box::new(ReadError::MissingSection {
                section: Section::Npcs,
            }),
        })
        .expect("written");
        assert_eq!(
            json,
            r#"{"UnreadableItem":{"code":"hp1","bit":96,"cause":{"MissingSection":{"section":"Npcs"}}}}"#
        );
    }
}
