//! Texts of the levels of a skill or of a class that the game picks when it makes an item: the
//! row of the item names neither of them.

use d2r_game_data::language::Language;

use super::item_describer::ItemDescriber;
use super::text_format::{Arg, format, plain};
use crate::translations;

impl ItemDescriber<'_> {
    /// Text of `levels` levels of the skills of a class picked at random, the text of the game.
    pub fn random_class_skills_text(&self, levels: i32, language: Language) -> String {
        let text = self.text("ChronicleRandomClassSkillLevel", language);
        format(text, &[Arg::Int(i64::from(levels))])
    }

    /// Text of `levels` levels of a skill picked at random among those of the class `class_id`,
    /// known: a wording of the application, then the class as the game writes it.
    pub fn random_skill_text(&self, levels: i32, class_id: i32, language: Language) -> String {
        let class = self.skills_and_classes.class_def(class_id);
        let only = &class.expect("known class").class_only;
        let class = plain(self.text(only, language));
        translations::text_with(
            language,
            "property.randomSkill",
            &[("levels", &levels), ("class", &class)],
        )
    }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language::{En, Fr};
    use d2r_test_tag::tag;

    use crate::describe::item_describer::ItemDescriber;

    #[tag(unit)]
    #[test]
    fn the_skills_of_a_random_class_take_the_text_of_the_game() {
        // Hellfire Torch
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let describer = ItemDescriber::game(kind);
            assert_eq!(
                [En, Fr].map(|language| describer.random_class_skills_text(3, language)),
                [
                    "+3 to a Random Class' Skill Levels",
                    "+3 au niv. de compétence d’une classe aléatoire"
                ]
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_random_skill_is_followed_by_its_class() {
        // Ormus' Robes: a skill of the Sorceress
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let describer = ItemDescriber::game(kind);
            assert_eq!(
                [En, Fr].map(|language| describer.random_skill_text(3, 1, language)),
                [
                    "+3 to a random skill (Sorceress Only)",
                    "+3 à une compétence aléatoire (Sorcière uniquement)"
                ]
            );
        }
    }
}
