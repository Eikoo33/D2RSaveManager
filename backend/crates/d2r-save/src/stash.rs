//! Reading of the shared stashes (`.d2i`): a sequence of tabs, each with a 64-byte header.

use std::ops::Range;

use d2r_game_data::save_codec::CodecTables;

use crate::bit_reader::BitReader;
use crate::character::SIGNATURE;
use crate::chronicle::{Chronicle, read_chronicle};
use crate::error::ReadError;
use crate::item::{Item, ItemListSpan, read_item_list};

/// Size of a tab header, in bytes.
const HEADER_SIZE: usize = 64;

/// Position, from the start of a tab, of the size of the tab (16 bits, little-endian, header
/// included).
pub const TAB_SIZE_OFFSET: usize = 16;

/// Type of a stash tab, read from the byte at offset 20 of its header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabKind {
    /// Normal tab.
    Normal,
    /// Materials tab of Reign of the Warlock (stacked runes, gems and materials).
    Materials,
    /// Chronicle tab: no item list.
    Chronicle,
    /// Type the reader does not know, with its raw byte.
    Unknown(u8),
}

impl TabKind {
    /// Type of the raw header byte `byte`.
    pub fn from_byte(byte: u8) -> Self {
        match byte {
            0 => Self::Normal,
            1 => Self::Materials,
            2 => Self::Chronicle,
            _ => Self::Unknown(byte),
        }
    }

    /// Raw header byte of the type.
    pub fn byte(self) -> u8 {
        match self {
            Self::Normal => 0,
            Self::Materials => 1,
            Self::Chronicle => 2,
            Self::Unknown(byte) => byte,
        }
    }
}

/// Tab of a shared stash.
#[derive(Clone, Debug, PartialEq)]
pub struct StashTab {
    /// Position of the tab in the file, from 0.
    pub index: usize,
    /// Save format version of the tab, from its header.
    pub version: u32,
    /// Bytes of the whole tab, header included, in the file.
    pub byte_range: Range<usize>,
    /// Tab type.
    pub kind: TabKind,
    /// Gold of the tab.
    pub gold: u32,
    /// Items of the tab (none if its item list could not be read).
    pub items: Vec<Item>,
    /// Where the item list of the tab lies; none for a chronicle tab or if the list could
    /// not be read.
    pub item_list: Option<ItemListSpan>,
    /// Error that stopped the reading of the item list, or of the Chronicle.
    pub error: Option<ReadError>,
    /// Finds of a Chronicle tab; none for another tab or if the Chronicle could not be read.
    pub chronicle: Option<Chronicle>,
}

/// Reads the tabs of a `.d2i` file, until data that is not a tab. Never fails: an item
/// list that cannot be read goes into the error of its tab.
pub fn read_d2i(bytes: &[u8]) -> Vec<StashTab> {
    let mut reader = BitReader::new(bytes);
    let mut tabs = Vec::new();
    // The data from the start of the current tab. Moving to the next tab takes a sub-slice
    // rather than adding the size to an offset: a mutant of that addition would loop forever.
    let mut rest = bytes;
    // More than a header left, so its fields are read straight from the bytes: they are
    // all there, which a fallible read would leave as an unreachable error.
    while rest.len() > HEADER_SIZE {
        let u32_at =
            |at: usize| u32::from_le_bytes([rest[at], rest[at + 1], rest[at + 2], rest[at + 3]]);
        if u32_at(0) != SIGNATURE {
            break;
        }
        // then the format (4), the version (8), the gold (12), the size (16), the season
        // (18) and the type (20)
        let version = u32_at(8);
        let gold = u32_at(12);
        let size = usize::from(u16::from_le_bytes([rest[16], rest[17]]));
        let kind = TabKind::from_byte(rest[20]);
        if size == 0 {
            break;
        }
        let start = bytes.len() - rest.len();
        // a tab larger than the file stops at its end
        let end = size.min(rest.len());
        let (items, item_list, chronicle, error) = if kind == TabKind::Chronicle {
            // no `JM` item list in a chronicle tab, but its finds, within the tab
            let body = rest.get(HEADER_SIZE..end).unwrap_or_default();
            match read_chronicle(body, start + HEADER_SIZE) {
                Ok(chronicle) => (Vec::new(), None, Some(chronicle), None),
                Err(error) => (Vec::new(), None, None, Some(error)),
            }
        } else {
            // positions in the whole file, for the errors
            reader.set_byte_position(start + HEADER_SIZE);
            match read_item_list(&mut reader, version, CodecTables::for_version(version)) {
                Ok((items, span)) => (items, Some(span), None, None),
                Err(error) => (Vec::new(), None, None, Some(error)),
            }
        };
        tabs.push(StashTab {
            index: tabs.len(),
            version,
            byte_range: start..start + end,
            kind,
            gold,
            items,
            item_list,
            error,
            chronicle,
        });
        // past the end of the data: nothing left
        rest = rest.get(size..).unwrap_or_default();
    }
    tabs
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{HEADER_SIZE, StashTab, TabKind, read_d2i};
    use crate::bit_writer::BitWriter;
    use crate::chronicle::Chronicle;
    use crate::chronicle::tests::{self as chronicle, find};
    use crate::error::ReadError;
    use crate::item::tests::{
        LIST_HEADER_SIZE, RUNE_SIZE, expected_rune, list, rune, rune_list_span,
    };

    const SIGNATURE: u32 = 0xAA55_AA55;

    /// Tab: 64-byte header (signature, format, version, gold, size, season, type), then the
    /// content; `size` is the declared size of the whole tab.
    fn tab_of_size(
        signature: u32,
        gold: u32,
        kind: TabKind,
        content: &[u8],
        size: usize,
    ) -> Vec<u8> {
        let header = BitWriter::default()
            .write(u64::from(signature), 32)
            .write(2, 32)
            .write(105, 32)
            .write(u64::from(gold), 32)
            .write(size as u64, 16)
            .write(0, 16)
            .write(u64::from(kind.byte()), 8)
            .write_bytes(&[0; 64 - 21])
            .bytes;
        [header, content.to_vec()].concat()
    }

    /// Tab whose declared size is that of its header and content.
    fn tab(kind: TabKind, gold: u32, content: &[u8]) -> Vec<u8> {
        tab_of_size(SIGNATURE, gold, kind, content, 64 + content.len())
    }

    #[tag(unit)]
    #[test]
    fn the_type_of_a_tab_comes_from_its_header_byte() {
        assert_eq!(TabKind::from_byte(0), TabKind::Normal);
        assert_eq!(TabKind::from_byte(1), TabKind::Materials);
        assert_eq!(TabKind::from_byte(2), TabKind::Chronicle);
        assert_eq!(TabKind::from_byte(3), TabKind::Unknown(3));
        assert_eq!(TabKind::from_byte(255), TabKind::Unknown(255));
    }

    #[tag(unit)]
    #[test]
    fn a_tab_type_gives_back_its_header_byte() {
        for byte in [0, 1, 2, 3, 255] {
            assert_eq!(TabKind::from_byte(byte).byte(), byte);
        }
    }

    #[tag(unit)]
    #[test]
    fn reads_the_items_of_a_normal_tab() {
        let stash = tab(TabKind::Normal, 1234, &list(&[rune(105, 3)]));
        assert_eq!(
            read_d2i(&stash),
            vec![StashTab {
                index: 0,
                version: 105,
                byte_range: 0..stash.len(),
                kind: TabKind::Normal,
                gold: 1234,
                items: vec![expected_rune(3, HEADER_SIZE + LIST_HEADER_SIZE)],
                item_list: Some(rune_list_span(HEADER_SIZE + 2, 1)),
                error: None,
                chronicle: None,
            }]
        );
    }

    #[tag(unit)]
    #[test]
    fn reads_the_finds_of_a_chronicle_tab() {
        // a chronicle tab has no `JM` item list; its 64-byte trailer is ignored
        let content = [
            chronicle::header(1, 0, 1),
            chronicle::record(find(3, 4, 5)),
            chronicle::record(find(6, 0, 7)),
            vec![0xFF; 64],
        ]
        .concat();
        let stash = tab(TabKind::Chronicle, 0, &content);
        assert_eq!(
            read_d2i(&stash),
            vec![StashTab {
                index: 0,
                version: 105,
                byte_range: 0..stash.len(),
                kind: TabKind::Chronicle,
                gold: 0,
                items: Vec::new(),
                item_list: None,
                error: None,
                chronicle: Some(Chronicle {
                    set_items: vec![find(3, 4, 5)],
                    uniques: Vec::new(),
                    runewords: vec![find(6, 0, 7)],
                }),
            }]
        );
    }

    #[tag(unit)]
    #[test]
    fn keeps_the_error_of_an_unreadable_chronicle_and_goes_on() {
        // the first chronicle announces a find that its tab does not hold, even though the
        // next tab follows: its error is at the end of its tab
        let first = tab(TabKind::Chronicle, 0, &chronicle::header(1, 0, 0));
        let stash = [first.clone(), empty_tab(2)].concat();
        let tabs = read_d2i(&stash);
        assert_eq!(
            (&tabs[0].error, &tabs[0].chronicle),
            (
                &Some(ReadError::EndOfFile {
                    bit: (first.len() as u64) * 8
                }),
                &None
            )
        );
        assert_eq!(tabs[1].gold, 2);
        // a chronicle tab that declares less than its header holds no chronicle at all
        let content = chronicle::header(0, 0, 0);
        let stash = tab_of_size(SIGNATURE, 0, TabKind::Chronicle, &content, 10);
        assert_eq!(
            read_d2i(&stash)[0].error,
            Some(ReadError::EndOfFile { bit: 64 * 8 })
        );
        // a tab of another type has no chronicle, even with its bytes
        let normal = tab(TabKind::Normal, 0, &chronicle::header(0, 0, 0));
        assert_eq!(read_d2i(&normal)[0].chronicle, None);
    }

    #[tag(unit)]
    #[test]
    fn reads_the_tabs_in_order_using_their_declared_size() {
        // the first tab declares 10 more bytes than its item list: they are skipped
        let first = [list(&[rune(105, 2)]), vec![0xEE; 10]].concat();
        // start of the second tab
        let second_tab = HEADER_SIZE + first.len();
        let stash = [
            tab(TabKind::Normal, 5, &first),
            tab(TabKind::Materials, 6, &list(&[rune(105, 0), rune(105, 1)])),
        ]
        .concat();
        assert_eq!(
            read_d2i(&stash),
            vec![
                StashTab {
                    index: 0,
                    version: 105,
                    byte_range: 0..second_tab,
                    kind: TabKind::Normal,
                    gold: 5,
                    items: vec![expected_rune(2, HEADER_SIZE + LIST_HEADER_SIZE)],
                    item_list: Some(rune_list_span(HEADER_SIZE + 2, 1)),
                    error: None,
                    chronicle: None,
                },
                StashTab {
                    index: 1,
                    version: 105,
                    byte_range: second_tab..stash.len(),
                    kind: TabKind::Materials,
                    gold: 6,
                    items: vec![
                        expected_rune(0, second_tab + HEADER_SIZE + LIST_HEADER_SIZE),
                        expected_rune(1, second_tab + HEADER_SIZE + LIST_HEADER_SIZE + RUNE_SIZE)
                    ],
                    item_list: Some(rune_list_span(second_tab + HEADER_SIZE + 2, 2)),
                    error: None,
                    chronicle: None,
                },
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn keeps_the_error_of_an_unreadable_tab_and_goes_on() {
        // the whole item list of the tab is lost, even the rune read before the error
        let unknown = BitWriter::default()
            .write(0x0020_0010, 32)
            .write(0, 3 + 3 + 4 + 4 + 4 + 3)
            .write_code("zzz ")
            .bytes;
        let unreadable = list(&[rune(105, 0), unknown]);
        // start of the second tab
        let second_tab = HEADER_SIZE + unreadable.len();
        let stash = [
            tab(TabKind::Normal, 0, &unreadable),
            tab(TabKind::Normal, 9, &list(&[rune(105, 4)])),
        ]
        .concat();
        assert_eq!(
            read_d2i(&stash),
            vec![
                StashTab {
                    index: 0,
                    version: 105,
                    byte_range: 0..second_tab,
                    kind: TabKind::Normal,
                    gold: 0,
                    items: Vec::new(),
                    item_list: None,
                    error: Some(ReadError::UnreadableItem {
                        code: "zzz".to_owned(),
                        // 64 bytes of header, 32 bits of list header, the rune, the flags
                        // and the 21 bits of position, the code
                        bit: 703,
                        cause: Box::new(ReadError::UnknownItem {
                            code: "zzz".to_owned()
                        }),
                    }),
                    chronicle: None,
                },
                StashTab {
                    index: 1,
                    version: 105,
                    byte_range: second_tab..stash.len(),
                    kind: TabKind::Normal,
                    gold: 9,
                    items: vec![expected_rune(
                        4,
                        second_tab + HEADER_SIZE + LIST_HEADER_SIZE
                    )],
                    item_list: Some(rune_list_span(second_tab + HEADER_SIZE + 2, 1)),
                    error: None,
                    chronicle: None,
                }
            ]
        );
    }

    /// Normal tab without items, with its gold.
    fn empty_tab(gold: u32) -> Vec<u8> {
        tab(TabKind::Normal, gold, &list(&[]))
    }

    /// The only tab read: a normal tab without items, with its gold, at the start of the
    /// file.
    fn only(gold: u32) -> Vec<StashTab> {
        vec![StashTab {
            index: 0,
            version: 105,
            byte_range: 0..HEADER_SIZE + LIST_HEADER_SIZE,
            kind: TabKind::Normal,
            gold,
            items: Vec::new(),
            item_list: Some(rune_list_span(HEADER_SIZE + 2, 0)),
            error: None,
            chronicle: None,
        }]
    }

    #[tag(unit)]
    #[test]
    fn stops_at_data_that_is_not_a_tab() {
        let content = list(&[]);
        let stash = [
            empty_tab(1),
            tab_of_size(
                0x1234_5678,
                2,
                TabKind::Normal,
                &content,
                64 + content.len(),
            ),
        ]
        .concat();
        assert_eq!(read_d2i(&stash), only(1));
    }

    #[tag(unit)]
    #[test]
    fn stops_at_a_tab_of_size_zero() {
        let content = list(&[]);
        let stash = [
            empty_tab(1),
            tab_of_size(SIGNATURE, 2, TabKind::Normal, &content, 0),
            empty_tab(3),
        ]
        .concat();
        assert_eq!(read_d2i(&stash), only(1));
    }

    #[tag(unit)]
    #[test]
    fn a_tab_needs_more_than_its_header() {
        assert_eq!(read_d2i(&[]), Vec::new());
        // only 64 bytes left: a header alone is not a tab
        let stash = [empty_tab(1), tab(TabKind::Normal, 2, &[])].concat();
        assert_eq!(read_d2i(&stash), only(1));
        // 65 bytes: the tab is read; the `JM` marker of its list (16 bits) runs past the end,
        // at a position in the whole file (68 bytes of the first tab, 64 of the header)
        let stash = [empty_tab(1), tab(TabKind::Normal, 4, b"J")].concat();
        let tabs = read_d2i(&stash);
        assert_eq!(tabs.len(), 2);
        assert_eq!(
            tabs[1],
            StashTab {
                index: 1,
                version: 105,
                byte_range: 68..stash.len(),
                kind: TabKind::Normal,
                gold: 4,
                items: Vec::new(),
                item_list: None,
                error: Some(ReadError::EndOfFile { bit: (68 + 64) * 8 }),
                chronicle: None,
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn a_tab_larger_than_the_file_is_the_last_one() {
        // its range stops at the end of the file
        let stash = tab_of_size(SIGNATURE, 1, TabKind::Normal, &list(&[]), 1000);
        assert_eq!(read_d2i(&stash), only(1));
    }

    #[tag(unit)]
    #[test]
    fn each_tab_keeps_the_version_of_its_header() {
        let mut stash = [empty_tab(1), empty_tab(2)].concat();
        // version 99 in the header of the first tab
        stash[8] = 99;
        let versions: Vec<_> = read_d2i(&stash).iter().map(|tab| tab.version).collect();
        assert_eq!(versions, [99, 105]);
    }
}
