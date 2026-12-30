//! The skills that the two skill buttons of a character hold with a weapon set: those that a user
//! asks for, or those of the save.

use d2r_save::character::SkillButtons;

use super::usable_skills::{ATTACK, UsableSkill};

/// The skills that a user asks for on the two buttons of a weapon set, `None` for the skill of the
/// save.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AskedButtons {
    /// The skill of the left button (`*Id` of `skills.txt`).
    pub left: Option<i32>,
    /// The skill of the right button.
    pub right: Option<i32>,
}

/// The skills that the two buttons of a weapon set hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChosenButtons {
    /// The skill of the left button (`*Id` of `skills.txt`).
    pub left: i32,
    /// The skill of the right button.
    pub right: i32,
}

impl ChosenButtons {
    /// The skills `asked` by a user among those that are `usable` with the weapon set. A button
    /// whose skill is not asked, or which does not accept it, holds the skill `saved` in the save;
    /// when the character cannot use that one there, it holds Attack.
    pub fn of(usable: &[UsableSkill], saved: SkillButtons, asked: AskedButtons) -> ChosenButtons {
        let left = |skill: &UsableSkill| skill.buttons.left;
        let right = |skill: &UsableSkill| skill.buttons.right;
        ChosenButtons {
            left: held(usable, left, asked.left, saved.left),
            right: held(usable, right, asked.right, saved.right),
        }
    }

    /// The aura that the buttons hold, read in the skills that are `usable`: the active aura of the
    /// character with the weapon set. Only the right button accepts an aura (`leftskill` of
    /// `skills.txt`), so there is never a second one.
    pub fn own_aura(self, usable: &[UsableSkill]) -> Option<i32> {
        let is_held = |skill: &&UsableSkill| skill.aura && skill.skill_id == self.right;
        usable.iter().find(is_held).map(|aura| aura.skill_id)
    }
}

/// The skill of a button that `accepts` some of the skills that are `usable`: the one `asked`,
/// else the one `saved` in the save, else Attack.
fn held(
    usable: &[UsableSkill],
    accepts: impl Fn(&UsableSkill) -> bool,
    asked: Option<i32>,
    saved: u32,
) -> i32 {
    let is_accepted = |skill_id: &i32| {
        let mut skills = usable.iter().filter(|skill| accepts(skill));
        skills.any(|skill| skill.skill_id == *skill_id)
    };
    // a word of the save that is not an identifier names no skill
    let saved = || i32::try_from(saved).ok().filter(is_accepted);
    asked.filter(is_accepted).or_else(saved).unwrap_or(ATTACK)
}

#[cfg(test)]
mod tests {
    use d2r_game_data::skill_buttons::AcceptedButtons;
    use d2r_save::character::SkillButtons;
    use d2r_test_tag::tag;

    use super::{AskedButtons, ChosenButtons};
    use crate::statistics::usable_skills::{ATTACK, UsableSkill};

    const ZEAL: i32 = 106;
    const BLESSED_HAMMER: i32 = 112;
    const CONCENTRATION: i32 = 113;
    const HOLY_SHIELD: i32 = 117;
    const FANATICISM: i32 = 122;

    /// Attack, two skills of both buttons, a skill and two auras of the right button.
    fn usable() -> Vec<UsableSkill> {
        [
            (ATTACK, true, false),
            (ZEAL, true, false),
            (BLESSED_HAMMER, true, false),
            (HOLY_SHIELD, false, false),
            (CONCENTRATION, false, true),
            (FANATICISM, false, true),
        ]
        .map(|(skill_id, left, aura)| UsableSkill {
            skill_id,
            level: None,
            place: None,
            aura,
            buttons: AcceptedButtons { left, right: true },
        })
        .into()
    }

    /// The skills of the left and right buttons, those of the save being `saved`.
    fn chosen(saved: (u32, u32), left: Option<i32>, right: Option<i32>) -> (i32, i32) {
        let saved = SkillButtons {
            left: saved.0,
            right: saved.1,
        };
        let chosen = ChosenButtons::of(&usable(), saved, AskedButtons { left, right });
        (chosen.left, chosen.right)
    }

    const HAMMER_AND_CONCENTRATION: (u32, u32) = (112, 113);

    #[tag(unit)]
    #[test]
    fn each_button_holds_the_skill_asked_or_else_that_of_the_save() {
        let saved = HAMMER_AND_CONCENTRATION;
        assert_eq!(chosen(saved, None, None), (BLESSED_HAMMER, CONCENTRATION));
        assert_eq!(chosen(saved, Some(ZEAL), None), (ZEAL, CONCENTRATION));
        assert_eq!(
            chosen(saved, None, Some(FANATICISM)),
            (BLESSED_HAMMER, FANATICISM)
        );
        // the same skill on both buttons
        assert_eq!(chosen(saved, Some(ZEAL), Some(ZEAL)), (ZEAL, ZEAL));
        assert_eq!(chosen(saved, Some(ATTACK), Some(ATTACK)), (ATTACK, ATTACK));
    }

    #[tag(unit)]
    #[test]
    fn a_skill_asked_that_the_button_does_not_accept_gives_the_skill_of_the_save() {
        let saved = HAMMER_AND_CONCENTRATION;
        for unusable in [-1, 54, 100_000] {
            assert_eq!(
                chosen(saved, Some(unusable), Some(unusable)),
                (BLESSED_HAMMER, CONCENTRATION),
                "{unusable}"
            );
        }
        assert_eq!(
            chosen(saved, Some(HOLY_SHIELD), Some(HOLY_SHIELD)),
            (BLESSED_HAMMER, HOLY_SHIELD)
        );
    }

    #[tag(unit)]
    #[test]
    fn the_left_button_holds_no_aura_so_two_auras_are_never_held() {
        assert_eq!(
            chosen(
                HAMMER_AND_CONCENTRATION,
                Some(CONCENTRATION),
                Some(FANATICISM)
            ),
            (BLESSED_HAMMER, FANATICISM)
        );
        assert_eq!(chosen((113, 122), None, None), (ATTACK, FANATICISM));
    }

    #[tag(unit)]
    #[test]
    fn a_skill_of_the_save_that_is_not_usable_gives_attack() {
        // Teleport, that no item gives any more, then a word of the save that names no skill
        assert_eq!(chosen((54, 54), None, None), (ATTACK, ATTACK));
        let (low, high) = (0x8000_0000, 0x8000_0071);
        assert_eq!(chosen((low, high), None, None), (ATTACK, ATTACK));
        assert_eq!(chosen((54, 54), Some(ZEAL), Some(-1)), (ZEAL, ATTACK));
    }

    #[tag(unit)]
    #[test]
    fn the_own_aura_is_the_one_that_a_button_holds() {
        let aura = |left, right| ChosenButtons { left, right }.own_aura(&usable());
        assert_eq!(aura(BLESSED_HAMMER, CONCENTRATION), Some(CONCENTRATION));
        assert_eq!(aura(ATTACK, FANATICISM), Some(FANATICISM));
        assert_eq!(aura(BLESSED_HAMMER, HOLY_SHIELD), None);
        // an aura that is not usable
        assert_eq!(aura(ATTACK, 98), None);
    }
}
