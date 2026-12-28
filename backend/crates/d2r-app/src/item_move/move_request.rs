//! A move as the API asks it: its destination read from the fields of the request
//! (`owner`, `place`, `slot`, `cell`), its content hash read from its text, and why such a
//! request is refused before any save is read.

use d2r_core::placement::Cell;
use d2r_core::placement::equipment::{Slot, Wearer};
use d2r_core::scan_labels::Location;
use d2r_save::item_position::StoragePage;

use crate::item_move::move_service::{Destination, Target};
use crate::scan::item_id::OwnerId;

/// Why a field of a move request is invalid. The message names the field and its value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InvalidMoveRequest {
    /// `itemId` does not name an item (`<folder>/<name>#<number>`).
    ItemId(String),
    /// `contentHash` is not 16 hexadecimal digits.
    ContentHash(String),
    /// `destination.owner` names neither a character nor a shared stash (`<folder>/<name>`).
    Owner(String),
    /// `destination.place` is not a place an item can move to.
    Place(String),
    /// `destination.slot` is outside 1 to 12.
    Slot(u8),
    /// A slot for a grid or a tab, the field named by its JSON path (`destination.slot`,
    /// `items[1].slot`).
    SlotNotAllowed(String),
    /// A cell for an equipment slot, the field named by its JSON path (`destination.cell`,
    /// `items[1].cell`).
    CellNotAllowed(String),
    /// A series of moves names no item.
    EmptySeries,
    /// `reference` does not name a reference of the buffer
    /// (`<folder>/<file>|<list>|<start>-<end>|<identifier>|<hash>`).
    Reference(String),
}

/// Why the destination of a move request is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DestinationError {
    /// `destination.slot` is missing, for an equipment slot.
    MissingSlot,
    /// A slot is given for a grid or a tab.
    SlotNotAllowed,
    /// A cell is given for an equipment slot.
    CellNotAllowed,
    /// A field is invalid.
    Invalid(InvalidMoveRequest),
}

/// The destination named by the fields `owner`, `place`, `slot` and `cell` of a request,
/// checked in this order; an equipment requires its slot.
pub fn parse_destination(
    owner: &str,
    place: &str,
    slot: Option<u8>,
    cell: Option<Cell>,
) -> Result<Destination, DestinationError> {
    parse(owner, place, slot, cell, SlotRequired::Yes)
}

/// The destination of an item of a series named by the fields `owner`, `place`, `slot` and
/// `cell` of a request, as [`parse_destination`] reads it, but for an equipment without a
/// slot, whose slot the preview chooses (`Target::FreeSlot`).
pub fn parse_series_destination(
    owner: &str,
    place: &str,
    slot: Option<u8>,
    cell: Option<Cell>,
) -> Result<Destination, DestinationError> {
    parse(owner, place, slot, cell, SlotRequired::No)
}

/// Whether an equipment without a slot is refused.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SlotRequired {
    /// Refused: a single move names its slot.
    Yes,
    /// The first free slot that takes the item.
    No,
}

/// The destination named by the fields `owner`, `place`, `slot` and `cell` of a request,
/// checked in this order.
fn parse(
    owner: &str,
    place: &str,
    slot: Option<u8>,
    cell: Option<Cell>,
    slot_required: SlotRequired,
) -> Result<Destination, DestinationError> {
    let invalid = |field| Err(DestinationError::Invalid(field));
    let Some(owner) = OwnerId::parse(owner) else {
        return invalid(InvalidMoveRequest::Owner(owner.to_owned()));
    };
    let Some(kind) = place_kind(place) else {
        return invalid(InvalidMoveRequest::Place(place.to_owned()));
    };
    let target = match (kind, slot) {
        (Place::Grid(_) | Place::Tab(_), Some(_)) => {
            return Err(DestinationError::SlotNotAllowed);
        }
        (Place::Grid(page), None) => Target::Grid { page, cell },
        (Place::Tab(tab), None) => Target::StashTab { tab, cell },
        (Place::Equip(_), None) if slot_required == SlotRequired::Yes => {
            return Err(DestinationError::MissingSlot);
        }
        (Place::Equip(wearer), slot) => {
            let target = match slot {
                Some(number) => match Slot::from_number(number) {
                    Some(slot) => Target::Equip { wearer, slot },
                    None => return invalid(InvalidMoveRequest::Slot(number)),
                },
                None => Target::FreeSlot { wearer },
            };
            if cell.is_some() {
                return Err(DestinationError::CellNotAllowed);
            }
            target
        }
    };
    Ok(Destination { owner, target })
}

/// A place an item can move to, as its key names it.
#[derive(Clone, Copy)]
enum Place {
    /// A grid of a character.
    Grid(StoragePage),
    /// A normal tab of a shared stash, from 1.
    Tab(u32),
    /// The equipment of a character or of its mercenary.
    Equip(Wearer),
}

/// The place of the key `place` (a key of `Location`), `None` for a place an item cannot move
/// to.
fn place_kind(place: &str) -> Option<Place> {
    match place {
        "inventory" => Some(Place::Grid(StoragePage::Inventory)),
        "stash" => Some(Place::Grid(StoragePage::Stash)),
        "cube" => Some(Place::Grid(StoragePage::Cube)),
        "equipped" => Some(Place::Equip(Wearer::Character)),
        "mercenary" => Some(Place::Equip(Wearer::Mercenary)),
        _ => {
            // the tab written exactly as its key: no sign nor leading zero
            let tab = place.strip_prefix("stash-tab-")?.parse().ok()?;
            (Location::StashTab(tab).key() == place).then_some(Place::Tab(tab))
        }
    }
}

/// The content hash written `text`: 16 hexadecimal digits, in either case.
pub fn parse_content_hash(text: &str) -> Result<u64, InvalidMoveRequest> {
    let digits = text.len() == 16 && text.bytes().all(|byte| byte.is_ascii_hexdigit());
    match u64::from_str_radix(text, 16) {
        Ok(hash) if digits => Ok(hash),
        _ => Err(InvalidMoveRequest::ContentHash(text.to_owned())),
    }
}

#[cfg(test)]
mod tests {
    use d2r_core::placement::Cell;
    use d2r_core::placement::equipment::{Slot, Wearer};
    use d2r_save::item_position::StoragePage;
    use d2r_test_tag::tag;

    use super::{
        DestinationError, InvalidMoveRequest, parse_content_hash, parse_destination,
        parse_series_destination,
    };
    use crate::item_move::move_service::{Destination, Target};
    use crate::scan::item_id::OwnerId;

    /// `target` of the owner `name` of `folder`.
    fn destination(folder: &str, name: &str, target: Target) -> Destination {
        Destination {
            owner: OwnerId {
                folder: folder.to_owned(),
                name: name.to_owned(),
            },
            target,
        }
    }

    /// The refusal of an invalid field.
    fn invalid(field: InvalidMoveRequest) -> Result<Destination, DestinationError> {
        Err(DestinationError::Invalid(field))
    }

    #[tag(unit)]
    #[test]
    fn a_grid_of_a_character_is_its_inventory_its_personal_stash_or_its_cube() {
        for (place, page) in [
            ("inventory", StoragePage::Inventory),
            ("stash", StoragePage::Stash),
            ("cube", StoragePage::Cube),
        ] {
            assert_eq!(
                parse_destination("/Eikar", place, None, None),
                Ok(destination("", "Eikar", Target::Grid { page, cell: None })),
                "{place}"
            );
        }
        let cell = Cell { x: 3, y: 1 };
        assert_eq!(
            parse_destination("Archive/Lydia", "cube", None, Some(cell)),
            Ok(destination(
                "Archive",
                "Lydia",
                Target::Grid {
                    page: StoragePage::Cube,
                    cell: Some(cell),
                }
            ))
        );
    }

    #[tag(unit)]
    #[test]
    fn a_tab_of_a_shared_stash_is_numbered_by_its_key() {
        let stash = |tab, cell| {
            Ok(destination(
                "",
                "Shared.d2i",
                Target::StashTab { tab, cell },
            ))
        };
        assert_eq!(
            parse_destination("/Shared.d2i", "stash-tab-1", None, None),
            stash(1, None)
        );
        let cell = Cell { x: 9, y: 9 };
        assert_eq!(
            parse_destination("/Shared.d2i", "stash-tab-12", None, Some(cell)),
            stash(12, Some(cell))
        );
        // no tab 0: the move refuses it as a tab the stash does not have
        assert_eq!(
            parse_destination("/Shared.d2i", "stash-tab-0", None, None),
            stash(0, None)
        );
    }

    #[tag(unit)]
    #[test]
    fn an_equipment_slot_is_one_of_the_character_or_of_its_mercenary() {
        let equip = |wearer, slot| Ok(destination("", "Eikar", Target::Equip { wearer, slot }));
        assert_eq!(
            parse_destination("/Eikar", "equipped", Some(1), None),
            equip(Wearer::Character, Slot::Head)
        );
        assert_eq!(
            parse_destination("/Eikar", "equipped", Some(12), None),
            equip(Wearer::Character, Slot::LeftHandSwap)
        );
        assert_eq!(
            parse_destination("/Eikar", "mercenary", Some(4), None),
            equip(Wearer::Mercenary, Slot::RightHand)
        );
    }

    #[tag(unit)]
    #[test]
    fn an_equipment_slot_requires_its_number_from_1_to_12() {
        for place in ["equipped", "mercenary"] {
            assert_eq!(
                parse_destination("/Eikar", place, None, None),
                Err(DestinationError::MissingSlot),
                "{place}"
            );
            for slot in [0, 13, 255] {
                assert_eq!(
                    parse_destination("/Eikar", place, Some(slot), None),
                    invalid(InvalidMoveRequest::Slot(slot)),
                    "{place} {slot}"
                );
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn an_equipment_of_a_series_without_a_slot_goes_to_the_first_free_slot() {
        for (place, wearer) in [
            ("equipped", Wearer::Character),
            ("mercenary", Wearer::Mercenary),
        ] {
            assert_eq!(
                parse_series_destination("/Eikar", place, None, None),
                Ok(destination("", "Eikar", Target::FreeSlot { wearer })),
                "{place}"
            );
            assert_eq!(
                parse_series_destination("/Eikar", place, None, Some(Cell { x: 0, y: 0 })),
                Err(DestinationError::CellNotAllowed),
                "{place}"
            );
        }
        // otherwise, as a single move
        assert_eq!(
            parse_series_destination("/Eikar", "mercenary", Some(4), None),
            parse_destination("/Eikar", "mercenary", Some(4), None)
        );
        assert_eq!(
            parse_series_destination("/Eikar", "cube", Some(4), None),
            Err(DestinationError::SlotNotAllowed)
        );
        assert_eq!(
            parse_series_destination("/Eikar", "belt", None, None),
            invalid(InvalidMoveRequest::Place("belt".to_owned()))
        );
    }

    #[tag(unit)]
    #[test]
    fn a_grid_or_a_tab_has_no_slot_and_an_equipment_slot_no_cell() {
        for (owner, place) in [("/Eikar", "inventory"), ("/Shared.d2i", "stash-tab-1")] {
            assert_eq!(
                parse_destination(owner, place, Some(4), None),
                Err(DestinationError::SlotNotAllowed),
                "{place}"
            );
        }
        let cell = Some(Cell { x: 0, y: 0 });
        for place in ["equipped", "mercenary"] {
            assert_eq!(
                parse_destination("/Eikar", place, Some(4), cell),
                Err(DestinationError::CellNotAllowed),
                "{place}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_place_is_refused_as_written() {
        for place in [
            "",
            "Inventory",
            "belt",
            "stash-runes",
            "stash-tab-",
            "stash-tab-x",
            "stash-tab-+1",
            "stash-tab-01",
            "stash-tab-1 ",
            "stash-tab-4294967296",
        ] {
            assert_eq!(
                parse_destination("/Eikar", place, None, None),
                invalid(InvalidMoveRequest::Place(place.to_owned())),
                "{place}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn an_owner_that_names_no_save_is_refused_as_written_before_the_place() {
        for owner in ["Eikar", "/", "Archive/"] {
            assert_eq!(
                parse_destination(owner, "nowhere", None, None),
                invalid(InvalidMoveRequest::Owner(owner.to_owned())),
                "{owner}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_content_hash_is_16_hexadecimal_digits() {
        assert_eq!(parse_content_hash("00000000000000ab"), Ok(0xab));
        assert_eq!(
            parse_content_hash("0123456789abcdef"),
            Ok(0x0123_4567_89ab_cdef)
        );
        assert_eq!(parse_content_hash("FFFFFFFFFFFFFFFF"), Ok(u64::MAX));
        for text in [
            "",
            "ab",
            "000000000000000ab",
            "+00000000000000a",
            "00000000000000ag",
            " 0000000000000ab",
        ] {
            assert_eq!(
                parse_content_hash(text),
                Err(InvalidMoveRequest::ContentHash(text.to_owned())),
                "{text}"
            );
        }
    }
}
