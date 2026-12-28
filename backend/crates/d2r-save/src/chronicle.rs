//! Reading of the Chronicle tab of a shared stash (`.d2i`, Reign of the Warlock): the set
//! items, uniques and runewords found by the account, with where and when each was found.

use crate::error::ReadError;

/// Magic of the Chronicle header (bytes `c0 ed ea c0`), read little-endian.
const MAGIC: u32 = 0xC0EA_EDC0;

/// Size of the Chronicle header, in bytes: magic, version, the three counts, zeros.
const HEADER_SIZE: usize = 20;

/// Size of the record of a find, in bytes: identifier, source, date.
const RECORD_SIZE: usize = 10;

/// One find of the Chronicle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChronicleFind {
    /// Identifier of the item: column `*ID` of `setitems.txt` for a set item, column `*ID`
    /// of `uniqueitems.txt` for a unique, identifier of the name string for a runeword (the
    /// one a save holds for a runeword).
    pub id: u32,
    /// Identifier of the game string naming what dropped the item (monster or object); 0
    /// for a runeword.
    pub source: u16,
    /// Date of the find, in minutes since 1970-01-01 00:00 UTC.
    pub minutes: u32,
}

/// Finds of a Chronicle tab, in the order of the file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Chronicle {
    /// Set items found.
    pub set_items: Vec<ChronicleFind>,
    /// Uniques found.
    pub uniques: Vec<ChronicleFind>,
    /// Runewords made.
    pub runewords: Vec<ChronicleFind>,
}

/// Reads the body of a Chronicle tab (the bytes after its 64-byte tab header, up to the end
/// of the tab); `offset` is the position of the body in the file, for the errors.
///
/// The version of the header is not checked. The bytes after the finds (a 64-byte trailer
/// in the saves of the game, of unknown meaning) are ignored.
///
/// # Errors
///
/// [`ReadError::EndOfFile`] at the start of the header or of the first find that does not
/// fit in `body`, [`ReadError::ChronicleExpected`] if the header does not start with the
/// Chronicle magic.
pub fn read_chronicle(body: &[u8], offset: usize) -> Result<Chronicle, ReadError> {
    // the part of `body` starting at `at`, of `size` bytes
    let take = |at: usize, size: usize| {
        body.get(at..at + size).ok_or(ReadError::EndOfFile {
            bit: (offset + at) as u64 * 8,
        })
    };
    let header = take(0, HEADER_SIZE)?;
    let u16_at = |at: usize| usize::from(u16::from_le_bytes([header[at], header[at + 1]]));
    let magic = u32::from_le_bytes([header[0], header[1], header[2], header[3]]);
    if magic != MAGIC {
        return Err(ReadError::ChronicleExpected { found: magic });
    }
    // then the version (4) and the counts of the three blocks (6, 8, 10)
    let mut at = HEADER_SIZE;
    let mut block = |count: usize| {
        (0..count)
            .map(|_| {
                let record = take(at, RECORD_SIZE)?;
                at += RECORD_SIZE;
                Ok(ChronicleFind {
                    id: u32::from_le_bytes([record[0], record[1], record[2], record[3]]),
                    source: u16::from_le_bytes([record[4], record[5]]),
                    minutes: u32::from_le_bytes([record[6], record[7], record[8], record[9]]),
                })
            })
            .collect::<Result<Vec<_>, ReadError>>()
    };
    Ok(Chronicle {
        set_items: block(u16_at(6))?,
        uniques: block(u16_at(8))?,
        runewords: block(u16_at(10))?,
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use d2r_test_tag::tag;

    use super::{Chronicle, ChronicleFind, read_chronicle};
    use crate::error::ReadError;

    /// Chronicle header: magic, version 1, the three counts, then 8 bytes of zeros.
    pub(crate) fn header(set_items: u16, uniques: u16, runewords: u16) -> Vec<u8> {
        [
            &[0xC0, 0xED, 0xEA, 0xC0, 1, 0][..],
            &set_items.to_le_bytes(),
            &uniques.to_le_bytes(),
            &runewords.to_le_bytes(),
            &[0; 8],
        ]
        .concat()
    }

    /// 10-byte record of a find.
    pub(crate) fn record(find: ChronicleFind) -> Vec<u8> {
        [
            &find.id.to_le_bytes()[..],
            &find.source.to_le_bytes(),
            &find.minutes.to_le_bytes(),
        ]
        .concat()
    }

    pub(crate) fn find(id: u32, source: u16, minutes: u32) -> ChronicleFind {
        ChronicleFind {
            id,
            source,
            minutes,
        }
    }

    #[tag(unit)]
    #[test]
    fn reads_an_empty_chronicle() {
        assert_eq!(
            read_chronicle(&header(0, 0, 0), 0),
            Ok(Chronicle::default())
        );
    }

    #[tag(unit)]
    #[test]
    fn reads_the_finds_of_the_three_blocks_in_order() {
        let finds = [
            find(1, 2, 3),
            find(0x0102_0304, 0xA0B0, 0xFFEE_DDCC),
            find(70, 2974, 29_527_545),
            find(20_614, 0, 29_916_832),
            find(20_578, 0, 29_514_963),
        ];
        let body = [
            header(2, 1, 2),
            finds.iter().flat_map(|&find| record(find)).collect(),
        ]
        .concat();
        assert_eq!(
            read_chronicle(&body, 0),
            Ok(Chronicle {
                set_items: finds[..2].to_vec(),
                uniques: finds[2..3].to_vec(),
                runewords: finds[3..].to_vec(),
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn ignores_the_trailer_after_the_finds() {
        let finds = [find(5, 6, 7)];
        let body = [header(0, 1, 0), record(finds[0]), vec![0xFF; 64]].concat();
        assert_eq!(
            read_chronicle(&body, 0),
            Ok(Chronicle {
                uniques: finds.to_vec(),
                ..Chronicle::default()
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn refuses_a_body_without_the_chronicle_magic() {
        let mut body = header(0, 0, 0);
        body[..4].copy_from_slice(&[1, 2, 3, 4]);
        assert_eq!(
            read_chronicle(&body, 0),
            Err(ReadError::ChronicleExpected { found: 0x0403_0201 })
        );
    }

    #[tag(unit)]
    #[test]
    fn a_truncated_header_is_an_end_of_data_at_its_start() {
        // positions in bits, from the start of the file: the body starts at byte 100
        let header = header(0, 0, 0);
        for body in [&header[..19], &[]] {
            assert_eq!(
                read_chronicle(body, 100),
                Err(ReadError::EndOfFile { bit: 800 })
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_find_missing_in_any_block_is_an_end_of_data_after_the_header() {
        for counts in [(1, 0, 0), (0, 1, 0), (0, 0, 1)] {
            assert_eq!(
                read_chronicle(&header(counts.0, counts.1, counts.2), 100),
                Err(ReadError::EndOfFile {
                    bit: (100 + 20) * 8
                }),
                "{counts:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn counts_larger_than_the_data_are_an_end_of_data_at_the_first_missing_find() {
        // one find of each block announced, two and a half written
        let body = [
            header(1, 1, 1),
            record(find(1, 1, 1)),
            record(find(2, 2, 2)),
            vec![0; 9],
        ]
        .concat();
        assert_eq!(
            read_chronicle(&body, 100),
            Err(ReadError::EndOfFile {
                bit: (100 + 20 + 2 * 10) * 8
            })
        );
    }
}
