//! The parameters of the routes that answer the sheet of a character: which character, and what the
//! user chose on its sheet.

use d2r_app::scan::sheet_choice::SheetChoice;
use d2r_core::statistics::button_choice::AskedButtons;
use d2r_core::statistics::selected_skill::SkillOptions;
use d2r_core::statistics::shapes::Shape;
use serde::Deserialize;

use crate::params::{InvalidParameter, ParameterType, boolean, number};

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
    /// Shape of a Druid: `werewolf` or `werebear`; the first one possible without it.
    shape: Option<String>,
    /// Whether Holy Shield is active; it is not without it.
    #[serde(default, deserialize_with = "boolean")]
    holy_shield: Option<bool>,
    /// Attack skill of the mercenary; its default one without it.
    #[serde(default, deserialize_with = "number")]
    mercenary_skill: Option<i32>,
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
    /// The sheet asked for, or the refusal of its shape.
    pub(super) fn sheet(self) -> Result<AskedSheet, InvalidParameter> {
        let shape = shape(self.shape)?;
        Ok(AskedSheet {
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
                skills: SkillOptions {
                    shape,
                    holy_shield: self.holy_shield.unwrap_or(false),
                },
                mercenary_skill: self.mercenary_skill,
            },
        })
    }
}

/// The shape that `shape` names, none when absent or empty, or its refusal.
fn shape(shape: Option<String>) -> Result<Option<Shape>, InvalidParameter> {
    match shape.as_deref() {
        None | Some("") => Ok(None),
        Some("werewolf") => Ok(Some(Shape::Werewolf)),
        Some("werebear") => Ok(Some(Shape::Werebear)),
        Some(value) => Err(InvalidParameter {
            name: "shape",
            value: value.to_owned(),
            expected: ParameterType::Shape,
        }),
    }
}
