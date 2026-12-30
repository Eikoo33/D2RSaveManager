//! The parameters of the routes that answer the sheet of a character: which character, and what the
//! user chose on its sheet.

use d2r_app::scan::sheet_choice::SheetChoice;
use d2r_core::statistics::button_choice::AskedButtons;
use serde::Deserialize;

use crate::params::{boolean, number};

/// Parameters of `GET /api/character` and of `GET /api/backup/copies/{day}/character`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CharacterParams {
    /// Folder of the character, none or empty for the root.
    folder: Option<String>,
    /// Name of the character.
    name: String,
    /// Keys of the auras of the items and of the mercenary that count, separated by commas; all of
    /// them without it.
    auras: Option<String>,
    /// Skill of the left button with the weapon set I; that of the save without it.
    #[serde(default, deserialize_with = "number")]
    left_skill1: Option<i32>,
    /// Skill of the right button with the weapon set I.
    #[serde(default, deserialize_with = "number")]
    right_skill1: Option<i32>,
    /// Skill of the left button with the weapon set II.
    #[serde(default, deserialize_with = "number")]
    left_skill2: Option<i32>,
    /// Skill of the right button with the weapon set II.
    #[serde(default, deserialize_with = "number")]
    right_skill2: Option<i32>,
    /// Attack skill of the mercenary; its default one without it.
    #[serde(default, deserialize_with = "number")]
    mercenary_skill: Option<i32>,
    /// Identifiers of the skills with a duration that are active, separated by commas; none
    /// without it.
    timed_skills: Option<String>,
    /// Identifiers of those that are active among the skills that the items of the mercenary cast.
    mercenary_timed_skills: Option<String>,
    /// Whether the values of the weapon set I are those of its two weapons exchanged.
    #[serde(default, deserialize_with = "boolean")]
    exchanged_hands1: Option<bool>,
    /// The same for the weapon set II.
    #[serde(default, deserialize_with = "boolean")]
    exchanged_hands2: Option<bool>,
}

/// The sheet of a character that a request asks for.
#[derive(Debug, PartialEq)]
pub(super) struct AskedSheet {
    /// Folder of the character, empty for the root.
    pub(super) folder: String,
    /// Name of the character.
    pub(super) name: String,
    /// What the user chose on its sheet.
    pub(super) choice: SheetChoice,
}

impl CharacterParams {
    /// The sheet asked for.
    pub(super) fn sheet(self) -> AskedSheet {
        AskedSheet {
            folder: self.folder.unwrap_or_default(),
            name: self.name,
            choice: SheetChoice {
                auras: self.auras,
                buttons: [
                    AskedButtons {
                        left: self.left_skill1,
                        right: self.right_skill1,
                    },
                    AskedButtons {
                        left: self.left_skill2,
                        right: self.right_skill2,
                    },
                ],
                mercenary_skill: self.mercenary_skill,
                timed_skills: SheetChoice::timed_skills_of(&self.timed_skills.unwrap_or_default()),
                mercenary_timed_skills: SheetChoice::timed_skills_of(
                    &self.mercenary_timed_skills.unwrap_or_default(),
                ),
                exchanged_hands: [self.exchanged_hands1, self.exchanged_hands2]
                    .map(Option::unwrap_or_default),
            },
        }
    }
}
