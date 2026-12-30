//! Messages of the refusals of the move buffer, each with its code. Like those of the move,
//! they give the reason only, never the name of the item; the technical details (paths of the
//! store, reason of a failed write) stay in the logs.

use d2r_core::translations::text_with;
use d2r_game_data::language::Language;

use super::move_error_reports::{dead_hardcore_character, source_key};
use crate::error_messages::read_error_message;
use crate::error_messages::{
    ErrorCode, ErrorReport, ToErrorReport, error, io_error, not_found, owned,
};
use crate::item_move::buffer::BufferError;

impl ToErrorReport for BufferError {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        let message = |key| owned(language, key);
        let with_name = |key, name: &String| text_with(language, key, &[("name", name)]);
        match self {
            BufferError::AlreadyInBuffer => error(
                ErrorCode::AlreadyInBuffer,
                message("error.buffer.alreadyInBuffer"),
            ),
            BufferError::CharacterNotFound(owner) => {
                not_found(with_name("error.notFound.character", &owner.name))
            }
            BufferError::StashNotFound(owner) => {
                not_found(with_name("error.itemMove.stashNotFound", &owner.name))
            }
            BufferError::NoSuchItem => not_found(message("error.itemMove.itemNotFound")),
            BufferError::ItemChanged => {
                error(ErrorCode::ItemChanged, message("error.itemMove.changed"))
            }
            BufferError::NotInBuffer => not_found(message("error.buffer.notInBuffer")),
            BufferError::HiddenItemNotBufferable => error(
                ErrorCode::HiddenItemNotBufferable,
                message("error.buffer.hiddenItem"),
            ),
            BufferError::CompactItemNotBufferable => error(
                ErrorCode::CompactItemNotBufferable,
                message("error.itemMove.compactItem"),
            ),
            BufferError::SourceNotAllowed(source) => {
                error(ErrorCode::SourceNotAllowed, message(source_key(*source)))
            }
            BufferError::DeadHardcoreCharacter(owner) => {
                dead_hardcore_character(&owner.name, language)
            }
            BufferError::Format(cause) => error(
                ErrorCode::SaveUnreadable,
                text_with(
                    language,
                    "error.buffer.unreadable",
                    &[("reason", &read_error_message(cause, language))],
                ),
            ),
            BufferError::Store(_) => io_error(message("error.itemMove.storeFailed")),
            BufferError::Unwritable(_) => io_error(message("error.buffer.unwritable")),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use d2r_game_data::language::Language::{En, Fr};
    use d2r_save::error::ReadError;
    use d2r_save::item::Mode;
    use d2r_test_tag::tag;

    use crate::error_messages::{ErrorCode, ErrorReport, ToErrorReport};
    use crate::item_move::buffer::BufferError;
    use crate::item_move::move_service::RefusedSource;
    use crate::save_store::SaveStoreError;
    use crate::scan::item_id::OwnerId;

    /// The error in English and in French.
    fn both(error: &BufferError) -> [ErrorReport; 2] {
        [En, Fr].map(|language| error.to_error_report(language))
    }

    /// `code` with the English then the French message.
    fn expected(code: ErrorCode, english: &str, french: &str) -> [ErrorReport; 2] {
        [english, french].map(|message| ErrorReport {
            code,
            message: message.to_owned(),
        })
    }

    /// The owner `name` of `folder`.
    fn owner(folder: &str, name: &str) -> OwnerId {
        OwnerId {
            folder: folder.to_owned(),
            name: name.to_owned(),
        }
    }

    #[tag(unit)]
    #[test]
    fn an_item_already_in_the_buffer_is_refused_with_its_own_code() {
        assert_eq!(
            both(&BufferError::AlreadyInBuffer),
            expected(
                ErrorCode::AlreadyInBuffer,
                "The item is already in the buffer.",
                "L'objet est déjà dans le tampon.",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_of_a_dead_hardcore_character_is_refused_with_the_code_of_the_move() {
        assert_eq!(
            both(&BufferError::DeadHardcoreCharacter(owner("", "Azula"))),
            expected(
                ErrorCode::DeadHardcoreCharacter,
                "Azula is a dead hardcore character: no item leaves or enters their save.",
                "Azula est un personnage hardcore mort : aucun objet ne sort de sa sauvegarde \
                 ni n'y entre.",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_owner_item_or_reference_is_not_found() {
        let cases = [
            (
                BufferError::CharacterNotFound(owner("Gone", "Lydia")),
                "Character not found: Lydia",
                "Personnage introuvable : Lydia",
            ),
            (
                BufferError::StashNotFound(owner("", "Nope.d2i")),
                "Shared stash not found: Nope.d2i",
                "Coffre partagé introuvable : Nope.d2i",
            ),
            (
                BufferError::NoSuchItem,
                "Item not found in the save.",
                "Objet introuvable dans la sauvegarde.",
            ),
            (
                BufferError::NotInBuffer,
                "This reference is not in the buffer.",
                "Cette référence n'est pas dans le tampon.",
            ),
        ];
        for (error, english, french) in cases {
            assert_eq!(
                both(&error),
                expected(ErrorCode::NotFound, english, french),
                "{error:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn an_item_the_move_would_not_take_is_refused_with_the_reason_of_the_move() {
        assert_eq!(
            both(&BufferError::SourceNotAllowed(RefusedSource::Mode(
                Mode::Belt
            ))),
            expected(
                ErrorCode::SourceNotAllowed,
                "An item moves only from the inventory, the personal stash, the cube, the \
                 equipment or a tab of a shared stash.",
                "Un objet ne se déplace que depuis l'inventaire, le coffre personnel, le cube, \
                 l'équipement ou un onglet d'un coffre partagé.",
            )
        );
        assert_eq!(
            both(&BufferError::SourceNotAllowed(RefusedSource::MaterialsTab))[0].message,
            "A stack of the materials tab cannot be moved."
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_that_changed_since_the_scan_asks_for_a_rescan_as_for_the_move() {
        assert_eq!(
            both(&BufferError::ItemChanged),
            expected(
                ErrorCode::ItemChanged,
                "The item changed since it was shown: rescan the saves, then try again.",
                "L'objet a changé depuis son affichage : relancez un scan, puis réessayez.",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_compact_item_is_refused_with_its_own_code() {
        assert_eq!(
            both(&BufferError::CompactItemNotBufferable),
            expected(
                ErrorCode::CompactItemNotBufferable,
                "The item cannot be moved out of its character.",
                "L'objet n'est pas déplaçable hors du personnage.",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_hidden_item_is_refused_with_its_own_code() {
        assert_eq!(
            both(&BufferError::HiddenItemNotBufferable),
            expected(
                ErrorCode::HiddenItemNotBufferable,
                "This item does not go into the buffer while the miscellaneous items are hidden \
                 from the lists (see the settings): move it from the layout of its owner.",
                "Cet objet ne va pas dans le tampon tant que les objets divers sont masqués des \
                 listes (voir les réglages) : déplacez-le depuis la disposition de son \
                 propriétaire.",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_save_that_is_not_readable_is_refused_with_its_reading_error() {
        assert_eq!(
            both(&BufferError::Format(ReadError::InvalidHuffmanCode)),
            expected(
                ErrorCode::SaveUnreadable,
                "The save of the item cannot be read: Invalid Huffman code",
                "La sauvegarde de l'objet ne peut pas être lue : Code Huffman invalide",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_failure_of_the_disk_is_an_input_output_error_without_its_detail() {
        let store = BufferError::Store(SaveStoreError::Unreadable {
            file: PathBuf::from(r"C:\saves\Lydia.d2s"),
            reason: "locked".to_owned(),
        });
        assert_eq!(
            both(&store),
            expected(
                ErrorCode::IoError,
                "The saves could not be read.",
                "Les sauvegardes n'ont pas pu être lues.",
            )
        );
        assert_eq!(
            both(&BufferError::Unwritable("disk full".to_owned())),
            expected(
                ErrorCode::IoError,
                "The buffer could not be written.",
                "Le tampon n'a pas pu être écrit.",
            )
        );
    }
}
