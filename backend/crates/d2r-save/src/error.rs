//! Save reading errors. Each variant carries its data (number of bits, position…), so that
//! adapters can write the message in their own language.

use serde::{Deserialize, Serialize};

/// Error while reading a save.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ReadError {
    /// Reading more than 32 bits at once.
    InvalidBitCount {
        /// Requested number of bits.
        count: u32,
    },
    /// Reading past the end of the data.
    EndOfFile {
        /// Position, in bits, of the refused read.
        bit: u64,
    },
    /// No Huffman code matches the bits read, or the code runs past the end of the data.
    InvalidHuffmanCode,
    /// Stat missing from the codec tables of the version being read.
    UnknownStat {
        /// Stat identifier.
        id: u32,
    },
    /// Item code missing from the codec tables of the version being read.
    UnknownItem {
        /// Item code, as it was looked up.
        code: String,
    },
    /// Item that could not be read: code read so far (empty if the code could not be read),
    /// read position at the time of the failure, and its cause.
    UnreadableItem {
        /// Item code, without spaces.
        code: String,
        /// Position, in bits, at the time of the failure.
        bit: u64,
        /// Original error.
        cause: Box<ReadError>,
    },
    /// Item list without its `JM` marker (0x4D4A).
    ItemListExpected {
        /// The 16 bits read instead of the marker.
        found: u16,
    },
    /// File without the save signature (0xAA55AA55).
    InvalidSignature {
        /// The 32 bits read instead of the signature.
        found: u32,
    },
    /// Save format version not supported (before 97).
    UnsupportedVersion {
        /// Version read.
        version: u32,
    },
    /// Section of a character file not found: its marker is not where expected.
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

#[cfg(test)]
mod tests {
    use super::{ReadError, Section};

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
