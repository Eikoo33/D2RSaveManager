//! The two skill buttons of the game, left and right: which of them accept a skill
//! (`skills.txt`).

use d2r_save::txt_table::TxtTable;

/// The buttons that accept a skill: none for a passive skill.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AcceptedButtons {
    /// Whether the left button accepts it (`leftskill`).
    pub left: bool,
    /// Whether the right button accepts it (`rightskill`).
    pub right: bool,
}

impl AcceptedButtons {
    /// Reads row `row` of `skills.txt`.
    pub(crate) fn read(table: &TxtTable, row: usize) -> AcceptedButtons {
        let accepts = |column| table.get(row, column) == "1";
        AcceptedButtons {
            left: accepts("leftskill"),
            right: accepts("rightskill"),
        }
    }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::game_kind::GameKind;
    use d2r_test_tag::tag;

    use super::AcceptedButtons;
    use crate::skills_and_classes::SkillsAndClasses;

    const NONE: AcceptedButtons = AcceptedButtons {
        left: false,
        right: false,
    };
    const RIGHT: AcceptedButtons = AcceptedButtons {
        left: false,
        right: true,
    };
    const BOTH: AcceptedButtons = AcceptedButtons {
        left: true,
        right: true,
    };

    #[tag(unit)]
    #[test]
    fn a_skill_goes_on_the_buttons_that_the_table_gives_it() {
        let of = |kind, name: &str| {
            let skills = SkillsAndClasses::game(kind);
            let id = skills.skill_named(name).expect(name).id;
            skills.accepted_buttons(id)
        };
        for (name, expected) in [
            ("Attack", BOTH),
            ("Throw", BOTH),
            ("Left Hand Throw", BOTH),
            ("Kick", NONE),
            ("Blessed Hammer", BOTH),
            ("Concentration", RIGHT),
            ("Teleport", RIGHT),
            ("Penetrate", NONE),
        ] {
            for kind in [GameKind::Expansion, GameKind::Warlock] {
                assert_eq!(of(kind, name), expected, "{name} {kind:?}");
            }
        }
        // its left cell is empty
        assert_eq!(of(GameKind::Warlock, "Bind Demon"), RIGHT);
        let skills = SkillsAndClasses::game(GameKind::Warlock);
        assert_eq!(skills.accepted_buttons(-1), NONE);
    }

    /// The buttons of the skills of the classes follow what they are: a passive skill goes on
    /// none, an aura on the right one only, so a character never holds two auras.
    #[tag(unit)]
    #[test]
    fn no_button_accepts_a_passive_skill_and_the_left_one_accepts_no_aura() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let skills = SkillsAndClasses::game(kind);
            for skill_id in (0..8).flat_map(|class_id| skills.class_skill_ids(class_id)) {
                let effects = skills.skill_effects(skill_id).expect("a skill");
                let accepted = skills.accepted_buttons(skill_id);
                assert_eq!(accepted.right, !effects.passive, "{kind:?} {skill_id}");
                let refused_on_the_left = effects.passive | effects.aura;
                assert!(
                    !(refused_on_the_left & accepted.left),
                    "{kind:?} {skill_id}"
                );
            }
        }
    }
}
