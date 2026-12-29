//! What a user chooses on the sheet of a character, which changes its values with the skills and
//! those of its mercenary.

use std::collections::BTreeSet;

use d2r_core::statistics::button_choice::AskedButtons;
use d2r_core::statistics::timed_skills::TimedSkillId;

/// The choices of a user on the sheet of a character. The default ones are those of a user who has
/// not chosen yet: the skills of the save on the buttons, every aura of the items and of the
/// mercenary, no skill with a duration, and the default attack skill of the mercenary.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SheetChoice {
    /// The keys ([`AuraOption::key`](crate::scan::auras_dto::AuraOption::key)) of the auras of the
    /// items and of the mercenary that count, separated by commas; all of them without it.
    pub auras: Option<String>,
    /// The skills asked for on the buttons, with the weapon set I, then II.
    pub buttons: [AskedButtons; 2],
    /// The attack skill of the mercenary (`*Id` of `skills.txt`), `None` for its default one.
    pub mercenary_skill: Option<i32>,
    /// The skills with a duration that the user chose, by identifier
    /// ([`TimedSkillOption::id`](crate::scan::timed_skills_dto::TimedSkillOption::id)).
    pub timed_skills: BTreeSet<TimedSkillId>,
    /// Those that the user chose among the skills that the items of the mercenary cast.
    pub mercenary_timed_skills: BTreeSet<TimedSkillId>,
    /// Whether the two weapons in hand are exchanged, with the weapon set I, then II: a simulation,
    /// that a set without two weapons ignores.
    pub exchanged_hands: [bool; 2],
}

impl SheetChoice {
    /// The skills with a duration that `text` names, their identifiers separated by commas. A text
    /// that is not an identifier is ignored.
    pub fn timed_skills_of(text: &str) -> BTreeSet<TimedSkillId> {
        let ids = text.split(',');
        ids.filter_map(|id| id.trim().parse().ok()).collect()
    }
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::SheetChoice;

    #[tag(unit)]
    #[test]
    fn the_skills_with_a_duration_are_read_from_their_identifiers() {
        let of = |text| -> Vec<String> {
            let ids = SheetChoice::timed_skills_of(text).into_iter();
            ids.map(|id| id.to_string()).collect()
        };
        assert!(of("").is_empty());
        assert_eq!(of("149"), ["149"]);
        assert_eq!(of("60i,52,60"), ["52", "60", "60i"]);
        assert_eq!(of("149, 138,138,,shout,1.5"), ["138", "149"]);
    }
}
