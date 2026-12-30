//! What the character screen of the game shows for a selected skill (`skilldesc.txt`): the numbers
//! of its calculations and their formulas.

use d2r_save::txt_table::TxtTable;

use crate::skill_effects::formula;

/// How the character screen shows the attack rating and the damage of a skill. The numbers are
/// those of the table: they are not interpreted here.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct SkillScreen {
    /// The number of the calculation of its attack rating (`descatt`), `None` when the screen
    /// shows none.
    pub attack_rating: Option<u32>,
    /// The number of the calculation of its damage (`descdam`), `None` when the screen shows
    /// none.
    pub damage: Option<u32>,
    /// The two formulas that the calculation of the damage uses (`ddam calc1`, `ddam calc2`),
    /// for [`evaluate`](crate::skill_formulas::evaluate). Empty when the table gives none.
    pub damage_formulas: [String; 2],
    /// The formula of the part of the physical damage that it turns into another damage, in
    /// percent, as its description gives it ([`CONVERSION_LINES`]). Empty without one.
    pub converted_percent: String,
    /// The first missile of its description (`descmissile1`, a `Missile` of `missiles.txt`),
    /// empty without one.
    pub missile: String,
    /// Whether its description shows the damage of this missile with the percent of its element
    /// (`m1nm` in `desccalca1` to `desccalca6`).
    pub missile_with_mastery: bool,
}

/// The texts of a description that give this part ([`CONVERSION_LINES`]): "Converts x%
/// Physical Damage to Magic Damage", and the same for the element of the skill. The names of the
/// two texts are swapped in the game.
const CONVERSION_TEXTS: [&str; 2] = ["Convphy2elemalt", "Convphy2magalt"];

/// The columns of the lines of a description that can hold one of [`CONVERSION_TEXTS`], and those of
/// their formula: the first block of lines, then the second one.
const CONVERSION_LINES: [(&str, &str, usize); 2] =
    [("desctexta", "desccalca", 6), ("dsc2texta", "dsc2calca", 5)];

/// The symbol of the minimum elemental damage of `descmissile1` "with Elemental Mastery"
/// (`skillcalc.txt`). `m1en` is the same damage without it.
const MISSILE_WITH_MASTERY: &str = "m1nm";

impl SkillScreen {
    /// Reads row `row` of `skilldesc.txt`.
    pub(crate) fn read(table: &TxtTable, row: usize) -> SkillScreen {
        let lines = CONVERSION_LINES.into_iter();
        let mut lines = lines.flat_map(|(text, calc, count)| {
            (1..=count).map(move |number| (format!("{text}{number}"), format!("{calc}{number}")))
        });
        let conversion = lines.find(|(text, _)| CONVERSION_TEXTS.contains(&table.get(row, text)));
        SkillScreen {
            attack_rating: table.get(row, "descatt").parse().ok(),
            damage: table.get(row, "descdam").parse().ok(),
            damage_formulas: ["ddam calc1", "ddam calc2"].map(|column| formula(table, row, column)),
            converted_percent: conversion
                .map_or_else(String::new, |(_, calc)| formula(table, row, &calc)),
            missile: table.get(row, "descmissile1").to_owned(),
            missile_with_mastery: (1..=6).any(|number| {
                formula(table, row, &format!("desccalca{number}")).contains(MISSILE_WITH_MASTERY)
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::game_kind::GameKind;
    use d2r_test_tag::tag;

    use super::SkillScreen;
    use crate::skill_formulas::{FormulaLevel, evaluate};
    use crate::skills_and_classes::SkillsAndClasses;

    /// What the screen shows for the skill named `name` in the game.
    fn screen(kind: GameKind, name: &str) -> &'static SkillScreen {
        let skills = SkillsAndClasses::game(kind);
        let id = skills.skill_named(name).expect(name).id;
        skills.skill_screen(id).expect(name)
    }

    fn shown(attack_rating: Option<u32>, damage: Option<u32>, formulas: [&str; 2]) -> SkillScreen {
        SkillScreen {
            attack_rating,
            damage,
            damage_formulas: formulas.map(str::to_owned),
            converted_percent: String::new(),
            missile: String::new(),
            missile_with_mastery: false,
        }
    }

    #[tag(unit)]
    #[test]
    fn the_screen_of_a_skill_names_its_calculations_and_gives_the_formulas_of_its_damage() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let is = |name, expected| assert_eq!(screen(kind, name), &expected, "{name} {kind:?}");
            is("Berserk", shown(Some(2), Some(7), ["clc1", ""]));
            is("Bash", shown(Some(1), Some(7), ["clc1", "ln34"]));
            is("Dragon Talon", shown(Some(5), Some(15), ["", ""]));
            // a damage without an attack rating
            is("Holy Fire", shown(None, Some(25), ["0", "par6"]));
            // neither
            is("Teleport", shown(None, None, ["", ""]));
            // no row in skilldesc.txt
            is("Fire Hit", shown(None, None, ["", ""]));
        }
    }

    #[tag(unit)]
    #[test]
    fn the_description_of_a_skill_gives_the_part_of_the_physical_damage_that_it_converts() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let skills = SkillsAndClasses::game(kind);
            let ids = (0..8).flat_map(|class_id| skills.class_skill_ids(class_id));
            let converting: Vec<(&str, &str)> = ids
                .map(|id| {
                    let screen = skills.skill_screen(id).expect("a skill");
                    let name = skills.skill(id).expect("a skill of a class");
                    (name.skill.as_str(), screen.converted_percent.as_str())
                })
                .filter(|(_, formula)| !formula.is_empty())
                .collect();
            let expected = [
                ("Magic Arrow", "5+(lvl-1)*2"),
                ("Fire Arrow", "3+(lvl-1)*2"),
                ("Cold Arrow", "3+(lvl-1)*2"),
                // in the second block of lines
                ("Lightning Bolt", "100"),
            ];
            assert_eq!(converting, expected, "{kind:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn the_description_of_a_skill_names_a_missile_with_or_without_the_percent_of_its_element() {
        let missile = |name| {
            let screen = screen(GameKind::Warlock, name);
            (screen.missile.as_str(), screen.missile_with_mastery)
        };
        assert_eq!(missile("Miasma Bolt"), ("miasmaboltcloud", true));
        assert_eq!(missile("Miasma Chains"), ("miasmachainscloud", true));
        // (m1nm*25)/…
        assert_eq!(missile("Abyss"), ("abysscenter", true));
        // m1en
        assert_eq!(missile("Flame Wave"), ("flamewavefire", false));
        assert_eq!(missile("Inferno"), ("", false));
    }

    /// The values of the two formulas of the damage of the skill `name`, the same in both kinds
    /// of game, at `level` with the items. The points invested in the other skills are
    /// `invested`, 0 for the others.
    fn formula_values(name: &str, level: i64, invested: &[(&str, i64)]) -> [Option<i64>; 2] {
        let of_a_kind = |kind| {
            let skills = SkillsAndClasses::game(kind);
            let id = skills.skill_named(name).expect(name).id;
            let numbers = &skills.skill_effects(id).expect(name).numbers;
            let points = |other: &str| {
                skills.skill_named(other)?;
                let points = invested.iter().find(|(name, _)| *name == other);
                let base = points.map_or(0, |&(_, points)| points);
                // the level with the items is another one: these formulas do not use it
                let with_items = base + 1000;
                Some(FormulaLevel { base, with_items })
            };
            let level = FormulaLevel {
                base: 0,
                with_items: level,
            };
            let formulas = &screen(kind, name).damage_formulas;
            [0, 1].map(|index| evaluate(&formulas[index], numbers, level, &points))
        };
        let values = of_a_kind(GameKind::Expansion);
        assert_eq!(of_a_kind(GameKind::Warlock), values, "{name}");
        values
    }

    #[tag(unit)]
    #[test]
    fn the_damage_formulas_of_berserk_zeal_strafe_and_jab_at_some_levels() {
        let first = |name, level, invested: &[(&str, i64)]| {
            let [first, second] = formula_values(name, level, invested);
            assert_eq!(second, None, "{name} has no second formula");
            first
        };
        // clc1: Param1 150 and 15 more per level, Param8 10 per point of Howl and Battle Orders:
        // 150, then 150 + 19 × 15 + (20 + 5) × 10
        assert_eq!(first("Berserk", 1, &[]), Some(150));
        let howl_and_orders = [("Howl", 20), ("Battle Orders", 5)];
        assert_eq!(first("Berserk", 20, &howl_and_orders), Some(685));
        // Param4 6 per level after the fourth, Param8 12 per point of Sacrifice:
        // 0, 6, 0 + 10 × 12, then 16 × 6 + 20 × 12
        assert_eq!(first("Zeal", 4, &[]), Some(0));
        assert_eq!(first("Zeal", 5, &[]), Some(6));
        assert_eq!(first("Zeal", 4, &[("Sacrifice", 10)]), Some(120));
        assert_eq!(first("Zeal", 20, &[("Sacrifice", 20)]), Some(336));
        // Param1 5 and 5 more per level, Param8 10 per point of Guided Arrow, Param9 5 per point
        // of Multiple Shot: 5, then 5 + 19 × 5 + 20 × 10 + 10 × 5
        assert_eq!(first("Strafe", 1, &[]), Some(5));
        let arrows = [("Guided Arrow", 20), ("Multiple Shot", 10)];
        assert_eq!(first("Strafe", 20, &arrows), Some(350));
        // Param3 -15 and 3 more per level: -15, then -15 + 19 × 3
        assert_eq!(first("Jab", 1, &[]), Some(-15));
        assert_eq!(first("Jab", 20, &[]), Some(42));
    }

    /// The level of Echoing Strike does not count: its formula depends on Mirrored Blades.
    #[tag(unit)]
    #[test]
    fn the_damage_formulas_of_the_warlock_use_the_formulas_of_the_skill() {
        let value = |name: &str, level, mirrored_blades| {
            let skills = SkillsAndClasses::game(GameKind::Warlock);
            let id = skills.skill_named(name).expect(name).id;
            let numbers = &skills.skill_effects(id).expect(name).numbers;
            let points = |points| FormulaLevel {
                base: points,
                with_items: points,
            };
            let formula = &screen(GameKind::Warlock, name).damage_formulas[0];
            evaluate(formula, numbers, points(level), &|_| {
                Some(points(mirrored_blades))
            })
        };
        // clc6*clc5*2. Without a point, clc5 is 1 and clc6 100 / 1 / 2 = 50: 50 × 1 × 2
        assert_eq!(value("Echoing Strike", 1, 0), Some(100));
        // clc5 is 1 + 10 / 5 = 3 and clc6 100 / 3 / 2 = 16: 16 × 3 × 2
        assert_eq!(value("Echoing Strike", 1, 10), Some(96));
        // (clc5*100)*clc6/100. clc5 is 2 + 1 / 5 = 2 and clc6 50 + 70 × 15 / 100 = 60
        assert_eq!(value("Mirrored Blades", 1, 0), Some(120));
        // clc5 is min(2 + 20 / 5, 5) = 5 and clc6 50 + 70 × 84 / 100 = 108
        assert_eq!(value("Mirrored Blades", 20, 0), Some(540));
    }

    /// Every damage formula of the active skills of the classes: the formulas left out, and the
    /// number of the others. A new formula of the game shows here.
    #[tag(unit)]
    #[test]
    fn every_damage_formula_of_the_active_skills_is_evaluated_but_these() {
        let expected = [
            (GameKind::Expansion, 29, vec![]),
            // it reads the table of the missiles
            (
                GameKind::Warlock,
                33,
                vec![("Abyss", "miss('abysscenter'.par1)")],
            ),
        ];
        let level = FormulaLevel {
            base: 1,
            with_items: 1,
        };
        for (kind, count, expected) in expected {
            let skills = SkillsAndClasses::game(kind);
            let known = |name: &str| skills.skill_named(name).map(|_| level);
            let mut left_out = Vec::new();
            let mut evaluated = 0;
            for id in (0..8).flat_map(|class_id| skills.class_skill_ids(class_id)) {
                let effects = skills.skill_effects(id).expect("a skill of a class");
                let formulas = &skills.skill_screen(id).expect("a skill").damage_formulas;
                let read = formulas
                    .iter()
                    .filter(|formula| !effects.passive && !formula.is_empty());
                for formula in read {
                    match evaluate(formula, &effects.numbers, level, &known) {
                        Some(_) => evaluated += 1,
                        None => {
                            let skill = skills.skill(id).expect("a skill of a class");
                            left_out.push((skill.skill.as_str(), formula.as_str()));
                        }
                    }
                }
            }
            assert_eq!(left_out, expected, "{kind:?}");
            assert_eq!(evaluated, count, "{kind:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_skill_has_no_screen() {
        assert_eq!(
            SkillsAndClasses::game(GameKind::Warlock).skill_screen(-1),
            None
        );
    }
}
