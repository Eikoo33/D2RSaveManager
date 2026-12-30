//! Messages of the refusals of the favourite lists, each with its code. The technical details
//! (files of the store, reason of a failed read or write) stay in the logs.

use d2r_core::save_files::WindowsNameError;
use d2r_core::translations::text_with;
use d2r_game_data::language::Language;

use crate::error_messages::{
    ErrorCode, ErrorReport, ToErrorReport, bad_request, error, io_error, not_found, owned,
};
use crate::favourites::favourites_service::FavouritesError;

impl ToErrorReport for FavouritesError {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        let with_name = |key, name: &String| text_with(language, key, &[("name", name)]);
        match self {
            FavouritesError::InvalidName(name) => bad_request(list_name_message(name, language)),
            FavouritesError::ListExists { name } => error(
                ErrorCode::FavouriteListExists,
                with_name("error.favourites.listExists", name),
            ),
            FavouritesError::ListNotFound { name } => {
                not_found(with_name("error.favourites.listNotFound", name))
            }
            FavouritesError::EntryNotFound => {
                not_found(owned(language, "error.favourites.entryNotFound"))
            }
            FavouritesError::ItemNotFound => {
                not_found(owned(language, "error.itemMove.itemNotFound"))
            }
            FavouritesError::CompactItem => error(
                ErrorCode::CompactItemNotFavourite,
                owned(language, "error.favourites.compactItem"),
            ),
            FavouritesError::HiddenItem => error(
                ErrorCode::HiddenItemNotFavourite,
                owned(language, "error.favourites.hiddenItem"),
            ),
            FavouritesError::Unreadable(_) => {
                io_error(owned(language, "error.favourites.unreadable"))
            }
            FavouritesError::Unwritable(_) => {
                io_error(owned(language, "error.favourites.unwritable"))
            }
            FavouritesError::Buffer(error) => error.to_error_report(language),
        }
    }
}

/// Message of an invalid list name: the rules are the Windows rules of a file name.
fn list_name_message(error: &WindowsNameError, language: Language) -> String {
    let with_name = |key, name: &String| text_with(language, key, &[("name", name)]);
    match error {
        WindowsNameError::Empty => owned(language, "error.favourites.nameEmpty"),
        WindowsNameError::Invalid { name } => with_name("error.favourites.nameInvalid", name),
        WindowsNameError::Reserved { name } => with_name("error.folderName.reserved", name),
    }
}

#[cfg(test)]
mod tests {
    use d2r_core::save_files::WindowsNameError;
    use d2r_game_data::language::Language::{En, Fr};
    use d2r_test_tag::tag;

    use crate::error_messages::{ErrorCode, ErrorReport, ToErrorReport};
    use crate::favourites::favourites_service::FavouritesError;
    use crate::item_move::buffer::BufferError;

    /// The error in English and in French.
    fn both(error: &FavouritesError) -> [ErrorReport; 2] {
        [En, Fr].map(|language| error.to_error_report(language))
    }

    /// `code` with the English then the French message.
    fn expected(code: ErrorCode, english: &str, french: &str) -> [ErrorReport; 2] {
        [english, french].map(|message| ErrorReport {
            code,
            message: message.to_owned(),
        })
    }

    #[tag(unit)]
    #[test]
    fn a_name_already_taken_is_refused_with_its_own_code() {
        assert_eq!(
            both(&FavouritesError::ListExists {
                name: "Runes".to_owned()
            }),
            expected(
                ErrorCode::FavouriteListExists,
                "A list named “Runes” already exists.",
                "Une liste nommée « Runes » existe déjà.",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_list_or_item_is_not_found() {
        assert_eq!(
            both(&FavouritesError::ListNotFound {
                name: "Runes".to_owned()
            }),
            expected(
                ErrorCode::NotFound,
                "List not found: Runes",
                "Liste introuvable : Runes",
            )
        );
        assert_eq!(
            both(&FavouritesError::EntryNotFound),
            expected(
                ErrorCode::NotFound,
                "This item is not in the list.",
                "Cet objet n'est pas dans la liste.",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_that_cannot_be_a_favourite_is_refused_with_its_own_code() {
        assert_eq!(
            both(&FavouritesError::ItemNotFound),
            expected(
                ErrorCode::NotFound,
                "Item not found in the save.",
                "Objet introuvable dans la sauvegarde.",
            )
        );
        assert_eq!(
            both(&FavouritesError::CompactItem),
            expected(
                ErrorCode::CompactItemNotFavourite,
                "This item cannot be a favourite: it has no identifier of its own in the game \
                 (runes, gems and other compact items).",
                "Cet objet ne peut pas être un favori : il n'a pas d'identifiant propre dans le \
                 jeu (runes, gemmes et autres objets compacts).",
            )
        );
        assert_eq!(
            both(&FavouritesError::HiddenItem),
            expected(
                ErrorCode::HiddenItemNotFavourite,
                "This item cannot be a favourite while the miscellaneous items are hidden from \
                 the lists (see the settings).",
                "Cet objet ne peut pas être un favori tant que les objets divers sont masqués \
                 des listes (voir les réglages).",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn an_invalid_name_is_a_bad_request_naming_the_rule() {
        let name = || "a/b".to_owned();
        let cases = [
            (
                WindowsNameError::Empty,
                "Empty list name",
                "Nom de liste vide",
            ),
            (
                WindowsNameError::Invalid { name: name() },
                "Invalid list name: “a/b”",
                "Nom de liste invalide : « a/b »",
            ),
            (
                WindowsNameError::Reserved { name: name() },
                "Name reserved by Windows: “a/b”",
                "Nom réservé par Windows : « a/b »",
            ),
        ];
        for (error, english, french) in cases {
            assert_eq!(
                both(&FavouritesError::InvalidName(error)),
                expected(ErrorCode::BadRequest, english, french)
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_failure_of_the_disk_is_an_input_output_error_without_its_detail() {
        assert_eq!(
            both(&FavouritesError::Unreadable("access denied".to_owned())),
            expected(
                ErrorCode::IoError,
                "The favourite lists could not be read.",
                "Les listes de favoris n'ont pas pu être lues.",
            )
        );
        assert_eq!(
            both(&FavouritesError::Unwritable("disk full".to_owned())),
            expected(
                ErrorCode::IoError,
                "The favourite list could not be written.",
                "La liste de favoris n'a pas pu être écrite.",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_failure_of_the_buffer_is_reported_as_the_buffer_reports_it() {
        assert_eq!(
            both(&FavouritesError::Buffer(BufferError::Unwritable(
                "disk full".to_owned()
            ))),
            expected(
                ErrorCode::IoError,
                "The buffer could not be written.",
                "Le tampon n'a pas pu être écrit.",
            )
        );
    }
}
