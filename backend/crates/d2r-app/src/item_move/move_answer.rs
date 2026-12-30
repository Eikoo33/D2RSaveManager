//! The answer of the item move (`MovePreview` of the API): where the item goes, in the format
//! of `ItemRecord`, and the warnings of an equipment, in the interface language.

use d2r_core::placement::equipment::{EquipWarning, Wearer};
use d2r_core::scan_labels::Location;
use d2r_core::translations::text_with;
use d2r_game_data::language::Language;
use d2r_game_data::skills_and_classes::class_name;
use d2r_game_data::string_table::StringTable;
use d2r_save::item_position::Placement;
use serde::Serialize;

use crate::error_messages::{ErrorReport, ToErrorReport};
use crate::item_move::move_service::{
    Destination, ItemMoveError, MovePreview, Target, grid_location,
};
use crate::scan::items_dto::ContentHash;

/// A possible (or done) move, as the API answers it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveAnswer {
    /// Where the item goes, written as its key (`inventory`, `stash-tab-2`, `equipped`…).
    pub location: Location,
    /// Label of the location, in the interface language.
    pub location_label: String,
    /// Column in the grid; slot number for an equipment.
    pub x: u16,
    /// Row in the grid; 0 for an equipment.
    pub y: u16,
    /// Hash of the item, to give back to the execution.
    pub content_hash: ContentHash,
    /// Warnings of an equipment (class, level, strength, dexterity), in this order.
    pub warnings: Vec<MoveWarning>,
}

/// The preview of a series of moves, as the API answers it: one entry per item, in the order
/// of the series.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SeriesAnswer {
    /// The preview of each item.
    pub items: Vec<SeriesItemAnswer>,
}

/// The preview of an item of a series: where it would go, or why it is refused.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeriesItemAnswer {
    /// The item, as the request names it.
    pub item_id: String,
    /// Where it would go and its warnings, none if it is refused.
    pub preview: Option<MoveAnswer>,
    /// Why it is refused, none if it is accepted.
    pub error: Option<ErrorReport>,
}

impl SeriesItemAnswer {
    /// The answer of the item `item_id`, whose move to `destination` ended with `outcome`, its
    /// texts in `language`.
    pub fn of(
        item_id: &str,
        outcome: &Result<MovePreview, ItemMoveError>,
        destination: &Destination,
        language: Language,
    ) -> Self {
        let (preview, error) = match outcome {
            Ok(preview) => (Some(MoveAnswer::of(preview, destination, language)), None),
            Err(error) => (None, Some(error.to_error_report(language))),
        };
        SeriesItemAnswer {
            item_id: item_id.to_owned(),
            preview,
            error,
        }
    }
}

/// A warning of the preview: the move is possible, but the item may not be usable.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MoveWarning {
    /// What it is about.
    pub kind: WarningKind,
    /// Its text, in the interface language.
    pub message: String,
    /// The value the item requires, none for the class.
    pub required: Option<u32>,
    /// The value of the wearer (character or mercenary), none for the class; for strength
    /// and dexterity, with the bonuses of its active items.
    pub actual: Option<u32>,
    /// For strength and dexterity, the value of the wearer without the bonuses of its items;
    /// none for the class and the level.
    pub base: Option<u32>,
}

/// What a warning is about, written in lower case.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum WarningKind {
    /// The item is reserved for another class.
    Class,
    /// The level of the wearer (character or mercenary) is below the required level of the
    /// item.
    Level,
    /// The strength of the character is below the requirement.
    Strength,
    /// The dexterity of the character is below the requirement.
    Dexterity,
}

impl MoveAnswer {
    /// The answer of `preview`, a move to `destination`, its texts in `language`.
    pub fn of(preview: &MovePreview, destination: &Destination, language: Language) -> Self {
        let (x, y) = match preview.placement {
            Placement::Stored { x, y, .. } => (x, y),
            Placement::Equipped { slot } => (slot, 0),
        };
        let location = match destination.target {
            Target::Grid { page, .. } => grid_location(page),
            Target::StashTab { tab, .. } => Location::StashTab(tab),
            // the slot where the item goes, the chosen one or the one found for it
            Target::Equip {
                wearer: Wearer::Character,
                ..
            }
            | Target::FreeSlot {
                wearer: Wearer::Character,
            } => Location::Equipped(x),
            Target::Equip {
                wearer: Wearer::Mercenary,
                ..
            }
            | Target::FreeSlot {
                wearer: Wearer::Mercenary,
            } => Location::Mercenary,
        };
        MoveAnswer {
            location,
            location_label: location.label(language),
            x: u16::from(x),
            y: u16::from(y),
            content_hash: ContentHash(preview.item_hash),
            warnings: preview
                .warnings
                .iter()
                .map(|warning| MoveWarning::of(*warning, location, language))
                .collect(),
        }
    }
}

impl MoveWarning {
    /// The warning `warning` of a move to `location`, its text in `language`: the level,
    /// strength and dexterity warnings name the mercenary when the item goes to it, and the
    /// strength and dexterity warnings give the base value next to the one of the active
    /// items.
    fn of(warning: EquipWarning, location: Location, language: Language) -> Self {
        let mercenary = location == Location::Mercenary;
        let wearer_key = |character, mercenary_key| {
            if mercenary { mercenary_key } else { character }
        };
        let measured = |kind, key, required: u32, actual: u32| MoveWarning {
            kind,
            message: text_with(
                language,
                key,
                &[("required", &required), ("actual", &actual)],
            ),
            required: Some(required),
            actual: Some(actual),
            base: None,
        };
        let attribute = |kind, key, required: u32, actual: u32, base: u32| MoveWarning {
            kind,
            message: text_with(
                language,
                key,
                &[
                    ("required", &required),
                    ("actual", &actual),
                    ("base", &base),
                ],
            ),
            required: Some(required),
            actual: Some(actual),
            base: Some(base),
        };
        match warning {
            EquipWarning::Class { required_class_id } => MoveWarning {
                kind: WarningKind::Class,
                message: reserved_for_class(required_class_id, language),
                required: None,
                actual: None,
                base: None,
            },
            EquipWarning::Level { required, actual } => measured(
                WarningKind::Level,
                wearer_key("itemMove.warning.level", "itemMove.warning.mercenaryLevel"),
                required,
                actual,
            ),
            EquipWarning::Strength {
                required,
                actual,
                base,
            } => attribute(
                WarningKind::Strength,
                wearer_key(
                    "itemMove.warning.strength",
                    "itemMove.warning.mercenaryStrength",
                ),
                required,
                actual,
                base,
            ),
            EquipWarning::Dexterity {
                required,
                actual,
                base,
            } => attribute(
                WarningKind::Dexterity,
                wearer_key(
                    "itemMove.warning.dexterity",
                    "itemMove.warning.mercenaryDexterity",
                ),
                required,
                actual,
                base,
            ),
        }
    }
}

/// The text of an item reserved for the class `class_id`, in `language`.
pub(crate) fn reserved_for_class(class_id: u8, language: Language) -> String {
    let class = class_name(StringTable::game(), class_id, language);
    text_with(language, "itemMove.reservedForClass", &[("class", &class)])
}

#[cfg(test)]
mod tests {
    use d2r_core::placement::equipment::{EquipWarning, Slot, Wearer};
    use d2r_core::scan_labels::Location;
    use d2r_game_data::language::Language::{self, En, Fr};
    use d2r_save::item_position::{Placement, StoragePage};
    use d2r_test_tag::tag;

    use super::{MoveAnswer, MoveWarning, SeriesItemAnswer, WarningKind};
    use crate::item_move::move_service::{Destination, ItemMoveError, MovePreview, Target};
    use crate::scan::item_id::OwnerId;
    use crate::scan::items_dto::ContentHash;

    /// A move of an item of hash `0xab` to `target` of `/Eikar`, at `placement`, with
    /// `warnings`, answered in `language`.
    fn answer(
        target: Target,
        placement: Placement,
        warnings: Vec<EquipWarning>,
        language: Language,
    ) -> MoveAnswer {
        let destination = Destination {
            owner: OwnerId {
                folder: String::new(),
                name: "Eikar".to_owned(),
            },
            target,
        };
        let preview = MovePreview {
            placement,
            warnings,
            item_hash: 0xab,
        };
        MoveAnswer::of(&preview, &destination, language)
    }

    /// A move to the grid `page`, on column `x` and row `y`, answered in `language`.
    fn to_grid(page: StoragePage, x: u8, y: u8, language: Language) -> MoveAnswer {
        let target = Target::Grid { page, cell: None };
        answer(
            target,
            Placement::Stored { page, x, y },
            Vec::new(),
            language,
        )
    }

    /// Where an answer puts the item: location, label, column and row.
    fn place(answer: &MoveAnswer) -> (Location, &str, u16, u16) {
        (
            answer.location,
            answer.location_label.as_str(),
            answer.x,
            answer.y,
        )
    }

    #[tag(unit)]
    #[test]
    fn a_move_to_a_grid_answers_its_location_and_cell_as_an_item_record() {
        let inventory = to_grid(StoragePage::Inventory, 2, 1, En);
        assert_eq!(
            serde_json::to_string(&inventory).expect("serializable"),
            r#"{"location":"inventory","locationLabel":"Inventory","x":2,"y":1,"contentHash":"00000000000000ab","warnings":[]}"#
        );
        assert_eq!(
            place(&to_grid(StoragePage::Cube, 0, 3, Fr)),
            (Location::Cube, "Cube horadrique", 0, 3)
        );
        assert_eq!(
            place(&to_grid(StoragePage::Stash, 9, 9, Fr)),
            (Location::Stash, "Coffre personnel", 9, 9)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_move_to_a_tab_of_a_shared_stash_answers_the_tab_and_its_cell() {
        let page = StoragePage::Stash;
        let target = Target::StashTab { tab: 3, cell: None };
        let placement = Placement::Stored { page, x: 4, y: 5 };
        assert_eq!(
            place(&answer(target, placement, Vec::new(), En)),
            (Location::StashTab(3), "Tab 3", 4, 5)
        );
        assert_eq!(
            place(&answer(target, placement, Vec::new(), Fr)),
            (Location::StashTab(3), "Onglet 3", 4, 5)
        );
    }

    #[tag(unit)]
    #[test]
    fn an_equipment_answers_its_slot_as_the_column_and_row_0() {
        let equip = |wearer, slot: Slot, language| {
            let target = Target::Equip { wearer, slot };
            let placement = Placement::Equipped { slot: slot as u8 };
            answer(target, placement, Vec::new(), language)
        };
        assert_eq!(
            place(&equip(Wearer::Character, Slot::RightHand, En)),
            (Location::Equipped(4), "Equipped — Right hand", 4, 0)
        );
        assert_eq!(
            place(&equip(Wearer::Character, Slot::Head, Fr)),
            (Location::Equipped(1), "Équipé — Tête", 1, 0)
        );
        assert_eq!(
            place(&equip(Wearer::Mercenary, Slot::Torso, Fr)),
            (Location::Mercenary, "Mercenaire", 3, 0)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_free_slot_answers_the_slot_chosen_for_the_item() {
        let free_slot = |wearer, slot: Slot, language| {
            let target = Target::FreeSlot { wearer };
            let placement = Placement::Equipped { slot: slot as u8 };
            answer(target, placement, Vec::new(), language)
        };
        assert_eq!(
            place(&free_slot(Wearer::Character, Slot::LeftRing, En)),
            (Location::Equipped(7), "Equipped — Left ring", 7, 0)
        );
        assert_eq!(
            place(&free_slot(Wearer::Mercenary, Slot::Head, Fr)),
            (Location::Mercenary, "Mercenaire", 1, 0)
        );
    }

    /// The warnings of an equipment of the right hand with `warnings`, in `language`.
    fn warnings(warnings: Vec<EquipWarning>, language: Language) -> Vec<MoveWarning> {
        let target = Target::Equip {
            wearer: Wearer::Character,
            slot: Slot::RightHand,
        };
        answer(target, Placement::Equipped { slot: 4 }, warnings, language).warnings
    }

    /// A warning.
    fn warning(
        kind: WarningKind,
        message: &str,
        required: Option<u32>,
        actual: Option<u32>,
        base: Option<u32>,
    ) -> MoveWarning {
        MoveWarning {
            kind,
            message: message.to_owned(),
            required,
            actual,
            base,
        }
    }

    #[tag(unit)]
    #[test]
    fn the_warnings_are_kept_in_their_order_their_texts_in_the_interface_language() {
        let all = || {
            vec![
                EquipWarning::Class {
                    required_class_id: 0,
                },
                EquipWarning::Level {
                    required: 42,
                    actual: 1,
                },
                EquipWarning::Strength {
                    required: 100,
                    actual: 64,
                    base: 50,
                },
                EquipWarning::Dexterity {
                    required: 80,
                    actual: 20,
                    base: 20,
                },
            ]
        };
        assert_eq!(
            warnings(all(), En),
            [
                warning(
                    WarningKind::Class,
                    "Reserved for the Amazon class.",
                    None,
                    None,
                    None
                ),
                warning(
                    WarningKind::Level,
                    "Requires level 42; the character is level 1.",
                    Some(42),
                    Some(1),
                    None
                ),
                warning(
                    WarningKind::Strength,
                    "Requires 100 strength; the character has 64 (base 50).",
                    Some(100),
                    Some(64),
                    Some(50)
                ),
                warning(
                    WarningKind::Dexterity,
                    "Requires 80 dexterity; the character has 20 (base 20).",
                    Some(80),
                    Some(20),
                    Some(20)
                ),
            ]
        );
        assert_eq!(
            warnings(all(), Fr),
            [
                warning(
                    WarningKind::Class,
                    "Réservé à la classe Amazone.",
                    None,
                    None,
                    None
                ),
                warning(
                    WarningKind::Level,
                    "Demande le niveau 42 ; le personnage est au niveau 1.",
                    Some(42),
                    Some(1),
                    None
                ),
                warning(
                    WarningKind::Strength,
                    "Demande 100 en force ; le personnage en a 64 (base 50).",
                    Some(100),
                    Some(64),
                    Some(50)
                ),
                warning(
                    WarningKind::Dexterity,
                    "Demande 80 en dextérité ; le personnage en a 20 (base 20).",
                    Some(80),
                    Some(20),
                    Some(20)
                ),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_warning_is_written_with_its_kind_in_lower_case_and_null_values_for_the_class() {
        let written = serde_json::to_string(&warnings(
            vec![EquipWarning::Class {
                required_class_id: 6,
            }],
            En,
        ))
        .expect("serializable");
        assert_eq!(
            written,
            r#"[{"kind":"class","message":"Reserved for the Assassin class.","required":null,"actual":null,"base":null}]"#
        );
    }

    #[tag(unit)]
    #[test]
    fn a_level_warning_is_written_with_the_kind_level() {
        let written = serde_json::to_string(&warnings(
            vec![EquipWarning::Level {
                required: 45,
                actual: 1,
            }],
            En,
        ))
        .expect("serializable");
        assert_eq!(
            written,
            r#"[{"kind":"level","message":"Requires level 45; the character is level 1.","required":45,"actual":1,"base":null}]"#
        );
    }

    #[tag(unit)]
    #[test]
    fn the_level_warning_of_the_mercenary_names_the_mercenary() {
        let to_the_mercenary = |language| {
            let target = Target::Equip {
                wearer: Wearer::Mercenary,
                slot: Slot::Head,
            };
            let level = vec![EquipWarning::Level {
                required: 62,
                actual: 1,
            }];
            answer(target, Placement::Equipped { slot: 1 }, level, language).warnings
        };
        assert_eq!(
            to_the_mercenary(En),
            [warning(
                WarningKind::Level,
                "Requires level 62; the mercenary is level 1.",
                Some(62),
                Some(1),
                None
            )]
        );
        assert_eq!(
            to_the_mercenary(Fr),
            [warning(
                WarningKind::Level,
                "Demande le niveau 62 ; le mercenaire est au niveau 1.",
                Some(62),
                Some(1),
                None
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_strength_and_dexterity_warnings_of_the_mercenary_name_the_mercenary() {
        let to_the_mercenary = |language| {
            let target = Target::Equip {
                wearer: Wearer::Mercenary,
                slot: Slot::RightHand,
            };
            let lacks = vec![
                EquipWarning::Strength {
                    required: 52,
                    actual: 50,
                    base: 35,
                },
                EquipWarning::Dexterity {
                    required: 188,
                    actual: 45,
                    base: 45,
                },
            ];
            answer(target, Placement::Equipped { slot: 4 }, lacks, language).warnings
        };
        assert_eq!(
            to_the_mercenary(En),
            [
                warning(
                    WarningKind::Strength,
                    "Requires 52 strength; the mercenary has 50 (base 35).",
                    Some(52),
                    Some(50),
                    Some(35)
                ),
                warning(
                    WarningKind::Dexterity,
                    "Requires 188 dexterity; the mercenary has 45 (base 45).",
                    Some(188),
                    Some(45),
                    Some(45)
                ),
            ]
        );
        assert_eq!(
            to_the_mercenary(Fr),
            [
                warning(
                    WarningKind::Strength,
                    "Demande 52 en force ; le mercenaire en a 50 (base 35).",
                    Some(52),
                    Some(50),
                    Some(35)
                ),
                warning(
                    WarningKind::Dexterity,
                    "Demande 188 en dextérité ; le mercenaire en a 45 (base 45).",
                    Some(188),
                    Some(45),
                    Some(45)
                ),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_strength_warning_is_written_with_its_base_value() {
        let written = serde_json::to_string(&warnings(
            vec![EquipWarning::Strength {
                required: 91,
                actual: 54,
                base: 47,
            }],
            En,
        ))
        .expect("serializable");
        assert_eq!(
            written,
            r#"[{"kind":"strength","message":"Requires 91 strength; the character has 54 (base 47).","required":91,"actual":54,"base":47}]"#
        );
    }

    #[tag(unit)]
    #[test]
    fn the_hash_of_the_item_is_answered_for_the_execution() {
        let answer = to_grid(StoragePage::Inventory, 0, 0, En);
        assert_eq!(answer.content_hash, ContentHash(0xab));
    }

    #[tag(unit)]
    #[test]
    fn an_accepted_item_of_a_series_answers_its_preview_and_no_error() {
        let page = StoragePage::Inventory;
        let destination = Destination {
            owner: OwnerId {
                folder: String::new(),
                name: "Lydia".to_owned(),
            },
            target: Target::Grid { page, cell: None },
        };
        let preview = MovePreview {
            placement: Placement::Stored { page, x: 2, y: 1 },
            warnings: Vec::new(),
            item_hash: 0xab,
        };
        let accepted = SeriesItemAnswer::of("/Eikar#0", &Ok(preview), &destination, Fr);
        assert_eq!(
            serde_json::to_string(&accepted).expect("serializable"),
            r#"{"itemId":"/Eikar#0","preview":{"location":"inventory","locationLabel":"Inventaire","x":2,"y":1,"contentHash":"00000000000000ab","warnings":[]},"error":null}"#
        );
    }

    #[tag(unit)]
    #[test]
    fn a_refused_item_of_a_series_answers_the_code_and_the_message_of_its_refusal() {
        let destination = Destination {
            owner: OwnerId {
                folder: String::new(),
                name: "Lydia".to_owned(),
            },
            target: Target::Grid {
                page: StoragePage::Inventory,
                cell: None,
            },
        };
        let refused = |language| {
            SeriesItemAnswer::of(
                "Archive/Eikar#7",
                &Err(ItemMoveError::NoRoom),
                &destination,
                language,
            )
        };
        assert_eq!(
            serde_json::to_string(&refused(En)).expect("serializable"),
            r#"{"itemId":"Archive/Eikar#7","preview":null,"error":{"code":"NO_ROOM","message":"Not enough room for this item at this place."}}"#
        );
        assert_eq!(
            refused(Fr).error.map(|error| error.message),
            Some("Pas assez de place pour cet objet à cet endroit.".to_owned())
        );
    }
}
