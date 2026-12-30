//! The log lines of the item move, so that what was written in a save can be found again: one
//! `INFO` line per item moved, with its origin and its destination, one `INFO` line per move
//! refused by a rule and one `WARN` line per move that failed (the disk, a graft), with the code
//! the API answers; the same for each item added to the move buffer, or refused by it, or whose
//! addition failed. Short English sentences, the logs being not translated; a place is written
//! `<owner>/<place>`, the owner prefixed by its archive folder if it has one.

use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::placement::equipment::Wearer;
use d2r_core::scan_labels::{Location, character_location, slot_name};
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use d2r_save::item::Item;
use d2r_save::item_position::Placement;

use crate::error_chain::ErrorChain;
use crate::error_messages::{ErrorCode, ToErrorReport};
use crate::item_move::buffer::BufferError;
use crate::item_move::move_service::{Destination, ItemMoveError, Target, grid_location};
use crate::scan::item_id::{ItemId, OwnerId};
use crate::scan::numbered_items::Origin;

/// Logs that `item`, which lay at `origin` in the save of `from`, of the kind of game `kind`,
/// went to `destination`, at `placement`.
pub(crate) fn moved(
    kind: GameKind,
    item: &Item,
    (from, origin): (&OwnerId, Origin),
    destination: &Destination,
    placement: Placement,
) {
    tracing::info!(
        "Item moved: {} -> {}/{}",
        item_at(kind, item, from, origin),
        owner(&destination.owner),
        target_place(destination.target, equipped_slot(placement))
    );
}

/// Logs that the move of `item` to `destination` was refused for `error`, or failed, with the
/// code the API answers ([`is_failure`]).
pub(crate) fn refused(item: &ItemId, destination: &Destination, error: &ItemMoveError) {
    let code = code(error);
    let line = format!(
        "({}): {} -> {}/{}: {}",
        code_name(code),
        item_id(item),
        owner(&destination.owner),
        target_place(destination.target, None),
        ErrorChain(error)
    );
    if is_failure(code) {
        tracing::warn!("Move failed {line}");
    } else {
        tracing::info!("Move refused {line}");
    }
}

/// Logs that an item was added to the move buffer, `item_at` naming it and where it lies
/// ([`item_at`]).
pub(crate) fn buffered(item_at: &str) {
    tracing::info!("Item added to the buffer: {item_at}");
}

/// Logs that the addition of `item` to the move buffer was refused for `error`, or failed,
/// with the code the API answers ([`is_failure`]).
pub(crate) fn buffer_refused(item: &ItemId, error: &BufferError) {
    let code = code(error);
    let line = format!(
        "({}): {}: {}",
        code_name(code),
        item_id(item),
        ErrorChain(error)
    );
    if is_failure(code) {
        tracing::warn!("Buffer addition failed {line}");
    } else {
        tracing::info!("Buffer addition refused {line}");
    }
}

/// `<name>, <owner>/<place>` of `item`, which lies at `origin` in the save of `owner`, of the
/// kind of game `kind`, its name in English.
pub(crate) fn item_at(kind: GameKind, item: &Item, owner: &OwnerId, origin: Origin) -> String {
    format!(
        "{}, {}/{}",
        name(kind, item),
        self::owner(owner),
        source_place(origin, item)
    )
}

/// `<owner>#<number>` of `item`.
fn item_id(item: &ItemId) -> String {
    format!("{}#{}", owner(&item.owner), item.number)
}

/// The code the API answers for `error`.
fn code(error: &impl ToErrorReport) -> ErrorCode {
    error.to_error_report(Language::En).code
}

/// Whether the error of `code` is a failure of the server (the disk, a move that cannot be
/// written), which the API answers with a status 500, rather than a refusal by a rule.
fn is_failure(code: ErrorCode) -> bool {
    matches!(code, ErrorCode::IoError | ErrorCode::MoveFailed)
}

/// `code` as the API writes it: the name of the variant in screaming snake case.
fn code_name(code: ErrorCode) -> String {
    let name = format!("{code:?}");
    let mut code = String::new();
    for (index, letter) in name.char_indices() {
        if index > 0 && letter.is_ascii_uppercase() {
            code.push('_');
        }
        code.push(letter.to_ascii_uppercase());
    }
    code
}

/// Name of `item`, of a save of the kind of game `kind`, in English.
fn name(kind: GameKind, item: &Item) -> String {
    // the name of an item does not depend on the level of its owner
    ItemDescriber::game(kind)
        .describe_item(item, 1, Language::En)
        .name
}

/// The owner, prefixed by its archive folder if it has one.
fn owner(owner: &OwnerId) -> String {
    if owner.folder.is_empty() {
        owner.name.clone()
    } else {
        format!("{}/{}", owner.folder, owner.name)
    }
}

/// Where `item`, of the list `origin`, lies: its grid, its slot, or its tab.
fn source_place(origin: Origin, item: &Item) -> String {
    match origin {
        Origin::Mercenary => worn(true, Some(item.body_location)),
        Origin::NormalTab { number, .. } => tab(number),
        // a movable item of the character is equipped or in a grid
        _ => match character_location(item) {
            Location::Equipped(slot) => worn(false, Some(slot)),
            grid => grid.key(),
        },
    }
}

/// Where an item goes at `target`: its grid, its slot, or its tab; `free_slot` is the slot
/// taken by an item that goes to the first free slot, none if it is not known.
fn target_place(target: Target, free_slot: Option<u8>) -> String {
    match target {
        Target::Grid { page, .. } => grid_location(page).key(),
        Target::StashTab { tab: number, .. } => tab(number),
        Target::Equip { wearer, slot } => worn(wearer == Wearer::Mercenary, Some(slot as u8)),
        Target::FreeSlot { wearer } => worn(wearer == Wearer::Mercenary, free_slot),
    }
}

/// The slot of an item at `placement`, none if it is stored.
fn equipped_slot(placement: Placement) -> Option<u8> {
    match placement {
        Placement::Equipped { slot } => Some(slot),
        Placement::Stored { .. } => None,
    }
}

/// The slot `slot` of the character, or of its `mercenary`; without a slot, only who wears
/// the item. A hand of the character is named with its weapon set, the tab of the game.
fn worn(mercenary: bool, slot: Option<u8>) -> String {
    let wearer = if mercenary { "mercenary" } else { "equipped" };
    let name = |slot| slot_name(slot, Language::En).to_lowercase();
    match (mercenary, slot) {
        (false, Some(slot @ (4 | 5))) => format!("{wearer} ({}, weapon set I)", name(slot)),
        // the same hand of the other weapon set
        (false, Some(slot @ (11 | 12))) => format!("{wearer} ({}, weapon set II)", name(slot - 7)),
        (_, Some(slot)) => format!("{wearer} ({})", name(slot)),
        (_, None) => wearer.to_owned(),
    }
}

/// The normal tab `number` of a shared stash.
fn tab(number: u32) -> String {
    format!("tab {number}")
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::code_name;
    use crate::error_messages::ErrorCode;

    #[tag(unit)]
    #[test]
    fn a_code_is_written_as_the_api_writes_it() {
        let codes = [
            ErrorCode::BadRequest,
            ErrorCode::NotFound,
            ErrorCode::IoError,
            ErrorCode::GameRunning,
            ErrorCode::SameFolder,
            ErrorCode::FileExists,
            ErrorCode::FolderExists,
            ErrorCode::FolderNotEmpty,
            ErrorCode::SaveUnreadable,
            ErrorCode::SourceNotAllowed,
            ErrorCode::DifferentGameMode,
            ErrorCode::DeadHardcoreCharacter,
            ErrorCode::VersionMismatch,
            ErrorCode::UnknownSize,
            ErrorCode::CubeLeavesCharacter,
            ErrorCode::CubeIntoItself,
            ErrorCode::HiddenItemToSharedStash,
            ErrorCode::CompactItemStaysInFile,
            ErrorCode::NoCube,
            ErrorCode::UniqueCharmAlreadyInInventory,
            ErrorCode::NoRoom,
            ErrorCode::CellRefused,
            ErrorCode::EquipRefused,
            ErrorCode::ItemChanged,
            ErrorCode::AlreadyInBuffer,
            ErrorCode::HiddenItemNotBufferable,
            ErrorCode::CompactItemNotBufferable,
            ErrorCode::MoveFailed,
            ErrorCode::FavouriteListExists,
            ErrorCode::CompactItemNotFavourite,
            ErrorCode::HiddenItemNotFavourite,
        ];
        for code in codes {
            assert_eq!(
                serde_json::to_value(code).unwrap(),
                code_name(code),
                "{code:?}"
            );
        }
    }
}
