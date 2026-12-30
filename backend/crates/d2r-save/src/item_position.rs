//! Change of the position of an item in its bytes, nothing else: the moved item is never
//! modified, only the bits of its position change.
//!
//! In every version read (97 to 105), for a compact or complete item and for an ear, the
//! position follows the 32 bits of flags and 3 bits of format, at bit 35 of the item: mode
//! (3 bits), then, outside the ground, body location, column and row (4 bits each) and the
//! page + 1 (3 bits), up to bit 53. On the ground, the column and the row take 16 bits
//! each: the position has another length.

use d2r_game_data::save_codec::CodecTables;
use thiserror::Error;

use crate::bit_reader::BitReader;
use crate::error::ReadError;
use crate::item::{Item, Mode, read_item};
use crate::weapon_set::WeaponSet;

/// First bit of the position in an item: after the flags (32 bits) and the format (3).
const POSITION_START: usize = 35;
/// Largest column or row a position holds (4 bits).
const LAST_CELL: u8 = 15;
/// Body locations an item can be equipped in.
const SLOTS: std::ops::RangeInclusive<u8> = 1..=12;

/// Page of a grid an item is stored in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoragePage {
    /// Inventory (page 0).
    Inventory,
    /// Horadric cube (page 3).
    Cube,
    /// Stash (page 4).
    Stash,
}

/// New position of an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    /// Stored in a grid, at a column and a row.
    Stored {
        /// Page of the grid.
        page: StoragePage,
        /// Column, from 0.
        x: u8,
        /// Row, from 0.
        y: u8,
    },
    /// Equipped, in a body location from 1 to 12.
    Equipped {
        /// Body location.
        slot: u8,
    },
}

impl Placement {
    /// The placement that the file of a character takes for this one, a hand of the character
    /// being given by tab of the game: `in_hand` is the weapon set in hand at its last save
    /// (`Character::weapon_set_in_hand`). [`read_d2s`](crate::character::read_d2s) does the
    /// opposite. It is not for the mercenary, whose hands are always the slots 4 and 5.
    pub fn in_file(self, in_hand: WeaponSet) -> Placement {
        match self {
            Placement::Equipped { slot } => Placement::Equipped {
                slot: in_hand.exchange_hands(slot),
            },
            Placement::Stored { .. } => self,
        }
    }
}

/// Field of a position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PositionField {
    /// Column.
    Column,
    /// Row.
    Row,
    /// Body location.
    Slot,
}

/// Refusal to change the position of an item.
#[derive(Clone, Debug, PartialEq, Error)]
pub enum MoveError {
    /// Value the field cannot hold.
    #[error("{field:?} {value} out of range")]
    OutOfRange {
        /// The field.
        field: PositionField,
        /// The refused value.
        value: u8,
    },
    /// The bytes are not an item of this version.
    #[error("the bytes are not a readable item: {0}")]
    Unreadable(ReadError),
    /// The bytes hold more than the item and its socketed items.
    #[error("{extra} bytes after the item")]
    ExtraBytes {
        /// Number of bytes after the item.
        extra: usize,
    },
    /// Item on the ground: its position does not have the length of a stored one.
    #[error("an item on the ground cannot be moved")]
    OnTheGround,
}

/// The bytes of an item (`bytes[item.byte_range]`, socketed items included) of a save of
/// `version`, with only the bits of their position changed to `placement`, whose slot is that of
/// the file ([`Placement::in_file`]).
pub fn place_item(bytes: &[u8], version: u32, placement: Placement) -> Result<Vec<u8>, MoveError> {
    let fields = position_fields(placement)?;
    let item = read_one_item(bytes, version)?;
    if item.mode == Mode::Ground {
        return Err(MoveError::OnTheGround);
    }
    let mut moved = bytes.to_vec();
    let mut start = POSITION_START;
    for (value, width) in fields {
        write_bits(&mut moved, start, value, width);
        start += width;
    }
    Ok(moved)
}

/// The item of `bytes`, read with its socketed items, refused if they hold anything else.
pub(crate) fn read_one_item(bytes: &[u8], version: u32) -> Result<Item, MoveError> {
    let mut reader = BitReader::new(bytes);
    let item = read_item(&mut reader, version, CodecTables::for_version(version))
        .map_err(MoveError::Unreadable)?;
    let extra = bytes.len() - reader.byte_position();
    if extra > 0 {
        return Err(MoveError::ExtraBytes { extra });
    }
    Ok(item)
}

/// Values and widths of the position fields, in their order: mode, body location, column,
/// row and page + 1 (0 for none); an equipped item has its body location as its column.
fn position_fields(placement: Placement) -> Result<[(u8, usize); 5], MoveError> {
    let out_of_range = |field, value| Err(MoveError::OutOfRange { field, value });
    match placement {
        Placement::Stored { x, .. } if x > LAST_CELL => out_of_range(PositionField::Column, x),
        Placement::Stored { y, .. } if y > LAST_CELL => out_of_range(PositionField::Row, y),
        Placement::Stored { page, x, y } => {
            let page = match page {
                StoragePage::Inventory => 0,
                StoragePage::Cube => 3,
                StoragePage::Stash => 4,
            };
            let mode = u8::from(Mode::Stored);
            Ok([(mode, 3), (0, 4), (x, 4), (y, 4), (page + 1, 3)])
        }
        Placement::Equipped { slot } if !SLOTS.contains(&slot) => {
            out_of_range(PositionField::Slot, slot)
        }
        Placement::Equipped { slot } => {
            let mode = u8::from(Mode::Equipped);
            Ok([(mode, 3), (slot, 4), (slot, 4), (0, 4), (0, 3)])
        }
    }
}

/// Writes the `width` low bits of `value` from bit `start` of `data`, least significant
/// bit first, as they are read.
fn write_bits(data: &mut [u8], start: usize, value: u8, width: usize) {
    for i in 0..width {
        let bit = start + i;
        let mask = 1 << (bit % 8);
        if (value >> i) & 1 == 1 {
            data[bit / 8] |= mask;
        } else {
            data[bit / 8] &= !mask;
        }
    }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::save_codec::CodecTables;
    use d2r_test_tag::tag;

    use super::{MoveError, Placement, PositionField, StoragePage, place_item};
    use crate::bit_reader::BitReader;
    use crate::bit_writer::BitWriter;
    use crate::item::tests::{complete_item, rune, stored};
    use crate::item::{FLAG_COMPACT, FLAG_EAR, FLAG_IDENTIFIED, Item, Mode, read_item};
    use crate::weapon_set::WeaponSet;

    const COMPACT: u32 = FLAG_COMPACT | FLAG_IDENTIFIED;
    const STAT_TERMINATOR: u64 = 511;

    /// First and last (excluded) bits of the position in an item outside the ground.
    const POSITION_BITS: std::ops::Range<usize> = 35..53;

    /// Positions tried: each page, the limits of the columns and rows, the first and last
    /// body locations.
    const PLACEMENTS: [Placement; 5] = [
        Placement::Stored {
            page: StoragePage::Inventory,
            x: 0,
            y: 0,
        },
        Placement::Stored {
            page: StoragePage::Cube,
            x: 2,
            y: 3,
        },
        Placement::Stored {
            page: StoragePage::Stash,
            x: 15,
            y: 15,
        },
        Placement::Equipped { slot: 1 },
        Placement::Equipped { slot: 12 },
    ];

    #[tag(unit)]
    #[test]
    fn a_hand_given_by_tab_goes_to_the_slot_of_the_file() {
        for (in_hand, slots) in [
            (WeaponSet::First, [(4, 4), (12, 12), (1, 1)]),
            (WeaponSet::Second, [(4, 11), (12, 5), (1, 1)]),
        ] {
            for (slot, in_file) in slots {
                assert_eq!(
                    Placement::Equipped { slot }.in_file(in_hand),
                    Placement::Equipped { slot: in_file }
                );
            }
            // column 4 and row 11 of a grid are no hands
            let stored = Placement::Stored {
                page: StoragePage::Stash,
                x: 4,
                y: 11,
            };
            assert_eq!(stored.in_file(in_hand), stored);
        }
    }

    fn read(bytes: &[u8], version: u32) -> Item {
        read_item(
            &mut BitReader::new(bytes),
            version,
            CodecTables::for_version(version),
        )
        .unwrap()
    }

    /// The item as the game saves it at `placement`: an equipped item has its body location
    /// as its column, row 0 and no page; a stored one has no body location.
    fn placed(item: &Item, placement: Placement) -> Item {
        let (mode, body_location, x, y, page) = match placement {
            Placement::Stored { page, x, y } => {
                let page = match page {
                    StoragePage::Inventory => 0,
                    StoragePage::Cube => 3,
                    StoragePage::Stash => 4,
                };
                (Mode::Stored, 0, x, y, Some(page))
            }
            Placement::Equipped { slot } => (Mode::Equipped, slot, slot, 0, None),
        };
        Item {
            mode,
            body_location,
            x: u16::from(x),
            y: u16::from(y),
            page,
            ..item.clone()
        }
    }

    /// Moves the item of `bytes` to each position: only the bits of the position differ,
    /// and reading the result gives the item at its new position.
    fn assert_moves(bytes: &[u8], version: u32) {
        let item = read(bytes, version);
        for placement in PLACEMENTS {
            let moved = place_item(bytes, version, placement).unwrap();
            assert_eq!(moved.len(), bytes.len(), "v{version} {placement:?}");
            for bit in (0..bytes.len() * 8).filter(|bit| !POSITION_BITS.contains(bit)) {
                let bit_of = |data: &[u8]| (data[bit / 8] >> (bit % 8)) & 1;
                assert_eq!(
                    bit_of(&moved),
                    bit_of(bytes),
                    "v{version} {placement:?} bit {bit}"
                );
            }
            assert_eq!(
                read(&moved, version),
                placed(&item, placement),
                "v{version} {placement:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn moves_a_compact_item_of_every_version() {
        for version in 97..=105 {
            assert_moves(&rune(version, 7), version);
        }
    }

    #[tag(unit)]
    #[test]
    fn moves_an_ear_and_a_complete_item() {
        let ear = stored(COMPACT | FLAG_EAR, 0, 4, 1, 0)
            .write(2, 3)
            .write(57, 7)
            .write_8bit_string("Zoé")
            .write(0, 2)
            .bytes;
        assert_moves(&ear, 105);
        let amulet = complete_item(FLAG_IDENTIFIED, "amu", 2)
            .write(0, 1)
            .write(STAT_TERMINATOR, 9)
            .write(0, 1)
            .bytes;
        assert_moves(&amulet, 104);
    }

    #[tag(unit)]
    #[test]
    fn refuses_a_column_a_row_or_a_slot_out_of_range() {
        let stored = |x, y| Placement::Stored {
            page: StoragePage::Inventory,
            x,
            y,
        };
        let cases = [
            (stored(16, 0), PositionField::Column, 16),
            (stored(0, 16), PositionField::Row, 16),
            (Placement::Equipped { slot: 0 }, PositionField::Slot, 0),
            (Placement::Equipped { slot: 13 }, PositionField::Slot, 13),
        ];
        for (placement, field, value) in cases {
            assert_eq!(
                place_item(&rune(105, 0), 105, placement),
                Err(MoveError::OutOfRange { field, value }),
                "{placement:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn refuses_bytes_that_are_not_an_item() {
        let rune = rune(105, 0);
        let cut = &rune[..6];
        let error =
            read_item(&mut BitReader::new(cut), 105, CodecTables::for_version(105)).unwrap_err();
        assert_eq!(
            place_item(cut, 105, PLACEMENTS[0]),
            Err(MoveError::Unreadable(error))
        );
    }

    #[tag(unit)]
    #[test]
    fn refuses_bytes_after_the_item() {
        let bytes = [rune(105, 0), vec![0, 0]].concat();
        assert_eq!(
            place_item(&bytes, 105, PLACEMENTS[0]),
            Err(MoveError::ExtraBytes { extra: 2 })
        );
    }

    #[tag(unit)]
    #[test]
    fn refuses_an_item_on_the_ground() {
        let bytes = BitWriter::default()
            .write(u64::from(COMPACT), 32)
            .write(0, 3)
            .write(3, 3)
            .write(300, 16)
            .write(1000, 16)
            .write_code("r08 ")
            .write(0, 2)
            .bytes;
        assert_eq!(
            place_item(&bytes, 105, PLACEMENTS[0]),
            Err(MoveError::OnTheGround)
        );
    }
}
