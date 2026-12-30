//! What the passive skills of a character give to its statistics (`skills.txt`, read by
//! [`skill_effects`](d2r_game_data::skill_effects)), at the level that its items of a weapon set
//! make.
//!
//! Counted: every passive skill (`passive`) of its class or named by its items, as soon as its
//! level is 1. Those that ask for no weapon (`passiveitype` empty) are apart from those that
//! ask for one, the masteries of a weapon. Not counted: the auras and the skills that are cast.
//!
//! The regeneration of mana, that of Warmth, only counts the points invested ([`OF_THE_POINTS`]).

use d2r_game_data::codec_tables::CodecTables;
use d2r_game_data::skill_formulas::FormulaLevel;
use d2r_game_data::skills_and_classes::SkillsAndClasses;

use super::Source;
use super::damage::Weapon;
use super::skills::{CharacterSkill, CharacterSkills};
use crate::placement::attributes::StatTotals;

/// The statistic of the passive skills that the levels of the items do not raise
/// (`itemstatcost.txt`): the regeneration of mana. Only Warmth gives it.
///
/// Seen in the game on two Sorceresses. With 1 point in Warmth and 45 % of the items, the game shows
/// 75 %. With 5 points and 7 %, it shows 85 %. No column of `skills.txt` tells it.
const OF_THE_POINTS: &str = "manarecoverybonus";

/// The bonuses of each passive skill of `levels` that asks for no weapon, its effects read in
/// `skills` and its statistics in `tables`.
pub(crate) fn passive_bonuses(
    tables: &CodecTables,
    skills: &SkillsAndClasses,
    levels: &CharacterSkills,
) -> Vec<(Source, StatTotals)> {
    bonuses(tables, skills, levels, str::is_empty)
}

/// What the masteries of a weapon give, a line per skill.
#[derive(Default)]
pub(super) struct WeaponMastery {
    /// To the attack rating: a percent like the one of the other skills
    /// (`item_tohit_percent`).
    pub(super) attack_rating: Vec<(Source, StatTotals)>,
    /// To the damage: a percent like the one of the auras (`damagepercent`).
    pub(super) damage: Vec<(Source, StatTotals)>,
}

/// What the masteries of `weapon` give: the passive skills of `levels` that ask for a weapon
/// (`passiveitype`) of its type or of a type it descends from. Their statistics are of their own:
/// `passive_mastery_melee_th` and `passive_mastery_melee_dmg` in the hand,
/// `passive_mastery_throw_th` and `passive_mastery_throw_dmg` for a thrown weapon.
pub(super) fn weapon_mastery(
    tables: &CodecTables,
    skills: &SkillsAndClasses,
    levels: &CharacterSkills,
    weapon: &Weapon,
) -> WeaponMastery {
    let masteries = bonuses(tables, skills, levels, |asked| {
        !asked.is_empty() && tables.is_type(&weapon.base.type_code, asked)
    });
    let id = |name: &str| tables.stat_id(name).expect("a stat of the game");
    // what the masteries give by `stat`, as the statistic `counted`
    let given = |stat: &str, counted: &str| -> Vec<(Source, StatTotals)> {
        let (stat, counted) = (id(stat), id(counted));
        masteries
            .iter()
            .map(|(source, totals)| (source.clone(), totals.get(stat)))
            .filter(|&(_, percent)| percent != 0)
            .map(|(source, percent)| (source, [(counted, percent)].into_iter().collect()))
            .collect()
    };
    let (attack_rating, damage) = if weapon.thrown {
        ("passive_mastery_throw_th", "passive_mastery_throw_dmg")
    } else {
        ("passive_mastery_melee_th", "passive_mastery_melee_dmg")
    };
    WeaponMastery {
        attack_rating: given(attack_rating, "item_tohit_percent"),
        damage: given(damage, "damagepercent"),
    }
}

/// The bonuses of each passive skill of `levels` whose type of weapon is one that `counts`.
fn bonuses(
    tables: &CodecTables,
    skills: &SkillsAndClasses,
    levels: &CharacterSkills,
    counts: impl Fn(&str) -> bool,
) -> Vec<(Source, StatTotals)> {
    passive_statistics(tables, skills, levels, counts)
        .map(|(skill, level, totals)| {
            let source = Source::Skill {
                skill_id: skill.skill_id,
                level,
            };
            (source, totals)
        })
        .collect()
}

/// The statistics of each passive skill of `levels` whose type of weapon (`passiveitype`, empty
/// without one) is one that `counts`, with the level that counts: those of the class, then those of
/// the items. This level is the one with the items, or the points invested ([`OF_THE_POINTS`]).
pub(super) fn passive_statistics<'a>(
    tables: &'a CodecTables,
    skills: &'a SkillsAndClasses,
    levels: &'a CharacterSkills,
    counts: impl Fn(&str) -> bool + 'a,
) -> impl Iterator<Item = (&'a CharacterSkill, i64, StatTotals)> {
    levels
        .class
        .iter()
        .chain(&levels.items)
        .filter_map(move |skill| {
            let effects = skills
                .skill_effects(skill.skill_id)
                .filter(|effects| effects.passive && counts(&effects.passive_item_type))?;
            let mut stats = effects.passive_stats.iter();
            let counted = if stats.any(|line| line.stat == OF_THE_POINTS) {
                skill.level.base
            } else {
                skill.level.with_items
            };
            if counted <= 0 {
                return None;
            }
            let level = FormulaLevel {
                base: skill.level.base,
                with_items: counted,
            };
            let totals = effects
                .passive_stats
                .iter()
                .filter_map(|line| {
                    let id = tables.stat_id(&line.stat).expect("a stat of the game");
                    Some((id, line.value(&effects.numbers, level, &|_| None)?))
                })
                .collect();
            Some((skill, counted, totals))
        })
}

#[cfg(test)]
mod tests {
    use d2r_game_data::codec_tables::CodecTables;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::skills_and_classes::SkillsAndClasses;
    use d2r_test_tag::tag;

    use super::passive_bonuses;
    use crate::placement::attributes::StatTotals;
    use crate::statistics::skills::{CharacterSkill, CharacterSkills};
    use crate::statistics::{SkillLevel, Source};

    /// Identifier of `item_tohit_percent` (`itemstatcost.txt`).
    const ATTACK_RATING_PERCENT: i32 = 119;
    /// Identifier of `passive_critical_strike`.
    const CRITICAL_CHANCE: i32 = 337;
    /// Identifier of Critical Strike, a passive skill of the Amazon.
    const CRITICAL_STRIKE: i32 = 9;
    /// Identifier of `coldresist`.
    const COLD_RESISTANCE: i32 = 43;
    /// Identifier of Penetrate, a passive skill of the Amazon (`skills.txt`).
    const PENETRATE: i32 = 23;

    /// Identifier of `manarecoverybonus`.
    const MANA_REGENERATION: i32 = 27;
    /// Identifier of Warmth, a passive skill of the Sorceress.
    const WARMTH: i32 = 37;

    /// Identifiers of passive skills that ask for a weapon: Blade Mastery, which the table also
    /// marks as an aura, Pole Arm Mastery, Claw Mastery and Levitate.
    const WEAPON_SKILLS: [i32; 4] = [127, 134, 252, 383];

    /// Identifier of Resist Fire, an aura of the Paladin with passive statistics.
    const RESIST_FIRE: i32 = 100;

    /// A skill of identifier `skill_id`, of level `with_items` of which `base` points invested.
    fn skill(skill_id: i32, base: i64, with_items: i64) -> CharacterSkill {
        CharacterSkill {
            skill_id,
            level: SkillLevel {
                base,
                with_items,
                detail: Vec::new(),
            },
        }
    }

    /// What the class skills `class` give in the game of kind `kind`.
    fn bonuses(kind: GameKind, class: Vec<CharacterSkill>) -> Vec<(Source, StatTotals)> {
        let levels = CharacterSkills {
            class,
            ..CharacterSkills::default()
        };
        passive_bonuses(
            CodecTables::game(kind),
            SkillsAndClasses::game(kind),
            &levels,
        )
    }

    /// The bonuses of the skill `skill_id` of level `level`: the statistics `stats`.
    fn given(skill_id: i32, level: i64, stats: &[(i32, i64)]) -> (Source, StatTotals) {
        (
            Source::Skill { skill_id, level },
            stats.iter().copied().collect(),
        )
    }

    #[tag(unit)]
    #[test]
    fn a_passive_skill_gives_its_statistic_at_its_level_with_the_items() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            // ln12 with 35 and 10: 35 + 10
            assert_eq!(
                bonuses(kind, vec![skill(PENETRATE, 1, 2)]),
                [given(PENETRATE, 2, &[(ATTACK_RATING_PERCENT, 45)])]
            );
        }
    }

    /// Two captures of the game: Ilda has 1 point and Azula 5, that their items raise to 10 and 11.
    #[tag(unit)]
    #[test]
    fn only_the_invested_points_of_warmth_count() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            // ln12 with 30 and 12: 30, then 30 + 4 × 12
            for (points, level, percent) in [(1, 10, 30), (5, 11, 78)] {
                assert_eq!(
                    bonuses(kind, vec![skill(WARMTH, points, level)]),
                    [given(WARMTH, points, &[(MANA_REGENERATION, percent)])]
                );
            }
            assert_eq!(bonuses(kind, vec![skill(WARMTH, 0, 9)]), []);
        }
    }

    #[tag(unit)]
    #[test]
    fn a_passive_skill_of_level_zero_gives_nothing() {
        let levels = vec![skill(PENETRATE, 0, 0), skill(CRITICAL_STRIKE, 0, 1)];
        // dm12 with 5 and 80 at level 1: 5 + 75 × 15 / 100
        assert_eq!(
            bonuses(GameKind::Warlock, levels),
            [given(CRITICAL_STRIKE, 1, &[(CRITICAL_CHANCE, 16)])]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_passive_skill_that_asks_for_a_weapon_gives_nothing() {
        let levels = WEAPON_SKILLS.map(|id| skill(id, 20, 20)).to_vec();
        assert_eq!(bonuses(GameKind::Warlock, levels), []);
    }

    #[tag(unit)]
    #[test]
    fn a_skill_that_is_not_passive_gives_nothing_even_with_passive_statistics() {
        let levels = vec![skill(RESIST_FIRE, 20, 20)];
        assert_eq!(bonuses(GameKind::Warlock, levels), []);
    }

    #[tag(unit)]
    #[test]
    fn a_passive_skill_of_another_class_that_the_items_give_counts_after_those_of_the_class() {
        let levels = CharacterSkills {
            class: vec![skill(PENETRATE, 1, 1)],
            items: vec![skill(CRITICAL_STRIKE, 0, 1)],
            ..CharacterSkills::default()
        };
        assert_eq!(
            passive_bonuses(
                CodecTables::game(GameKind::Warlock),
                SkillsAndClasses::game(GameKind::Warlock),
                &levels
            ),
            [
                given(PENETRATE, 1, &[(ATTACK_RATING_PERCENT, 35)]),
                given(CRITICAL_STRIKE, 1, &[(CRITICAL_CHANCE, 16)]),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_statistic_whose_formula_is_not_evaluated_is_left_out() {
        let skills = SkillsAndClasses::parse(
            concat!(
                "skill\t*Id\tpassive\tpassivestat1\tpassivecalc1\tpassivestat2\tpassivecalc2\n",
                "New\t1\t1\tfireresist\tnew1\tcoldresist\tlvl\n"
            ),
            "",
            "",
        );
        let levels = CharacterSkills {
            class: vec![skill(1, 7, 7)],
            ..CharacterSkills::default()
        };
        assert_eq!(
            passive_bonuses(CodecTables::game(GameKind::Warlock), &skills, &levels),
            [given(1, 7, &[(COLD_RESISTANCE, 7)])]
        );
    }

    /// The passive skills of the classes that ask for no weapon, with their statistics: a new
    /// one of the game shows here, and what it gives is to check on the sheet.
    #[tag(unit)]
    #[test]
    fn the_passive_skills_of_the_classes_that_count_are_these() {
        let expected = [
            ("Critical Strike", vec!["passive_critical_strike"]),
            ("Dodge", vec!["passive_dodge"]),
            ("Avoid", vec!["passive_avoid"]),
            ("Penetrate", vec!["item_tohit_percent"]),
            ("Evade", vec!["passive_evade"]),
            ("Pierce", vec!["skill_pierce"]),
            ("Warmth", vec!["manarecoverybonus"]),
            ("Fire Mastery", vec!["passive_fire_mastery"]),
            ("Lightning Mastery", vec!["passive_ltng_mastery"]),
            ("Cold Mastery", vec!["passive_cold_pierce"]),
            ("Skeleton Mastery", vec![]),
            ("Golem Mastery", vec![]),
            ("Summon Resist", vec!["passive_summon_resist"]),
            ("Increased Stamina", vec!["skill_passive_staminapercent"]),
            ("Iron Skin", vec!["skill_armor_percent"]),
            ("Increased Speed", vec!["velocitypercent"]),
            (
                "Natural Resistance",
                vec!["fireresist", "lightresist", "coldresist", "poisonresist"],
            ),
            ("Shape Shifting", vec![]),
        ];
        let of_the_warlock = [
            ("Demonic Mastery", vec![]),
            ("Blood Oath", vec!["passive_summon_resist"]),
            ("Enhanced Entropy", vec![]),
        ];
        for (kind, more) in [
            (GameKind::Expansion, &[][..]),
            (GameKind::Warlock, &of_the_warlock[..]),
        ] {
            let skills = SkillsAndClasses::game(kind);
            let given: Vec<(&str, Vec<&str>)> = (0..8)
                .flat_map(|class_id| skills.class_skill_ids(class_id))
                .filter(|&id| !bonuses(kind, vec![skill(id, 1, 1)]).is_empty())
                .map(|id| {
                    let effects = skills.skill_effects(id).expect("a skill");
                    let stats = effects.passive_stats.iter().map(|line| line.stat.as_str());
                    let name = &skills.skill(id).expect("a skill").skill;
                    (name.as_str(), stats.collect())
                })
                .collect();
            assert_eq!(given, [&expected[..], more].concat(), "{kind:?}");
        }
    }
}
