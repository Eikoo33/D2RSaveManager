//! Messages of the refusals of the item move: a refused request (`BAD_REQUEST`) and a refused
//! move, each with its code. They give the reason only, never the name of the item, which the
//! interface gives, except a limited unique charm, named because the charm the inventory
//! already holds is another item; the technical details (paths of the store, errors of the
//! graft) stay in the logs.

use d2r_core::game_mode::GameMode;
use d2r_core::placement::Refusal;
use d2r_core::placement::equipment::EquipRefusal;
use d2r_core::scan_labels::slot_name;
use d2r_core::translations::{text, text_counted, text_with};
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use d2r_game_data::string_table::StringTable;
use d2r_game_data::uniques_and_sets::UniquesAndSets;

use crate::error_messages::{
    ErrorCode, ErrorReport, ToErrorReport, bad_request, error, io_error, not_found, owned,
    read_error_message,
};
use crate::item_move::move_answer::reserved_for_class;
use crate::item_move::move_request::InvalidMoveRequest;
use crate::item_move::move_service::{ItemMoveError, RefusedSource, Target};
use crate::item_move::save_rewrite::RewriteError;
use crate::save_files::file_name;

impl ToErrorReport for ItemMoveError {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        let message = |key| owned(language, key);
        match self {
            ItemMoveError::GameRunning => error(
                ErrorCode::GameRunning,
                message("error.itemMove.gameRunning"),
            ),
            ItemMoveError::CharacterNotFound(owner) => not_found(text_with(
                language,
                "error.notFound.character",
                &[("name", &owner.name)],
            )),
            ItemMoveError::StashNotFound(owner) => not_found(text_with(
                language,
                "error.itemMove.stashNotFound",
                &[("name", &owner.name)],
            )),
            ItemMoveError::TargetNotInSave(Target::StashTab { .. }) => {
                bad_request(message("error.itemMove.target.notInCharacter"))
            }
            ItemMoveError::TargetNotInSave(_) => {
                bad_request(message("error.itemMove.target.notInStash"))
            }
            ItemMoveError::NoSuchTab(number) => not_found(text_with(
                language,
                "error.itemMove.noSuchTab",
                &[("number", number)],
            )),
            ItemMoveError::Store(_) => io_error(message("error.itemMove.storeFailed")),
            ItemMoveError::Unreadable { file, error: cause } => error(
                ErrorCode::SaveUnreadable,
                text_with(
                    language,
                    "error.itemMove.unreadable",
                    &[
                        ("file", &file_name(file)),
                        ("reason", &read_error_message(cause, language)),
                    ],
                ),
            ),
            ItemMoveError::ItemNotFound(_) | ItemMoveError::UnknownItem(_) => {
                not_found(message("error.itemMove.itemNotFound"))
            }
            ItemMoveError::SourceNotAllowed(source) => {
                error(ErrorCode::SourceNotAllowed, message(source_key(*source)))
            }
            ItemMoveError::DifferentGameMode {
                origin,
                destination,
            } => error(
                ErrorCode::DifferentGameMode,
                text_with(
                    language,
                    "error.itemMove.differentGameMode",
                    &[
                        ("origin", &mode_label(*origin, language)),
                        ("destination", &mode_label(*destination, language)),
                    ],
                ),
            ),
            ItemMoveError::DeadHardcoreCharacter(owner) => {
                dead_hardcore_character(&owner.name, language)
            }
            ItemMoveError::VersionMismatch {
                source_version,
                destination,
            } => error(
                ErrorCode::VersionMismatch,
                text_with(
                    language,
                    "error.itemMove.versionMismatch",
                    &[("source", source_version), ("destination", destination)],
                ),
            ),
            ItemMoveError::UnknownSize => error(
                ErrorCode::UnknownSize,
                message("error.itemMove.unknownSize"),
            ),
            ItemMoveError::CubeLeavesCharacter => error(
                ErrorCode::CubeLeavesCharacter,
                message("error.itemMove.cube.leavesCharacter"),
            ),
            ItemMoveError::CubeIntoItself => error(
                ErrorCode::CubeIntoItself,
                message("error.itemMove.cube.intoItself"),
            ),
            ItemMoveError::HiddenItemToSharedStash => error(
                ErrorCode::HiddenItemToSharedStash,
                message("error.itemMove.hiddenItem.toSharedStash"),
            ),
            ItemMoveError::CompactItemStaysInFile => error(
                ErrorCode::CompactItemStaysInFile,
                message("error.itemMove.compactItem"),
            ),
            ItemMoveError::NoCube => error(ErrorCode::NoCube, message("error.itemMove.noCube")),
            ItemMoveError::UniqueCharmAlreadyInInventory(unique, kind) => error(
                ErrorCode::UniqueCharmAlreadyInInventory,
                text_with(
                    language,
                    "error.itemMove.uniqueCharmAlreadyInInventory",
                    &[("name", &unique_name(*kind, *unique, language))],
                ),
            ),
            ItemMoveError::NoRoom => error(ErrorCode::NoRoom, message("error.itemMove.noRoom")),
            ItemMoveError::Cell(refusal) => error(
                ErrorCode::CellRefused,
                message(match refusal {
                    Refusal::OutsideGrid => "error.itemMove.cell.outsideGrid",
                    Refusal::Occupied => "error.itemMove.cell.occupied",
                }),
            ),
            ItemMoveError::Equip(refusal) => {
                error(ErrorCode::EquipRefused, equip_message(refusal, language))
            }
            ItemMoveError::ItemChanged(_) => {
                error(ErrorCode::ItemChanged, message("error.itemMove.changed"))
            }
            ItemMoveError::Graft(_)
            | ItemMoveError::StashGraft(_)
            | ItemMoveError::RewriteCheckFailed { .. } => {
                error(ErrorCode::MoveFailed, message("error.itemMove.failed"))
            }
            ItemMoveError::Rewrite(RewriteError::Failed { .. }) => {
                io_error(message("error.itemMove.rewriteFailed"))
            }
            ItemMoveError::Rewrite(RewriteError::RollbackFailed { not_restored, .. }) => {
                let copies: Vec<String> = not_restored
                    .iter()
                    .map(|file| file.safety_copy.display().to_string())
                    .collect();
                io_error(text_counted(
                    language,
                    "error.itemMove.rollbackFailed",
                    copies.len(),
                    &[("files", &copies.join(", "))],
                ))
            }
        }
    }
}

/// The refusal of a move from or to the dead hardcore character `name`, in `language`.
pub(super) fn dead_hardcore_character(name: &str, language: Language) -> ErrorReport {
    error(
        ErrorCode::DeadHardcoreCharacter,
        text_with(
            language,
            "error.itemMove.deadHardcoreCharacter",
            &[("name", &name)],
        ),
    )
}

/// Name of the game mode `mode` in `language`: its kind of game, softcore or hardcore; for
/// none, an unknown mode.
fn mode_label(mode: Option<GameMode>, language: Language) -> String {
    let Some(mode) = mode else {
        return owned(language, "gameMode.unknown");
    };
    let kind = text(
        language,
        match mode.game_kind {
            GameKind::Expansion => "gameMode.kind.expansion",
            GameKind::Warlock => "gameMode.kind.rotw",
        },
    );
    let key = if mode.hardcore {
        "gameMode.hardcore"
    } else {
        "gameMode.softcore"
    };
    text_with(language, key, &[("kind", &kind)])
}

/// Name of the unique item `row` of `uniqueitems.txt` of the kind of game `kind`, one of the
/// tables, in `language`.
fn unique_name(kind: GameKind, row: u16, language: Language) -> String {
    let unique = UniquesAndSets::game(kind)
        .unique(row)
        .expect("a unique of the tables");
    StringTable::game()
        .get(&unique.name_key, language)
        .to_owned()
}

/// Key of the message of a source the move refuses.
pub(super) fn source_key(source: RefusedSource) -> &'static str {
    match source {
        RefusedSource::Mode(_) | RefusedSource::Elsewhere => "error.itemMove.source.place",
        RefusedSource::Corpse => "error.itemMove.source.corpse",
        RefusedSource::Golem => "error.itemMove.source.golem",
        RefusedSource::MaterialsTab => "error.itemMove.source.materialsTab",
    }
}

/// Message of a refused equipment, in `language`.
fn equip_message(refusal: &EquipRefusal, language: Language) -> String {
    let key = match refusal {
        EquipRefusal::WrongSlot { accepted } => {
            let slots: Vec<&str> = accepted
                .iter()
                .map(|&slot| slot_name(slot as u8, language))
                .collect();
            return text_with(
                language,
                "error.itemMove.equip.wrongSlot",
                &[("slots", &slots.join(", "))],
            );
        }
        EquipRefusal::ClassRestricted { required_class_id } => {
            return reserved_for_class(*required_class_id, language);
        }
        EquipRefusal::UnknownItem => "error.itemMove.equip.unknownItem",
        EquipRefusal::NotEquippable => "error.itemMove.equip.notEquippable",
        EquipRefusal::SlotTaken => "error.itemMove.equip.slotTaken",
        EquipRefusal::NeedsBothHands => "error.itemMove.equip.needsBothHands",
        EquipRefusal::OnlyAGrimoire => "error.itemMove.equip.onlyAGrimoire",
        EquipRefusal::TwoWeaponsNotAllowed => "error.itemMove.equip.twoWeaponsNotAllowed",
        EquipRefusal::QuiverMismatch => "error.itemMove.equip.quiverMismatch",
        EquipRefusal::NoMercenary => "error.itemMove.equip.noMercenary",
        EquipRefusal::UnknownMercenary => "error.itemMove.equip.unknownMercenary",
        EquipRefusal::NotAMercenarySlot => "error.itemMove.equip.notAMercenarySlot",
        EquipRefusal::MercenaryCannotUse => "error.itemMove.equip.mercenaryCannotUse",
    };
    owned(language, key)
}

impl ToErrorReport for InvalidMoveRequest {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        let with_value =
            |key, value: &dyn std::fmt::Display| text_with(language, key, &[("value", value)]);
        bad_request(match self {
            InvalidMoveRequest::ItemId(value) => with_value("error.itemMove.request.itemId", value),
            InvalidMoveRequest::ContentHash(value) => {
                with_value("error.itemMove.request.contentHash", value)
            }
            InvalidMoveRequest::Owner(value) => with_value("error.itemMove.request.owner", value),
            InvalidMoveRequest::Place(value) => with_value("error.itemMove.request.place", value),
            InvalidMoveRequest::Slot(value) => with_value("error.itemMove.request.slot", value),
            InvalidMoveRequest::SlotNotAllowed(field) => text_with(
                language,
                "error.itemMove.request.slotNotAllowed",
                &[("field", field)],
            ),
            InvalidMoveRequest::CellNotAllowed(field) => text_with(
                language,
                "error.itemMove.request.cellNotAllowed",
                &[("field", field)],
            ),
            InvalidMoveRequest::EmptySeries => {
                owned(language, "error.itemMove.request.emptySeries")
            }
            InvalidMoveRequest::Reference(value) => {
                with_value("error.itemMove.request.reference", value)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::game_kind::GameKind;
    use d2r_test_tag::tag;
    use std::path::PathBuf;

    use d2r_core::game_mode::GameMode;
    use d2r_core::placement::Refusal;
    use d2r_core::placement::equipment::{EquipRefusal, Slot, Wearer};
    use d2r_game_data::game_kind::GameKind::{Expansion, Warlock};
    use d2r_game_data::language::Language::{En, Fr};
    use d2r_save::error::ReadError;
    use d2r_save::graft::{GraftError, ListKind};
    use d2r_save::item::Mode;
    use d2r_save::item_position::StoragePage;
    use d2r_save::stash_graft::StashGraftError;

    use crate::error_messages::{ErrorCode, ErrorReport, ToErrorReport};
    use crate::item_move::move_request::InvalidMoveRequest;
    use crate::item_move::move_service::{ItemMoveError, RefusedSource, Target};
    use crate::item_move::save_rewrite::{NotRestored, RewriteError, RewriteStep};
    use crate::save_store::SaveStoreError;
    use crate::scan::item_id::{ItemId, OwnerId};

    /// The error in English and in French.
    fn both(error: &impl ToErrorReport) -> [ErrorReport; 2] {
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

    /// A failure of the store reading `file`.
    fn locked(file: &str) -> SaveStoreError {
        SaveStoreError::Unreadable {
            file: PathBuf::from(file),
            reason: "locked".to_owned(),
        }
    }

    #[tag(unit)]
    #[test]
    fn a_move_is_refused_while_the_game_runs_with_its_own_code() {
        assert_eq!(
            both(&ItemMoveError::GameRunning),
            expected(
                ErrorCode::GameRunning,
                "Diablo II: Resurrected is running. Quit the game before moving items \
                 (otherwise it may overwrite the files).",
                "Diablo II: Resurrected est lancé. Quittez le jeu avant de déplacer des objets \
                 (sinon il risque de réécrire les fichiers).",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_owner_item_or_tab_is_not_found() {
        assert_eq!(
            both(&ItemMoveError::CharacterNotFound(owner(
                "Archive", "Nobody"
            ))),
            expected(
                ErrorCode::NotFound,
                "Character not found: Nobody",
                "Personnage introuvable : Nobody",
            )
        );
        assert_eq!(
            both(&ItemMoveError::StashNotFound(owner("", "Nope.d2i"))),
            expected(
                ErrorCode::NotFound,
                "Shared stash not found: Nope.d2i",
                "Coffre partagé introuvable : Nope.d2i",
            )
        );
        let item = ItemId {
            owner: owner("", "Eikar"),
            number: 99,
        };
        assert_eq!(
            both(&ItemMoveError::ItemNotFound(item)),
            expected(
                ErrorCode::NotFound,
                "Item not found in the save.",
                "Objet introuvable dans la sauvegarde.",
            )
        );
        assert_eq!(
            both(&ItemMoveError::NoSuchTab(7)),
            expected(
                ErrorCode::NotFound,
                "The shared stash has no tab 7.",
                "Le coffre partagé n'a pas d'onglet 7.",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_place_the_save_does_not_have_is_a_bad_request() {
        let in_stash = expected(
            ErrorCode::BadRequest,
            "A shared stash only has tabs (stash-tab-<n>).",
            "Un coffre partagé n'a que des onglets (stash-tab-<n>).",
        );
        let grid = Target::Grid {
            page: StoragePage::Inventory,
            cell: None,
        };
        let equip = Target::Equip {
            wearer: Wearer::Mercenary,
            slot: Slot::Head,
        };
        for target in [grid, equip] {
            assert_eq!(
                both(&ItemMoveError::TargetNotInSave(target)),
                in_stash,
                "{target:?}"
            );
        }
        assert_eq!(
            both(&ItemMoveError::TargetNotInSave(Target::StashTab {
                tab: 1,
                cell: None
            })),
            expected(
                ErrorCode::BadRequest,
                "A character has no shared stash tab.",
                "Un personnage n'a pas d'onglet de coffre partagé.",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_save_that_cannot_be_read_entirely_gives_its_file_name_and_its_read_error() {
        let error = ItemMoveError::Unreadable {
            file: PathBuf::from(r"C:\saves\Archive\Eikar.d2s"),
            error: ReadError::UnknownStat { id: 510 },
        };
        assert_eq!(
            both(&error),
            expected(
                ErrorCode::SaveUnreadable,
                "The save Eikar.d2s cannot be read entirely: Unknown stat: 510",
                "La sauvegarde Eikar.d2s ne peut pas être lue entièrement : Statistique \
                 inconnue : 510",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_failure_of_the_store_is_an_input_output_error_without_its_technical_detail() {
        assert_eq!(
            both(&ItemMoveError::Store(locked(r"C:\saves\Eikar.d2s"))),
            expected(
                ErrorCode::IoError,
                "The saves could not be read.",
                "Les sauvegardes n'ont pas pu être lues.",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_source_the_move_refuses_says_why() {
        let place = expected(
            ErrorCode::SourceNotAllowed,
            "An item moves only from the inventory, the personal stash, the cube, the \
             equipment or a tab of a shared stash.",
            "Un objet ne se déplace que depuis l'inventaire, le coffre personnel, le cube, \
             l'équipement ou un onglet d'un coffre partagé.",
        );
        for source in [
            RefusedSource::Mode(Mode::Belt),
            RefusedSource::Mode(Mode::Cursor),
            RefusedSource::Elsewhere,
        ] {
            assert_eq!(
                both(&ItemMoveError::SourceNotAllowed(source)),
                place,
                "{source:?}"
            );
        }
        let cases = [
            (
                RefusedSource::Corpse,
                "An item of a corpse cannot be moved.",
                "Un objet d'un cadavre ne peut pas être déplacé.",
            ),
            (
                RefusedSource::Golem,
                "The item of the iron golem cannot be moved.",
                "L'objet du golem de fer ne peut pas être déplacé.",
            ),
            (
                RefusedSource::MaterialsTab,
                "A stack of the materials tab cannot be moved.",
                "Une pile de l'onglet des matériaux ne peut pas être déplacée.",
            ),
        ];
        for (source, english, french) in cases {
            assert_eq!(
                both(&ItemMoveError::SourceNotAllowed(source)),
                expected(ErrorCode::SourceNotAllowed, english, french),
                "{source:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn saves_of_different_versions_give_both_versions() {
        let error = ItemMoveError::VersionMismatch {
            source_version: 97,
            destination: 105,
        };
        assert_eq!(
            both(&error),
            expected(
                ErrorCode::VersionMismatch,
                "The two saves are of different versions (97 and 105): the item cannot go \
                 from one to the other.",
                "Les deux sauvegardes sont de versions différentes (97 et 105) : l'objet ne \
                 peut pas passer de l'une à l'autre.",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn saves_of_different_game_modes_give_both_modes() {
        let cases = [
            (
                (GameMode::new(Warlock, false), GameMode::new(Warlock, true)),
                (
                    "Reign of the Warlock, softcore and Reign of the Warlock, hardcore",
                    "Reign of the Warlock, softcore et Reign of the Warlock, hardcore",
                ),
            ),
            (
                (
                    GameMode::new(Expansion, true),
                    GameMode::new(Warlock, false),
                ),
                (
                    "Expansion, hardcore and Reign of the Warlock, softcore",
                    "Expansion, hardcore et Reign of the Warlock, softcore",
                ),
            ),
        ];
        for ((origin, destination), (english, french)) in cases {
            let error = ItemMoveError::DifferentGameMode {
                origin: Some(origin),
                destination: Some(destination),
            };
            assert_eq!(
                both(&error),
                expected(
                    ErrorCode::DifferentGameMode,
                    &format!(
                        "The two saves are of different game modes ({english}): the game never \
                         lets an item go from one mode to the other."
                    ),
                    &format!(
                        "Les deux sauvegardes sont de modes de jeu différents ({french}) : le jeu \
                         ne laisse jamais un objet passer d'un mode à l'autre."
                    ),
                )
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_save_of_no_known_game_mode_is_named_as_such() {
        let error = ItemMoveError::DifferentGameMode {
            origin: None,
            destination: Some(GameMode::new(Warlock, false)),
        };
        assert_eq!(
            both(&error),
            expected(
                ErrorCode::DifferentGameMode,
                "The two saves are of different game modes (unknown mode and Reign of the \
                 Warlock, softcore): the game never lets an item go from one mode to the other.",
                "Les deux sauvegardes sont de modes de jeu différents (mode inconnu et Reign of \
                 the Warlock, softcore) : le jeu ne laisse jamais un objet passer d'un mode à \
                 l'autre.",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_dead_hardcore_character_is_named() {
        let error = ItemMoveError::DeadHardcoreCharacter(owner("Archive", "Azula"));
        assert_eq!(
            both(&error),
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
    fn the_refusals_of_a_grid_have_their_own_codes() {
        let cases = [
            (
                ItemMoveError::UnknownSize,
                ErrorCode::UnknownSize,
                "The size of this item is unknown: it cannot be placed in a grid.",
                "La taille de cet objet est inconnue : il ne peut pas être placé dans une \
                 grille.",
            ),
            (
                ItemMoveError::CubeLeavesCharacter,
                ErrorCode::CubeLeavesCharacter,
                "The Horadric Cube cannot leave its character: only its inventory or its \
                 personal stash.",
                "Le Cube horadrique ne peut pas quitter son personnage : seulement son \
                 inventaire ou son coffre personnel.",
            ),
            (
                ItemMoveError::CubeIntoItself,
                ErrorCode::CubeIntoItself,
                "The Horadric Cube cannot be put into itself.",
                "Le Cube horadrique ne peut pas être placé dans lui-même.",
            ),
            (
                ItemMoveError::CompactItemStaysInFile,
                ErrorCode::CompactItemStaysInFile,
                "The item cannot be moved out of its character.",
                "L'objet n'est pas déplaçable hors du personnage.",
            ),
            (
                ItemMoveError::HiddenItemToSharedStash,
                ErrorCode::HiddenItemToSharedStash,
                "This item cannot go to a shared stash while the miscellaneous items are hidden \
                 from the lists (see the settings): only to the inventory, the personal stash, \
                 the cube or the equipment of a character.",
                "Cet objet ne peut pas aller dans un coffre partagé tant que les objets divers \
                 sont masqués des listes (voir les réglages) : seulement dans l'inventaire, le \
                 coffre personnel, le cube ou l'équipement d'un personnage.",
            ),
            (
                ItemMoveError::NoCube,
                ErrorCode::NoCube,
                "The character has no Horadric Cube.",
                "Le personnage n'a pas de Cube horadrique.",
            ),
            (
                ItemMoveError::UniqueCharmAlreadyInInventory(359, GameKind::Warlock),
                ErrorCode::UniqueCharmAlreadyInInventory,
                "Only one charm of this kind per inventory: this character already has “Gheed's Fortune”.",
                "Un seul charme de ce type par inventaire : ce personnage a déjà « Fortune de Gheed ».",
            ),
            (
                ItemMoveError::UniqueCharmAlreadyInInventory(381, GameKind::Warlock),
                ErrorCode::UniqueCharmAlreadyInInventory,
                "Only one charm of this kind per inventory: this character already has “Annihilus”.",
                "Un seul charme de ce type par inventaire : ce personnage a déjà « Annihilus ».",
            ),
            (
                ItemMoveError::UniqueCharmAlreadyInInventory(400, GameKind::Warlock),
                ErrorCode::UniqueCharmAlreadyInInventory,
                "Only one charm of this kind per inventory: this character already has “Hellfire Torch”.",
                "Un seul charme de ce type par inventaire : ce personnage a déjà « Torche des flammes infernales ».",
            ),
            (
                ItemMoveError::UniqueCharmAlreadyInInventory(427, GameKind::Warlock),
                ErrorCode::UniqueCharmAlreadyInInventory,
                "Only one charm of this kind per inventory: this character already has “Renewed Cold Rupture”.",
                "Un seul charme de ce type par inventaire : ce personnage a déjà « Rupture glaciale renouvelée ».",
            ),
            (
                ItemMoveError::UniqueCharmAlreadyInInventory(437, GameKind::Warlock),
                ErrorCode::UniqueCharmAlreadyInInventory,
                "Only one charm of this kind per inventory: this character already has “Renewed Black Cleft”.",
                "Un seul charme de ce type par inventaire : ce personnage a déjà « Fente noire renouvelée ».",
            ),
            (
                ItemMoveError::NoRoom,
                ErrorCode::NoRoom,
                "Not enough room for this item at this place.",
                "Pas assez de place pour cet objet à cet endroit.",
            ),
            (
                ItemMoveError::Cell(Refusal::OutsideGrid),
                ErrorCode::CellRefused,
                "From this cell, the item would go beyond the grid.",
                "Depuis cette case, l'objet dépasserait de la grille.",
            ),
            (
                ItemMoveError::Cell(Refusal::Occupied),
                ErrorCode::CellRefused,
                "The item would cover a taken cell.",
                "L'objet recouvrirait une case occupée.",
            ),
        ];
        for (error, code, english, french) in cases {
            assert_eq!(both(&error), expected(code, english, french), "{error:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_refused_equipment_says_why() {
        let cases = [
            (
                EquipRefusal::UnknownItem,
                "The base of this item is unknown.",
                "La base de cet objet est inconnue.",
            ),
            (
                EquipRefusal::NotEquippable,
                "This item cannot be equipped.",
                "Cet objet ne peut pas être équipé.",
            ),
            (
                EquipRefusal::WrongSlot {
                    accepted: vec![Slot::RightHand, Slot::LeftHand],
                },
                "This slot does not take this item, which goes on: Right hand, Left hand.",
                "Cet emplacement n'accepte pas cet objet, qui va sur : Main droite, Main \
                 gauche.",
            ),
            (
                EquipRefusal::SlotTaken,
                "This slot already holds an item.",
                "Cet emplacement contient déjà un objet.",
            ),
            (
                EquipRefusal::NeedsBothHands,
                "A two-handed weapon needs the other hand free.",
                "Une arme à deux mains demande l'autre main libre.",
            ),
            (
                EquipRefusal::OnlyAGrimoire,
                "With a two-handed weapon, a Warlock can only hold a grimoire in the other hand.",
                "Avec une arme à deux mains, un démoniste ne peut tenir qu'un grimoire dans \
                 l'autre main.",
            ),
            (
                EquipRefusal::TwoWeaponsNotAllowed,
                "Only a barbarian holds two weapons, and only an assassin two claws.",
                "Seul un barbare tient deux armes, et seule une assassine deux griffes.",
            ),
            (
                EquipRefusal::QuiverMismatch,
                "Arrows go with a bow, bolts with a crossbow.",
                "Les flèches vont avec un arc, les carreaux avec une arbalète.",
            ),
            (
                EquipRefusal::NoMercenary,
                "The character has no mercenary.",
                "Le personnage n'a pas de mercenaire.",
            ),
            (
                EquipRefusal::UnknownMercenary,
                "The mercenary of this character is unknown.",
                "Le mercenaire de ce personnage est inconnu.",
            ),
            (
                EquipRefusal::NotAMercenarySlot,
                "The mercenary does not use this slot.",
                "Le mercenaire n'utilise pas cet emplacement.",
            ),
            (
                EquipRefusal::MercenaryCannotUse,
                "The mercenary cannot use this item.",
                "Le mercenaire ne peut pas utiliser cet objet.",
            ),
            (
                EquipRefusal::ClassRestricted {
                    required_class_id: 4,
                },
                "Reserved for the Barbarian class.",
                "Réservé à la classe Barbare.",
            ),
        ];
        for (refusal, english, french) in cases {
            let error = ItemMoveError::Equip(refusal);
            assert_eq!(
                both(&error),
                expected(ErrorCode::EquipRefused, english, french),
                "{error:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn an_item_that_changed_since_it_was_seen_asks_for_a_rescan() {
        let item = ItemId {
            owner: owner("", "Eikar"),
            number: 3,
        };
        assert_eq!(
            both(&ItemMoveError::ItemChanged(item)),
            expected(
                ErrorCode::ItemChanged,
                "The item changed since it was shown: rescan the saves, then try again.",
                "L'objet a changé depuis son affichage : relancez un scan, puis réessayez.",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_graft_that_fails_is_a_failed_move_that_changed_nothing() {
        let failed = expected(
            ErrorCode::MoveFailed,
            "The move failed; no save was changed.",
            "Le déplacement a échoué ; aucune sauvegarde n'a été modifiée.",
        );
        for error in [
            ItemMoveError::Graft(GraftError::NoList(ListKind::Mercenary)),
            ItemMoveError::StashGraft(StashGraftError::NoTab(3)),
            ItemMoveError::RewriteCheckFailed {
                file: PathBuf::from(r"C:\saves\Eikar.d2s"),
            },
        ] {
            assert_eq!(both(&error), failed, "{error:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_rewrite_that_fails_is_an_input_output_error_that_changed_nothing() {
        let error = ItemMoveError::Rewrite(RewriteError::Failed {
            step: RewriteStep::SafetyCopy,
            file: PathBuf::from(r"C:\saves\Eikar.d2s"),
            cause: locked(r"C:\saves\Eikar.d2s"),
        });
        assert_eq!(
            both(&error),
            expected(
                ErrorCode::IoError,
                "The saves could not be rewritten; no save was changed.",
                "Les sauvegardes n'ont pas pu être réécrites ; aucune sauvegarde n'a été \
                 modifiée.",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_rewrite_that_could_not_be_put_back_names_the_safety_copies_that_hold_the_originals() {
        let not_restored = |file: &str| NotRestored {
            file: PathBuf::from(file),
            safety_copy: PathBuf::from(format!("{file}.bak")),
            reason: locked(file),
        };
        let error = |files: &[&str]| {
            ItemMoveError::Rewrite(RewriteError::RollbackFailed {
                file: PathBuf::from(r"C:\saves\Lydia.d2s"),
                cause: locked(r"C:\saves\Lydia.d2s"),
                not_restored: files.iter().map(|file| not_restored(file)).collect(),
            })
        };
        assert_eq!(
            both(&error(&[r"C:\saves\Eikar.d2s", r"C:\saves\Shared.d2i"])),
            expected(
                ErrorCode::IoError,
                r"The move was interrupted and some saves keep their new content; their original is in their safety copy: C:\saves\Eikar.d2s.bak, C:\saves\Shared.d2i.bak",
                r"Le déplacement a été interrompu et des sauvegardes gardent leur nouveau contenu ; leur original est dans leur copie de sécurité : C:\saves\Eikar.d2s.bak, C:\saves\Shared.d2i.bak",
            )
        );
        assert_eq!(
            both(&error(&[r"C:\saves\Eikar.d2s"])),
            expected(
                ErrorCode::IoError,
                r"The move was interrupted and one save keeps its new content; its original is in its safety copy: C:\saves\Eikar.d2s.bak",
                r"Le déplacement a été interrompu et une sauvegarde garde son nouveau contenu ; son original est dans sa copie de sécurité : C:\saves\Eikar.d2s.bak",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn an_invalid_field_of_a_request_is_a_bad_request_naming_its_value() {
        let cases = [
            (
                InvalidMoveRequest::ItemId("abc".to_owned()),
                "Invalid item identifier: 'abc' (<folder>/<name>#<number> expected)",
                "Identifiant d'objet invalide : 'abc' (<dossier>/<nom>#<numéro> attendu)",
            ),
            (
                InvalidMoveRequest::ContentHash("xyz".to_owned()),
                "Invalid content hash: 'xyz' (16 hexadecimal digits expected)",
                "Empreinte invalide : 'xyz' (16 chiffres hexadécimaux attendus)",
            ),
            (
                InvalidMoveRequest::Owner("Eikar".to_owned()),
                "Invalid owner: 'Eikar' (<folder>/<name> expected)",
                "Propriétaire invalide : 'Eikar' (<dossier>/<nom> attendu)",
            ),
            (
                InvalidMoveRequest::Place("belt".to_owned()),
                "Invalid place: 'belt' (inventory, stash, cube, equipped, mercenary or \
                 stash-tab-<n> expected)",
                "Lieu invalide : 'belt' (inventory, stash, cube, equipped, mercenary ou \
                 stash-tab-<n> attendu)",
            ),
            (
                InvalidMoveRequest::Slot(13),
                "Invalid slot: 13 (1 to 12 expected)",
                "Emplacement invalide : 13 (1 à 12 attendu)",
            ),
            (
                InvalidMoveRequest::SlotNotAllowed("items[1].slot".to_owned()),
                "A grid or a tab has no slot: items[1].slot is only for equipped and \
                 mercenary.",
                "Une grille ou un onglet n'a pas d'emplacement : items[1].slot ne sert \
                 qu'à equipped et mercenary.",
            ),
            (
                InvalidMoveRequest::Reference("nope".to_owned()),
                "Invalid buffer reference: 'nope' \
                 (<folder>/<file>|<list>|<start>-<end>|<identifier>|<hash> expected)",
                "Référence du tampon invalide : 'nope' \
                 (<dossier>/<fichier>|<liste>|<début>-<fin>|<identifiant>|<empreinte> attendu)",
            ),
            (
                InvalidMoveRequest::CellNotAllowed("destination.cell".to_owned()),
                "An equipment slot has no cell: destination.cell is only for a grid or a tab.",
                "Un emplacement d'équipement n'a pas de case : destination.cell ne sert qu'à \
                 une grille ou un onglet.",
            ),
            (
                InvalidMoveRequest::EmptySeries,
                "The series names no item: items must name at least one item.",
                "La série ne nomme aucun objet : items doit nommer au moins un objet.",
            ),
        ];
        for (error, english, french) in cases {
            assert_eq!(
                both(&error),
                expected(ErrorCode::BadRequest, english, french),
                "{error:?}"
            );
        }
    }
}
