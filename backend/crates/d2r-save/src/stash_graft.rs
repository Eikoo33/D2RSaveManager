//! Graft of items into a tab of a shared stash (`.d2i`) and removal from it, on the bytes:
//! an item (its bytes, socketed items included) is cut out of the item list of a tab or
//! inserted at its end, the count of the list and the size of the tab are corrected. The
//! item itself is never re-encoded.
//!
//! A `.d2i` has neither a size of the whole file nor a checksum: each tab has its own
//! 64-byte header, whose size of the tab (16 bits, header included) is at
//! [`TAB_SIZE_OFFSET`](crate::stash::TAB_SIZE_OFFSET). Only the normal tabs give or receive
//! items: the materials tab holds stacks, the chronicle tab has no item list.

use std::ops::Range;

use thiserror::Error;

use crate::graft::{cut, is_item_of, read_u16, spliced, write_u16};
use crate::item::{Item, ItemListSpan};
use crate::item_position::{MoveError, Placement, StoragePage, place_item, read_one_item};
use crate::stash::{TAB_SIZE_OFFSET, TabKind, read_d2i};

/// Refusal to change the items of a shared stash.
#[derive(Clone, Debug, PartialEq, Error)]
pub enum StashGraftError {
    /// The file has no tab of this index.
    #[error("no tab {0} in the shared stash")]
    NoTab(usize),
    /// The tab is not a normal tab (materials, chronicle or unknown type).
    #[error("tab {tab} is not a normal tab ({kind:?})")]
    NotANormalTab {
        /// Index of the tab.
        tab: usize,
        /// Type of the tab.
        kind: TabKind,
    },
    /// The item list of the tab could not be read.
    #[error("tab {0} has no readable item list")]
    NoList(usize),
    /// The size declared in the header of the tab is not the length of its bytes.
    #[error("tab {tab} declares {declared} bytes and has {actual}")]
    SizeMismatch {
        /// Index of the tab.
        tab: usize,
        /// Size in the header.
        declared: usize,
        /// Length of the bytes of the tab.
        actual: usize,
    },
    /// The item list of the tab runs past the end of the tab.
    #[error("the item list of tab {0} runs past its end")]
    ListOverflow(usize),
    /// The range is not that of an item of the first level of the tab.
    #[error("bytes {range:?} are not an item of tab {tab}")]
    NotAnItem {
        /// Index of the tab.
        tab: usize,
        /// The refused range.
        range: Range<usize>,
    },
    /// The new size of the tab does not fit in its 16 bits.
    #[error("tab {tab} would be {size} bytes long")]
    TabTooLarge {
        /// Index of the tab.
        tab: usize,
        /// The refused size.
        size: usize,
    },
    /// The item comes from a file of another version than the tab.
    #[error("item of version {item}, tab of version {file}")]
    VersionMismatch {
        /// Version of the file the item comes from.
        item: u32,
        /// Version of the tab.
        file: u32,
    },
    /// The new position is refused.
    #[error("{0}")]
    Placement(MoveError),
    /// The inserted bytes are not exactly one item (and its socketed items).
    #[error("the inserted bytes are not one item: {0}")]
    NotOneItem(MoveError),
}

/// The shared stash without the item of tab `tab` whose bytes are `item` (its socketed
/// items included).
pub fn remove_item(d2i: &[u8], tab: usize, item: Range<usize>) -> Result<Vec<u8>, StashGraftError> {
    let source = read_tab(d2i, tab)?;
    find_item(&source, &item)?;
    let mut removed = cut(d2i, &item, source.span.count_offset);
    let size = source.range.len() - item.len();
    write_u16(
        &mut removed,
        source.range.start + TAB_SIZE_OFFSET,
        u16::try_from(size).expect("a tab only shrinks"),
    );
    Ok(removed)
}

/// The shared stash with the item `item` (its bytes, socketed items included, read from a
/// file of `version`) added at the end of the item list of tab `tab`.
pub fn insert_item(
    d2i: &[u8],
    tab: usize,
    item: &[u8],
    version: u32,
) -> Result<Vec<u8>, StashGraftError> {
    let destination = read_tab(d2i, tab)?;
    if version != destination.version {
        return Err(StashGraftError::VersionMismatch {
            item: version,
            file: destination.version,
        });
    }
    read_one_item(item, version).map_err(StashGraftError::NotOneItem)?;
    let size = destination.range.len() + item.len();
    let size = u16::try_from(size).map_err(|_| StashGraftError::TabTooLarge { tab, size })?;
    // the size of the tab holds fewer items than the count can tell
    let count = read_u16(d2i, destination.span.count_offset) + 1;
    let mut inserted = spliced(d2i, &destination.span, item, count);
    write_u16(
        &mut inserted,
        destination.range.start + TAB_SIZE_OFFSET,
        size,
    );
    Ok(inserted)
}

/// The shared stash with the item of tab `from` whose bytes are `item` moved to column `x`
/// and row `y` of tab `to`: in place if `to` is `from`, otherwise cut out of `from` and
/// added at the end of `to`.
pub fn move_item(
    d2i: &[u8],
    from: usize,
    item: Range<usize>,
    to: usize,
    x: u8,
    y: u8,
) -> Result<Vec<u8>, StashGraftError> {
    let source = read_tab(d2i, from)?;
    find_item(&source, &item)?;
    let placement = Placement::Stored {
        page: StoragePage::Stash,
        x,
        y,
    };
    let placed = place_item(&d2i[item.clone()], source.version, placement)
        .map_err(StashGraftError::Placement)?;
    if to == from {
        let mut moved = d2i.to_vec();
        moved[item].copy_from_slice(&placed);
        return Ok(moved);
    }
    let removed = remove_item(d2i, from, item)?;
    insert_item(&removed, to, &placed, source.version)
}

/// What a graft needs of a tab that can give or receive items.
struct GraftTab {
    /// Index of the tab.
    index: usize,
    /// Bytes of the whole tab, header included.
    range: Range<usize>,
    /// Version of the tab.
    version: u32,
    /// Items of the first level.
    items: Vec<Item>,
    /// Where its item list lies.
    span: ItemListSpan,
}

/// Tab `tab` of the shared stash; refused if it does not exist, is not a normal tab, has no
/// readable item list, declares another size than its length or ends before its list.
fn read_tab(d2i: &[u8], tab: usize) -> Result<GraftTab, StashGraftError> {
    let read = read_d2i(d2i)
        .into_iter()
        .nth(tab)
        .ok_or(StashGraftError::NoTab(tab))?;
    if read.kind != TabKind::Normal {
        return Err(StashGraftError::NotANormalTab {
            tab,
            kind: read.kind,
        });
    }
    let span = read.item_list.ok_or(StashGraftError::NoList(tab))?;
    let range = read.byte_range;
    let declared = usize::from(read_u16(d2i, range.start + TAB_SIZE_OFFSET));
    if declared != range.len() {
        return Err(StashGraftError::SizeMismatch {
            tab,
            declared,
            actual: range.len(),
        });
    }
    if span.items.end > range.end {
        return Err(StashGraftError::ListOverflow(tab));
    }
    Ok(GraftTab {
        index: tab,
        range,
        version: read.version,
        items: read.items,
        span,
    })
}

/// Refuses `range` if it is not that of an item of the first level of `tab`.
fn find_item(tab: &GraftTab, range: &Range<usize>) -> Result<(), StashGraftError> {
    if is_item_of(&tab.items, range) {
        Ok(())
    } else {
        Err(StashGraftError::NotAnItem {
            tab: tab.index,
            range: range.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use d2r_game_data::save_codec::CodecTables;
    use d2r_test_tag::tag;

    use super::{StashGraftError, insert_item, move_item, remove_item};
    use crate::bit_reader::BitReader;
    use crate::item::read_item;
    use crate::item::tests::{RUNE_SIZE, list, rune};
    use crate::item_position::{MoveError, PositionField};
    use crate::stash::{TAB_SIZE_OFFSET, TabKind, read_d2i};

    /// Bytes of the reference shared stash (copy of a real one): tabs 0 to 4 normal (3
    /// empty), 5 materials, 6 chronicle, all of version 105.
    fn reference() -> Vec<u8> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../testdata/saves/ModernSharedStashSoftCoreV2.d2i");
        std::fs::read(path).unwrap()
    }

    /// Bytes of the first item of tab `tab` of `d2i`.
    fn first_item(d2i: &[u8], tab: usize) -> std::ops::Range<usize> {
        read_d2i(d2i)[tab].items[0].byte_range.clone()
    }

    #[tag(integration)]
    #[test]
    fn removing_then_inserting_the_last_item_of_a_tab_gives_back_the_file() {
        let d2i = reference();
        let last = read_d2i(&d2i)[1].items.last().unwrap().byte_range.clone();
        let removed = remove_item(&d2i, 1, last.clone()).unwrap();
        assert_eq!(removed.len(), d2i.len() - last.len());
        assert_eq!(insert_item(&removed, 1, &d2i[last], 105), Ok(d2i));
    }

    #[tag(integration)]
    #[test]
    fn refuses_a_tab_the_file_does_not_have() {
        let d2i = reference();
        let first = first_item(&d2i, 0);
        let error = StashGraftError::NoTab(7);
        assert_eq!(remove_item(&d2i, 7, first.clone()), Err(error.clone()));
        assert_eq!(insert_item(&d2i, 7, &rune(105, 0), 105), Err(error.clone()));
        // as a source and as a destination
        assert_eq!(
            move_item(&d2i, 7, first.clone(), 0, 0, 0),
            Err(error.clone())
        );
        assert_eq!(move_item(&d2i, 0, first, 7, 0, 0), Err(error));
    }

    #[tag(integration)]
    #[test]
    fn refuses_the_materials_and_chronicle_tabs() {
        let d2i = reference();
        let first = first_item(&d2i, 0);
        let material = first_item(&d2i, 5);
        for (tab, kind) in [(5, TabKind::Materials), (6, TabKind::Chronicle)] {
            let error = StashGraftError::NotANormalTab { tab, kind };
            let range = if tab == 5 { material.clone() } else { 0..1 };
            assert_eq!(remove_item(&d2i, tab, range.clone()), Err(error.clone()));
            assert_eq!(
                insert_item(&d2i, tab, &rune(105, 0), 105),
                Err(error.clone())
            );
            assert_eq!(move_item(&d2i, tab, range, 0, 0, 0), Err(error.clone()));
            assert_eq!(move_item(&d2i, 0, first.clone(), tab, 0, 0), Err(error));
        }
    }

    #[tag(integration)]
    #[test]
    fn refuses_a_tab_of_an_unknown_type() {
        let mut d2i = reference();
        let tab = read_d2i(&d2i)[3].byte_range.start;
        // the type byte of the header of the empty tab 3
        d2i[tab + 20] = 7;
        let error = StashGraftError::NotANormalTab {
            tab: 3,
            kind: TabKind::Unknown(7),
        };
        assert_eq!(insert_item(&d2i, 3, &rune(105, 0), 105), Err(error));
    }

    #[tag(integration)]
    #[test]
    fn refuses_a_tab_whose_item_list_cannot_be_read() {
        let mut d2i = reference();
        let first = first_item(&d2i, 0);
        // the `JM` marker of the list of tab 0, right after its header
        d2i[64] = b'X';
        let error = StashGraftError::NoList(0);
        assert_eq!(remove_item(&d2i, 0, first.clone()), Err(error.clone()));
        assert_eq!(insert_item(&d2i, 0, &rune(105, 0), 105), Err(error.clone()));
        assert_eq!(move_item(&d2i, 0, first, 1, 0, 0), Err(error.clone()));
        let other = first_item(&d2i, 1);
        assert_eq!(move_item(&d2i, 1, other, 0, 0, 0), Err(error));
    }

    #[tag(integration)]
    #[test]
    fn refuses_a_tab_whose_declared_size_is_not_its_length() {
        // the tabs before the materials one; the last declares 10 more bytes than it has
        let mut d2i = reference();
        let last = read_d2i(&d2i)[4].byte_range.clone();
        d2i.truncate(last.end);
        let declared = last.len() + 10;
        let at = last.start + TAB_SIZE_OFFSET;
        d2i[at..at + 2].copy_from_slice(&u16::try_from(declared).unwrap().to_le_bytes());
        let error = StashGraftError::SizeMismatch {
            tab: 4,
            declared,
            actual: last.len(),
        };
        let item = first_item(&d2i, 4);
        assert_eq!(remove_item(&d2i, 4, item.clone()), Err(error.clone()));
        assert_eq!(insert_item(&d2i, 4, &rune(105, 0), 105), Err(error.clone()));
        assert_eq!(move_item(&d2i, 4, item, 0, 0, 0), Err(error.clone()));
        assert_eq!(move_item(&d2i, 0, first_item(&d2i, 0), 4, 0, 0), Err(error));
    }

    #[tag(integration)]
    #[test]
    fn refuses_a_tab_whose_item_list_runs_past_its_end() {
        // tab 0 declares 1,000 bytes: its range stops there (no tab follows, the reading
        // stops), but its list is read to its real end
        let mut d2i = reference();
        let list_end = read_d2i(&d2i)[0].item_list.clone().unwrap().items.end;
        assert!(list_end > 1000);
        d2i[TAB_SIZE_OFFSET..TAB_SIZE_OFFSET + 2].copy_from_slice(&1000_u16.to_le_bytes());
        let tabs = read_d2i(&d2i);
        assert_eq!(tabs.len(), 1);
        assert_eq!(tabs[0].byte_range, 0..1000);
        let item = first_item(&d2i, 0);
        let error = StashGraftError::ListOverflow(0);
        assert_eq!(remove_item(&d2i, 0, item.clone()), Err(error.clone()));
        assert_eq!(insert_item(&d2i, 0, &rune(105, 0), 105), Err(error.clone()));
        assert_eq!(move_item(&d2i, 0, item, 0, 0, 0), Err(error));
    }

    #[tag(integration)]
    #[test]
    fn a_list_that_ends_with_its_tab_is_accepted() {
        // the boundary of the overflow: the list of tab 0 fills it exactly
        let d2i = reference();
        let tab = &read_d2i(&d2i)[0];
        assert_eq!(tab.item_list.clone().unwrap().items.end, tab.byte_range.end);
        assert!(remove_item(&d2i, 0, first_item(&d2i, 0)).is_ok());
    }

    #[tag(integration)]
    #[test]
    fn refuses_bytes_that_are_not_an_item_of_the_first_level_of_the_tab() {
        let d2i = reference();
        let tabs = read_d2i(&d2i);
        let first = first_item(&d2i, 0);
        let socketed = tabs[0]
            .items
            .iter()
            .find_map(|item| item.socketed.first())
            .unwrap()
            .byte_range
            .clone();
        let cases = [
            (0, first.start..first.end + 1),
            (0, first.start + 1..first.end),
            (0, socketed),
            // an item of tab 1 is not one of tab 0
            (0, first_item(&d2i, 1)),
            // nor one of the empty tab 3
            (3, first),
        ];
        for (tab, range) in cases {
            let error = StashGraftError::NotAnItem {
                tab,
                range: range.clone(),
            };
            assert_eq!(
                remove_item(&d2i, tab, range.clone()),
                Err(error.clone()),
                "{tab} {range:?}"
            );
            assert_eq!(
                move_item(&d2i, tab, range.clone(), tab, 0, 0),
                Err(error.clone()),
                "{tab} {range:?}"
            );
            assert_eq!(
                move_item(&d2i, tab, range.clone(), 1, 0, 0),
                Err(error),
                "{tab} {range:?}"
            );
        }
    }

    #[tag(integration)]
    #[test]
    fn refuses_an_item_of_another_version() {
        let d2i = reference();
        assert_eq!(
            insert_item(&d2i, 0, &rune(99, 0), 99),
            Err(StashGraftError::VersionMismatch {
                item: 99,
                file: 105
            })
        );
    }

    #[tag(integration)]
    #[test]
    fn refuses_to_move_an_item_into_a_tab_of_another_version() {
        let mut d2i = reference();
        let tab = read_d2i(&d2i)[3].byte_range.start;
        // version 99 in the header of the empty tab 3, whose empty list reads the same
        d2i[tab + 8] = 99;
        assert_eq!(
            move_item(&d2i, 0, first_item(&d2i, 0), 3, 0, 0),
            Err(StashGraftError::VersionMismatch {
                item: 105,
                file: 99
            })
        );
    }

    #[tag(integration)]
    #[test]
    fn refuses_to_insert_bytes_that_are_not_one_item() {
        let d2i = reference();
        let rune = rune(105, 0);
        let cut = &rune[..6];
        let error =
            read_item(&mut BitReader::new(cut), 105, CodecTables::for_version(105)).unwrap_err();
        assert_eq!(
            insert_item(&d2i, 0, cut, 105),
            Err(StashGraftError::NotOneItem(MoveError::Unreadable(error)))
        );
        let two = [rune.clone(), rune].concat();
        assert_eq!(
            insert_item(&d2i, 0, &two, 105),
            Err(StashGraftError::NotOneItem(MoveError::ExtraBytes {
                extra: RUNE_SIZE
            }))
        );
    }

    /// A stash of one normal tab (the header of the empty tab 3 of the reference) holding
    /// `runes` runes then `padding` bytes, its size and count set.
    fn tab_of_runes(runes: usize, padding: usize) -> Vec<u8> {
        let d2i = reference();
        let empty = read_d2i(&d2i)[3].byte_range.clone();
        let items: Vec<_> = (0..runes).map(|_| rune(105, 0)).collect();
        let mut tab = [
            &d2i[empty.start..empty.start + 64],
            &list(&items)[..],
            &vec![0; padding][..],
        ]
        .concat();
        let size = u16::try_from(tab.len()).unwrap();
        tab[TAB_SIZE_OFFSET..TAB_SIZE_OFFSET + 2].copy_from_slice(&size.to_le_bytes());
        tab
    }

    #[tag(integration)]
    #[test]
    fn a_tab_grows_up_to_the_largest_size_its_header_holds() {
        // 64 bytes of header, 4 of list header, 6,545 runes: 65,518 bytes, then the padding
        let runes = 6545;
        let fits = tab_of_runes(runes, 7);
        let grown = insert_item(&fits, 0, &rune(105, 1), 105).unwrap();
        assert_eq!(grown.len(), usize::from(u16::MAX));
        assert_eq!(read_d2i(&grown)[0].items.len(), runes + 1);
        let too_large = tab_of_runes(runes, 8);
        assert_eq!(
            insert_item(&too_large, 0, &rune(105, 1), 105),
            Err(StashGraftError::TabTooLarge {
                tab: 0,
                size: usize::from(u16::MAX) + 1
            })
        );
        // moved from tab 0 to the full tab 1 of the same file
        let two = [tab_of_runes(1, 0), too_large].concat();
        let source = first_item(&two, 0);
        assert_eq!(
            move_item(&two, 0, source, 1, 0, 0),
            Err(StashGraftError::TabTooLarge {
                tab: 1,
                size: usize::from(u16::MAX) + 1
            })
        );
    }

    #[tag(integration)]
    #[test]
    fn refuses_a_position_out_of_range() {
        let d2i = reference();
        let first = first_item(&d2i, 0);
        for to in [0, 1] {
            assert_eq!(
                move_item(&d2i, 0, first.clone(), to, 16, 0),
                Err(StashGraftError::Placement(MoveError::OutOfRange {
                    field: PositionField::Column,
                    value: 16
                }))
            );
            assert_eq!(
                move_item(&d2i, 0, first.clone(), to, 0, 16),
                Err(StashGraftError::Placement(MoveError::OutOfRange {
                    field: PositionField::Row,
                    value: 16
                }))
            );
        }
    }
}
