//! What a user chooses on the sheet of a character, which changes its values with the skills and
//! those of its mercenary.

use d2r_core::statistics::button_choice::AskedButtons;
use d2r_core::statistics::selected_skill::SkillOptions;

/// The choices of a user on the sheet of a character. The default ones are those of a user who has
/// not chosen yet: the skills of the save on the buttons, every aura of the items and of the
/// mercenary, and the default attack skill of the mercenary.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SheetChoice {
    /// The keys ([`AuraOption::key`](crate::scan::auras_dto::AuraOption::key)) of the auras of the
    /// items and of the mercenary that count, separated by commas; all of them without it.
    pub auras: Option<String>,
    /// The skills asked for on the buttons, with the weapon set I, then II.
    pub buttons: [AskedButtons; 2],
    /// The shape of a Druid, and whether Holy Shield is active.
    pub skills: SkillOptions,
    /// The attack skill of the mercenary (`*Id` of `skills.txt`), `None` for its default one.
    pub mercenary_skill: Option<i32>,
}
