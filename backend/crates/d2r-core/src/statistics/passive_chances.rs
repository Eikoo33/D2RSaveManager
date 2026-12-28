//! The chances that the passive skills of a character share with its items: the critical strike,
//! in the hand and with a thrown weapon, and the pierce. The chances of a critical strike are
//! successive rolls: a roll only counts when the ones before it failed. Those of the pierce add
//! up. These two rules are to check in the game: no table gives them.

use d2r_save::character::Character;

use super::advanced::AdvancedLine;
use super::auras::AuraChoice;
use super::damage::{Weapon, held_weapons};
use super::passive_lines::counted_passives;
use super::{Detail, Source, close, detail};
use crate::codec_tables::CodecTables;
use crate::describe::text_format::{Arg, format};
use crate::game_mode::GameKind;
use crate::language::Language;
use crate::placement::attributes::WeaponSet;
use crate::skills_and_classes::SkillsAndClasses;
use crate::string_table::StringTable;

/// The chance of Deadly Strike of the items (`itemstatcost.txt`).
const DEADLY_STRIKE: &str = "item_deadlystrike";
/// The chance to pierce of the items.
const ITEM_PIERCE: &str = "item_pierce";

/// What a chance is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassiveChanceKind {
    /// A critical strike, but with a thrown weapon that has a chance of its own.
    CriticalStrike,
    /// A critical strike with a thrown weapon.
    ThrownCriticalStrike,
    /// A missile that passes through its target.
    Pierce,
}

/// A chance that a passive skill of a character gives, with what its items add to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassiveChance {
    /// What the chance is for.
    pub kind: PassiveChanceKind,
    /// The whole chance, in percent, rounded down.
    pub value: i64,
    /// The text of the game for that chance.
    pub text: String,
    /// The rolls that make it, in their order, those without a source left out.
    pub rolls: Vec<Roll>,
}

/// A roll of a chance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Roll {
    /// The chance of this roll alone, in percent, at most 100.
    pub chance: i64,
    /// What it adds to the whole chance: the values of the rolls add up to it.
    pub value: i64,
    /// The parts of `chance`, adding up to it.
    pub detail: Detail,
}

/// The chances that the passive skills of `character` give with its items of `weapon_set` and the
/// active skills of `choice`, their texts in `language`, and the lines of `advanced`, the advanced statistics of its items with
/// this weapon set, but those that these chances count.
///
/// A hit uses one weapon: two weapons of different masteries have a critical strike each, the one
/// of the right hand first. This rule is to check in the game. The line of the Deadly Strike of the
/// items stays beside the critical strike of a thrown weapon alone: it counts in the hand too.
pub fn character_passive_chances(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    choice: &AuraChoice,
    language: Language,
    mut advanced: Vec<AdvancedLine>,
) -> (Vec<PassiveChance>, Vec<AdvancedLine>) {
    let tables = CodecTables::game(kind);
    let skills = SkillsAndClasses::game(kind);
    let passives = counted_passives(kind, character, weapon_set, choice);
    let of_those = |stat: &str, counts: &dyn Fn(i32) -> bool| -> Vec<(Source, i64)> {
        let id = tables.stat_id(stat).expect("a stat of the game");
        passives
            .iter()
            .filter(|(skill, _)| counts(skill.skill_id))
            .map(|(skill, totals)| {
                let source = Source::Skill {
                    skill_id: skill.skill_id,
                    level: skill.level.with_items,
                };
                (source, totals.get(id))
            })
            .filter(|&(_, chance)| chance != 0)
            .collect()
    };
    let of_skills = |stat: &str| of_those(stat, &|_| true);
    let mastery_of = |weapon: &Weapon| {
        of_those("passive_mastery_melee_crit", &|skill_id| {
            let effects = skills.skill_effects(skill_id);
            let asked = &effects.expect("a skill with effects").passive_item_type;
            tables.is_type(&weapon.base.type_code, asked)
        })
    };
    let of_items = |stat: &str| -> Vec<(Source, i64)> {
        let lines = advanced.iter().filter(|line| line.stat == stat);
        lines
            .flat_map(|line| &line.detail)
            .map(|part| (part.source.clone(), part.value))
            .collect()
    };
    let critical_strike = of_skills("passive_critical_strike");
    let weapons = held_weapons(kind, character, weapon_set);
    let masteries = weapons.iter().flatten().map(mastery_of);
    let mut masteries: Vec<_> = masteries.filter(|mastery| !mastery.is_empty()).collect();
    // two weapons of the same mastery
    masteries.dedup();
    if masteries.is_empty() && !critical_strike.is_empty() {
        masteries.push(Vec::new());
    }
    let throwing_mastery = of_skills("passive_mastery_throw_crit");
    let pierce = of_skills("skill_pierce");
    let deadly_strike = of_items(DEADLY_STRIKE);
    let item_pierce = of_items(ITEM_PIERCE);

    let mut chances = Vec::new();
    let mut counted = Vec::new();
    for mastery in masteries {
        let rolls = vec![critical_strike.clone(), mastery, deadly_strike.clone()];
        chances.push(chance(PassiveChanceKind::CriticalStrike, rolls, language));
        counted.push(DEADLY_STRIKE);
    }
    if !throwing_mastery.is_empty() {
        let rolls = vec![critical_strike, throwing_mastery, deadly_strike];
        let kind = PassiveChanceKind::ThrownCriticalStrike;
        chances.push(chance(kind, rolls, language));
    }
    if !pierce.is_empty() {
        let rolls = vec![[pierce, item_pierce].concat()];
        chances.push(chance(PassiveChanceKind::Pierce, rolls, language));
        counted.push(ITEM_PIERCE);
    }
    advanced.retain(|line| !counted.contains(&line.stat));
    (chances, advanced)
}

/// The chance for `kind` that the successive `rolls` make, each one given by its sources, with
/// its text in `language`.
fn chance(
    kind: PassiveChanceKind,
    rolls: Vec<Vec<(Source, i64)>>,
    language: Language,
) -> PassiveChance {
    // the chance that every roll failed is `failed` out of `outcomes`
    let (mut failed, mut outcomes, mut value) = (1, 1, 0);
    let rolls = rolls
        .into_iter()
        .filter(|sources| !sources.is_empty())
        .map(|sources| {
            let (chance, detail) = capped(sources);
            failed *= 100 - chance;
            outcomes *= 100;
            let before = value;
            value = (outcomes - failed) * 100 / outcomes;
            Roll {
                chance,
                value: value - before,
                detail,
            }
        })
        .collect();
    let text_key = match kind {
        PassiveChanceKind::CriticalStrike | PassiveChanceKind::ThrownCriticalStrike => {
            "eskillincasemasteryX"
        }
        PassiveChanceKind::Pierce => "StrSkillPiercingChance",
    };
    let text = StringTable::game().get(text_key, language);
    PassiveChance {
        kind,
        value,
        text: format(text, &[Arg::Int(value)]),
        rolls,
    }
}

/// The sum of `sources`, at most 100, and its parts, closed by the cap.
fn capped(mut sources: Vec<(Source, i64)>) -> (i64, Detail) {
    let sum: i64 = sources.iter().map(|(_, part)| part).sum();
    let chance = sum.min(100);
    close(&mut sources, Source::Cap, chance);
    (chance, detail(sources))
}

#[cfg(test)]
mod tests {
    use d2r_save::character::Character;
    use d2r_save::item::{Item, ItemStat};
    use d2r_test_tag::tag;

    use super::{
        DEADLY_STRIKE, ITEM_PIERCE, PassiveChance, PassiveChanceKind, Roll,
        character_passive_chances,
    };
    use crate::codec_tables::CodecTables;
    use crate::game_mode::GameKind;
    use crate::language::Language;
    use crate::placement::attributes::WeaponSet;
    use crate::skills_and_classes::SkillsAndClasses;
    use crate::statistics::advanced::character_advanced_lines;
    use crate::statistics::auras::AuraChoice;
    use crate::statistics::passive_lines::tests::{
        AMAZON, BARBARIAN, LEFT_HAND, NECK, RIGHT_HAND, character, id, worn,
    };
    use crate::statistics::{Contribution, Source};
    use PassiveChanceKind::{CriticalStrike, Pierce, ThrownCriticalStrike};

    const DEADLY_STRIKE_PER_LEVEL: &str = "item_deadlystrike_perlevel";
    const WAIST: u8 = 8;

    /// Item of base `code` on the slot `slot`, that gives `value` to the statistic `stat`.
    fn giving(code: &str, slot: u8, stat: &str, value: i32) -> Item {
        let id = CodecTables::game(GameKind::Warlock).stat_id(stat);
        let given = ItemStat {
            id: id.expect(stat),
            layer: 0,
            value,
        };
        Item {
            stats: vec![given],
            ..worn(code, slot, &[])
        }
    }

    /// The chances of `character` with the weapon set I in `language`, and the names of the
    /// advanced statistics that stay.
    fn chances_in(
        kind: GameKind,
        character: &Character,
        language: Language,
    ) -> (Vec<PassiveChance>, Vec<&'static str>) {
        let set = WeaponSet::First;
        let advanced = character_advanced_lines(kind, character, set, language);
        let (chances, kept) = character_passive_chances(
            kind,
            character,
            set,
            &AuraChoice::default(),
            language,
            advanced,
        );
        (chances, kept.iter().map(|line| line.stat).collect())
    }

    /// The same in English.
    fn chances(character: &Character) -> (Vec<PassiveChance>, Vec<&'static str>) {
        chances_in(GameKind::Warlock, character, Language::En)
    }

    /// The kind, the value and the rolls (chance, value) of a chance.
    type Summary = (PassiveChanceKind, i64, Vec<(i64, i64)>);

    /// The [`Summary`] of each of `chances`.
    fn summary(chances: &[PassiveChance]) -> Vec<Summary> {
        let rolls = |chance: &PassiveChance| {
            let rolls = chance.rolls.iter();
            rolls.map(|roll| (roll.chance, roll.value)).collect()
        };
        chances
            .iter()
            .map(|chance| (chance.kind, chance.value, rolls(chance)))
            .collect()
    }

    /// The part `value` of the skill `name` at `level`.
    fn skill(name: &str, level: i64, value: i64) -> Contribution {
        let source = Source::Skill {
            skill_id: id(name),
            level,
        };
        Contribution { source, value }
    }

    /// The part `value` of the item at `index`.
    fn item(index: usize, value: i64) -> Contribution {
        let source = Source::Item { index };
        Contribution { source, value }
    }

    /// The part `value` of the cap.
    fn cap(value: i64) -> Contribution {
        let source = Source::Cap;
        Contribution { source, value }
    }

    #[tag(unit)]
    #[test]
    fn a_critical_strike_is_rolled_by_the_skill_then_by_the_items() {
        let amulet = giving("amu", NECK, DEADLY_STRIKE, 35);
        let amazon = character(AMAZON, &[("Critical Strike", 1)], vec![amulet]);
        // 16, then 35 % of the 84 others: 29.4
        let expected = |text: &str| PassiveChance {
            kind: CriticalStrike,
            value: 45,
            text: text.to_owned(),
            rolls: vec![
                Roll {
                    chance: 16,
                    value: 16,
                    detail: vec![skill("Critical Strike", 1, 16)],
                },
                Roll {
                    chance: 35,
                    value: 29,
                    detail: vec![item(0, 35)],
                },
            ],
        };
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            assert_eq!(
                chances_in(kind, &amazon, Language::En),
                (vec![expected("45% Chance of Critical Strike")], vec![])
            );
            assert_eq!(
                chances_in(kind, &amazon, Language::Fr),
                (
                    vec![expected("45% de chances d’infliger un coup critique")],
                    vec![]
                )
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_skill_without_any_item_makes_one_roll() {
        let points = [("Critical Strike", 1), ("Dodge", 1), ("Pierce", 1)];
        let (chances, _) = chances(&character(AMAZON, &points, vec![]));
        assert_eq!(
            summary(&chances),
            [
                (CriticalStrike, 16, vec![(16, 16)]),
                (Pierce, 23, vec![(23, 23)])
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_items_keep_their_lines_without_a_passive_skill() {
        let items = || {
            vec![
                giving("amu", NECK, DEADLY_STRIKE, 35),
                giving("zvb", WAIST, ITEM_PIERCE, 33),
            ]
        };
        let dodging = character(AMAZON, &[("Dodge", 1)], items());
        assert_eq!(
            chances(&dodging),
            (vec![], vec![DEADLY_STRIKE, ITEM_PIERCE])
        );
        // each chance only takes the line that it counts
        let critical = character(AMAZON, &[("Critical Strike", 1)], items());
        assert_eq!(chances(&critical).1, [ITEM_PIERCE]);
        let pierce = character(AMAZON, &[("Pierce", 1)], items());
        assert_eq!(chances(&pierce).1, [DEADLY_STRIKE]);
    }

    #[tag(unit)]
    #[test]
    fn the_three_rolls_follow_each_other() {
        // Critical Strike from an amulet, the mastery of the sword, then the items
        let items = vec![
            worn("amu", NECK, &[("Critical Strike", 1)]),
            giving("lsd", RIGHT_HAND, DEADLY_STRIKE, 20),
        ];
        let barbarian = character(BARBARIAN, &[("Blade Mastery", 1)], items);
        let (chances, kept) = chances(&barbarian);
        // 16; 5 % of 84: 20.2; 20 % of 79.8: 36.16
        assert_eq!(
            summary(&chances),
            [(CriticalStrike, 36, vec![(16, 16), (5, 4), (20, 16)])]
        );
        assert!(kept.is_empty());
    }

    #[tag(unit)]
    #[test]
    fn a_thrown_weapon_has_a_critical_strike_of_its_own() {
        let knife = || giving("tkf", RIGHT_HAND, DEADLY_STRIKE, 20);
        let points = [("Blade Mastery", 1), ("Throwing Mastery", 6)];
        let (both, kept) = chances(&character(BARBARIAN, &points, vec![knife()]));
        assert_eq!(
            summary(&both),
            [
                (CriticalStrike, 24, vec![(5, 5), (20, 19)]),
                (ThrownCriticalStrike, 35, vec![(19, 19), (20, 16)]),
                (Pierce, 30, vec![(30, 30)]),
            ]
        );
        assert_eq!(both[1].text, "35% Chance of Critical Strike");
        assert_eq!(both[2].text, "30% Chance to Pierce");
        assert!(kept.is_empty());
        // without a mastery of the hand, the throws alone have a line; the items keep theirs, that
        // counts in the hand
        let (thrown, kept) = chances(&character(BARBARIAN, &points[1..], vec![knife()]));
        assert_eq!(summary(&thrown), summary(&both)[1..]);
        assert_eq!(kept, [DEADLY_STRIKE]);
    }

    #[tag(unit)]
    #[test]
    fn critical_strike_counts_for_the_throws_too() {
        let items = vec![
            worn("amu", NECK, &[("Critical Strike", 1)]),
            worn("tkf", RIGHT_HAND, &[]),
        ];
        let (chances, _) = chances(&character(BARBARIAN, &[("Throwing Mastery", 6)], items));
        assert_eq!(
            summary(&chances)[..2],
            [
                (CriticalStrike, 16, vec![(16, 16)]),
                // 19 % of the 84 others: 15.96
                (ThrownCriticalStrike, 31, vec![(16, 16), (19, 15)]),
            ]
        );
    }

    /// The chances of a barbarian of level 6 in Blade Mastery and 12 in Axe Mastery, with
    /// `items`.
    fn with_two_masteries(items: Vec<Item>) -> (Vec<PassiveChance>, Vec<&'static str>) {
        let points = [("Blade Mastery", 6), ("Axe Mastery", 12)];
        chances(&character(BARBARIAN, &points, items))
    }

    #[tag(unit)]
    #[test]
    fn two_weapons_of_different_masteries_have_a_line_each_in_the_order_of_the_hands() {
        let deadly_strike = || giving("amu", NECK, DEADLY_STRIKE, 20);
        let with = |right, left| {
            with_two_masteries(vec![
                worn(right, RIGHT_HAND, &[]),
                worn(left, LEFT_HAND, &[]),
                deadly_strike(),
            ])
        };
        let sword = || (CriticalStrike, 35, vec![(19, 19), (20, 16)]);
        let axe = || (CriticalStrike, 40, vec![(25, 25), (20, 15)]);
        let (chances, kept) = with("lsd", "hax");
        assert_eq!(summary(&chances), [sword(), axe()]);
        assert_eq!(chances[0].rolls[0].detail, [skill("Blade Mastery", 6, 19)]);
        assert_eq!(chances[1].rolls[0].detail, [skill("Axe Mastery", 12, 25)]);
        assert!(kept.is_empty());
        assert_eq!(summary(&with("hax", "lsd").0), [axe(), sword()]);
    }

    #[tag(unit)]
    #[test]
    fn the_line_of_each_weapon_starts_with_critical_strike() {
        let (chances, _) = with_two_masteries(vec![
            worn("lsd", RIGHT_HAND, &[]),
            worn("hax", LEFT_HAND, &[]),
            worn("amu", NECK, &[("Critical Strike", 1)]),
        ]);
        // 19 % then 25 % of the 84 others: 15.96 and 21
        assert_eq!(
            summary(&chances),
            [
                (CriticalStrike, 31, vec![(16, 16), (19, 15)]),
                (CriticalStrike, 37, vec![(16, 16), (25, 21)]),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn two_weapons_have_one_line_when_one_mastery_counts() {
        let with = |right, left| {
            let weapons = vec![worn(right, RIGHT_HAND, &[]), worn(left, LEFT_HAND, &[])];
            summary(&with_two_masteries(weapons).0)
        };
        let sword = || [(CriticalStrike, 19, vec![(19, 19)])];
        assert_eq!(with("lsd", "lsd"), sword());
        // no mastery of a mace
        assert_eq!(with("lsd", "clb"), sword());
        assert_eq!(with("clb", "lsd"), sword());
        assert_eq!(with("clb", "clb"), []);
    }

    #[tag(unit)]
    #[test]
    fn two_thrown_weapons_have_one_line_for_the_throws() {
        let points = [
            ("Blade Mastery", 1),
            ("Axe Mastery", 12),
            ("Throwing Mastery", 6),
        ];
        let weapons = vec![worn("tkf", RIGHT_HAND, &[]), worn("tax", LEFT_HAND, &[])];
        assert_eq!(
            summary(&chances(&character(BARBARIAN, &points, weapons)).0),
            [
                (CriticalStrike, 5, vec![(5, 5)]),
                (CriticalStrike, 25, vec![(25, 25)]),
                (ThrownCriticalStrike, 19, vec![(19, 19)]),
                (Pierce, 30, vec![(30, 30)]),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_pierce_adds_the_skills_and_the_items_up_to_100() {
        let with = |belt| {
            let belt = giving("zvb", WAIST, ITEM_PIERCE, belt);
            let (mut chances, kept) = chances(&character(AMAZON, &[("Pierce", 1)], vec![belt]));
            assert!(kept.is_empty());
            chances.remove(0)
        };
        let pierce = |value, detail| PassiveChance {
            kind: Pierce,
            value,
            text: format!("{value}% Chance to Pierce"),
            rolls: vec![Roll {
                chance: value,
                value,
                detail,
            }],
        };
        let own = || skill("Pierce", 1, 23);
        assert_eq!(with(33), pierce(56, vec![own(), item(0, 33)]));
        assert_eq!(with(77), pierce(100, vec![own(), item(0, 77)]));
        assert_eq!(with(78), pierce(100, vec![own(), item(0, 78), cap(-1)]));
    }

    #[tag(unit)]
    #[test]
    fn a_roll_adds_its_sources_up_to_100() {
        let with = |first, second| {
            let items = vec![
                giving("amu", NECK, DEADLY_STRIKE, first),
                giving("zvb", WAIST, DEADLY_STRIKE, second),
            ];
            let amazon = character(AMAZON, &[("Critical Strike", 1)], items);
            chances(&amazon).0.remove(0).rolls.remove(1)
        };
        let roll = |chance, value, detail| Roll {
            chance,
            value,
            detail,
        };
        assert_eq!(with(20, 15), roll(35, 29, vec![item(0, 20), item(1, 15)]));
        assert_eq!(
            with(60, 50),
            roll(100, 84, vec![item(0, 60), item(1, 50), cap(-10)])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_deadly_strike_per_level_counts() {
        // 4 / 8 per level: 45 at level 90
        let amulet = giving("amu", NECK, DEADLY_STRIKE_PER_LEVEL, 4);
        let amazon = character(AMAZON, &[("Critical Strike", 1)], vec![amulet]);
        let (chances, kept) = chances(&amazon);
        // 45 % of the 84 others: 37.8
        assert_eq!(
            summary(&chances),
            [(CriticalStrike, 53, vec![(16, 16), (45, 37)])]
        );
        assert!(kept.is_empty());
    }

    /// The skills of the game that give one of these chances: a new one shows here.
    #[tag(unit)]
    #[test]
    fn the_skills_that_give_a_chance_are_these_in_both_kinds_of_game() {
        let mastery = "passive_mastery_melee_crit";
        let expected = [
            ("Critical Strike", "passive_critical_strike"),
            ("Pierce", "skill_pierce"),
            ("Blade Mastery", mastery),
            ("Axe Mastery", mastery),
            ("Mace Mastery", mastery),
            ("Pole Arm Mastery", mastery),
            ("Throwing Mastery", "passive_mastery_throw_crit"),
            ("Throwing Mastery", "skill_pierce"),
            ("Spear Mastery", mastery),
            ("Claw Mastery", mastery),
        ];
        let stats = [
            "passive_critical_strike",
            mastery,
            "passive_mastery_throw_crit",
            "skill_pierce",
        ];
        for (kind, of_the_warlock) in [
            (GameKind::Expansion, &[][..]),
            (GameKind::Warlock, &[("Levitate", mastery)][..]),
        ] {
            let skills = SkillsAndClasses::game(kind);
            let of_the_classes = (0..8).flat_map(|class| skills.class_skill_ids(class));
            let given: Vec<(&str, &str)> = of_the_classes
                .filter_map(|id| Some((id, skills.skill_effects(id)?)))
                .filter(|(_, effects)| effects.passive)
                .flat_map(|(id, effects)| {
                    let name = skills.skill(id).expect("a skill").skill.as_str();
                    let lines = effects.passive_stats.iter();
                    let lines = lines.map(move |line| (name, line.stat.as_str()));
                    lines.filter(|(_, stat)| stats.contains(stat))
                })
                .collect();
            assert_eq!(given, [&expected[..], of_the_warlock].concat(), "{kind:?}");
        }
    }
}
