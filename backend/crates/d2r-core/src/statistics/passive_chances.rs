//! The chances that the passive skills of a character share with its items: the critical strike,
//! in the hand and with a thrown weapon, and the pierce. The chances of a critical strike are
//! successive rolls: a roll only counts when the ones before it failed. Those of the pierce add
//! up. No table gives these two rules, and the game shows no total with the skills.

use d2r_game_data::codec_tables::CodecTables;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use d2r_game_data::skills_and_classes::SkillsAndClasses;
use d2r_game_data::string_table::StringTable;
use d2r_save::character::Character;

use super::advanced::{AdvancedLine, advanced_lines};
use super::auras::AuraChoice;
use super::damage::{Weapon, character_weapons};
use super::passive_lines::counted_passives;
use super::{Contribution, Detail, Source, close, detail};
use crate::describe::text_format::{Arg, format};
use crate::placement::attributes::{WeaponSet, character_hit_totals};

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
    /// The index in `Character.items` of the weapon whose hits have it, when it is that of one of
    /// two weapons; `None` when both have it, or with a single weapon.
    pub weapon: Option<usize>,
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

/// The sources of a roll, each one with its chance.
type Chances = Vec<(Source, i64)>;

/// The hits of a character with a weapon.
struct Hits {
    /// The weapon, one of two; `None` when the character has no more than one weapon.
    weapon: Option<Weapon>,
    /// The Deadly Strike of the items that counts for these hits.
    deadly_strike: Chances,
    /// The pierce of the items that counts for them.
    pierce: Chances,
}

impl Hits {
    /// The hits with `weapon`, `lines` being the advanced statistics of the items for them.
    fn new(weapon: Option<Weapon>, lines: &[AdvancedLine]) -> Self {
        let of_items = |stat: &str| -> Chances {
            let lines = lines.iter().filter(|line| line.stat == stat);
            lines
                .flat_map(|line| &line.detail)
                .map(|part| (part.source.clone(), part.value))
                .collect()
        };
        Hits {
            weapon,
            deadly_strike: of_items(DEADLY_STRIKE),
            pierce: of_items(ITEM_PIERCE),
        }
    }
}

/// The chances that the passive skills of `character` give with its items of `weapon_set` and the
/// active skills of `choice`, their texts in `language`, and the lines of `advanced`, the advanced statistics of its items with
/// this weapon set, but those that these chances count.
///
/// A hit uses one weapon. Each of two weapons counts its own mastery, and what the items give to its
/// own hits: a line each, the one of the right hand first, or a single one when they are the same.
/// The lines of `advanced` are those of the right hand: they only leave for a chance of this hand.
/// The line of the Deadly Strike of the items stays beside the critical strike of a thrown weapon
/// alone: it counts in the hand too.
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
    // the passives that count ask for one of the weapons: with two, not always for that of the hits
    let counts = |skill_id: i32, hits: &Hits| {
        let effects = skills.skill_effects(skill_id);
        let asked = &effects.expect("a skill with effects").passive_item_type;
        let is_asked = |weapon: &Weapon| tables.is_type(&weapon.base.type_code, asked);
        asked.is_empty() || hits.weapon.as_ref().is_none_or(is_asked)
    };
    let of_skills = |stat: &str, hits: &Hits| -> Chances {
        let id = tables.stat_id(stat).expect("a stat of the game");
        passives
            .iter()
            .filter(|(skill, _)| counts(skill.skill_id, hits))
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
    let (first, second) = match character_weapons(kind, character, weapon_set) {
        Some([right, left]) => {
            let of_the_left = character_hit_totals(kind, character, weapon_set, right.index);
            let of_the_left = advanced_lines(kind, &of_the_left.into(), language);
            let left = Hits::new(Some(left), &of_the_left);
            (Hits::new(Some(right), &advanced), Some(left))
        }
        None => (Hits::new(None, &advanced), None),
    };
    let critical_strike = |hits: &Hits| {
        let skill = of_skills("passive_critical_strike", hits);
        let mastery = of_skills("passive_mastery_melee_crit", hits);
        let is_given = !(skill.is_empty() && mastery.is_empty());
        is_given.then(|| vec![skill, mastery, hits.deadly_strike.clone()])
    };
    let thrown_critical_strike = |hits: &Hits| {
        let mastery = of_skills("passive_mastery_throw_crit", hits);
        let skill = of_skills("passive_critical_strike", hits);
        (!mastery.is_empty()).then(|| vec![skill, mastery, hits.deadly_strike.clone()])
    };
    let pierce = |hits: &Hits| {
        let given = of_skills("skill_pierce", hits);
        (!given.is_empty()).then(|| vec![[given, hits.pierce.clone()].concat()])
    };

    // the advanced lines are those of the first hits
    if critical_strike(&first).is_some() {
        advanced.retain(|line| line.stat != DEADLY_STRIKE);
    }
    if pierce(&first).is_some() {
        advanced.retain(|line| line.stat != ITEM_PIERCE);
    }
    let hits: Vec<Hits> = [Some(first), second].into_iter().flatten().collect();
    let of = |kind, rolls: &dyn Fn(&Hits) -> Option<Vec<Chances>>| {
        lines_of(kind, &hits, rolls, language)
    };
    let chances = [
        of(PassiveChanceKind::CriticalStrike, &critical_strike),
        of(
            PassiveChanceKind::ThrownCriticalStrike,
            &thrown_critical_strike,
        ),
        of(PassiveChanceKind::Pierce, &pierce),
    ];
    (chances.concat(), advanced)
}

/// The chances for `kind` of the `hits`, whose `rolls` are `None` for the hits without this chance,
/// their texts in `language`. Two weapons that have the same chance by the same skills have one line,
/// with the items of the right hand in its detail.
fn lines_of(
    kind: PassiveChanceKind,
    hits: &[Hits],
    rolls: &dyn Fn(&Hits) -> Option<Vec<Chances>>,
    language: Language,
) -> Vec<PassiveChance> {
    let lines = hits.iter().filter_map(|hits| {
        Some(PassiveChance {
            weapon: hits.weapon.as_ref().map(|weapon| weapon.index),
            ..chance(kind, rolls(hits)?, language)
        })
    });
    let mut lines: Vec<PassiveChance> = lines.collect();
    if let [right, left] = &lines[..]
        && right.value == left.value
        && skills_of(right) == skills_of(left)
    {
        lines.truncate(1);
        lines[0].weapon = None;
    }
    lines
}

/// The parts that the skills give to `chance`.
fn skills_of(chance: &PassiveChance) -> Vec<&Contribution> {
    let parts = chance.rolls.iter().flat_map(|roll| &roll.detail);
    parts.filter(|part| part.source.is_skill()).collect()
}

/// The chance for `kind` that the successive `rolls` make, each one given by its sources, with
/// its text in `language`.
fn chance(kind: PassiveChanceKind, rolls: Vec<Chances>, language: Language) -> PassiveChance {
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
        weapon: None,
    }
}

/// The sum of `sources`, at most 100, and its parts, closed by the cap.
fn capped(mut sources: Chances) -> (i64, Detail) {
    let sum: i64 = sources.iter().map(|(_, part)| part).sum();
    let chance = sum.min(100);
    close(&mut sources, Source::Cap, chance);
    (chance, detail(sources))
}

#[cfg(test)]
mod tests {
    use d2r_game_data::codec_tables::CodecTables;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::item_stat::ItemStat;
    use d2r_game_data::language::Language;
    use d2r_game_data::skills_and_classes::SkillsAndClasses;
    use d2r_save::character::Character;
    use d2r_save::item::Item;
    use d2r_test_tag::tag;

    use super::{
        DEADLY_STRIKE, ITEM_PIERCE, PassiveChance, PassiveChanceKind, Roll,
        character_passive_chances,
    };
    use crate::placement::attributes::WeaponSet;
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
            weapon: None,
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

    /// The kind, the value and the weapon of each of `chances`.
    fn by_weapon(chances: &[PassiveChance]) -> Vec<(PassiveChanceKind, i64, Option<usize>)> {
        let chances = chances.iter();
        chances
            .map(|chance| (chance.kind, chance.value, chance.weapon))
            .collect()
    }

    /// The left weapon is the item 0 and the right one the item 1. Both are of base `left` and
    /// `right`, and give the Deadly Strike or the pierce `stat` of the second value.
    fn in_hands(stat: &str, left: (&str, i32), right: (&str, i32)) -> Vec<Item> {
        vec![
            giving(left.0, LEFT_HAND, stat, left.1),
            giving(right.0, RIGHT_HAND, stat, right.1),
        ]
    }

    #[tag(unit)]
    #[test]
    fn each_of_two_weapons_of_the_same_mastery_counts_its_own_deadly_strike() {
        let with = |left, right| {
            let mut items = in_hands(DEADLY_STRIKE, ("lsd", left), ("lsd", right));
            items.push(giving("amu", NECK, DEADLY_STRIKE, 10));
            with_two_masteries(items)
        };
        let (chances, kept) = with(20, 5);
        // 19 %, then 15 % and 30 % of the 81 others: 12.15 and 24.3
        assert_eq!(
            by_weapon(&chances),
            [(CriticalStrike, 31, Some(1)), (CriticalStrike, 43, Some(0))]
        );
        let of_the_items: Vec<_> = chances.iter().map(|c| c.rolls[1].detail.clone()).collect();
        assert_eq!(
            of_the_items,
            [
                vec![item(2, 10), item(1, 5)],
                vec![item(2, 10), item(0, 20)]
            ]
        );
        assert!(kept.is_empty());
        // the same value: one line, that names no weapon
        let (chances, kept) = with(5, 5);
        assert_eq!(by_weapon(&chances), [(CriticalStrike, 31, None)]);
        assert!(kept.is_empty());
    }

    #[tag(unit)]
    #[test]
    fn two_weapons_without_a_mastery_count_their_own_deadly_strike_after_critical_strike() {
        let mut items = in_hands(DEADLY_STRIKE, ("clb", 20), ("clb", 5));
        items.push(worn("amu", NECK, &[("Critical Strike", 1)]));
        // 16 %, then 5 % and 20 % of the 84 others: 4.2 and 16.8
        assert_eq!(
            by_weapon(&with_two_masteries(items).0),
            [(CriticalStrike, 20, Some(1)), (CriticalStrike, 32, Some(0))]
        );
    }

    /// Both masteries have the same chance: the lines name different skills.
    #[tag(unit)]
    #[test]
    fn two_masteries_of_the_same_chance_have_a_line_each() {
        let points = [("Blade Mastery", 6), ("Axe Mastery", 6)];
        let weapons = in_hands(DEADLY_STRIKE, ("hax", 5), ("lsd", 5));
        assert_eq!(
            by_weapon(&chances(&character(BARBARIAN, &points, weapons)).0),
            [(CriticalStrike, 23, Some(1)), (CriticalStrike, 23, Some(0))]
        );
    }

    /// The Deadly Strike of the advanced statistics is that of the right hand: it stays when no
    /// chance counts it.
    #[tag(unit)]
    #[test]
    fn the_deadly_strike_of_a_right_weapon_without_a_mastery_keeps_its_line() {
        let with = |left, right| {
            let (chances, kept) =
                with_two_masteries(in_hands(DEADLY_STRIKE, (left, 20), (right, 5)));
            (by_weapon(&chances), kept)
        };
        assert_eq!(
            with("lsd", "clb"),
            (vec![(CriticalStrike, 35, Some(0))], vec![DEADLY_STRIKE])
        );
        assert_eq!(
            with("clb", "lsd"),
            (vec![(CriticalStrike, 23, Some(1))], vec![])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_thrown_weapon_counts_its_own_bonuses_beside_a_weapon_that_is_not_thrown() {
        let points = [("Throwing Mastery", 6)];
        let of = |stat, left, right| {
            let weapons = in_hands(stat, left, right);
            let (chances, kept) = chances(&character(BARBARIAN, &points, weapons));
            (by_weapon(&chances), kept)
        };
        let (knife, sword) = (("tkf", 20), ("lsd", 5));
        for (left, right, thrown, kept) in [(knife, sword, 0, true), (sword, knife, 1, false)] {
            // 19 %, then 20 % of the 81 others: 35.2
            let throws = |critical, pierce| {
                vec![
                    (ThrownCriticalStrike, critical, Some(thrown)),
                    (Pierce, pierce, Some(thrown)),
                ]
            };
            assert_eq!(
                of(DEADLY_STRIKE, left, right),
                (throws(35, 30), vec![DEADLY_STRIKE])
            );
            // the pierce of the sword counts for its hits: its line stays
            let kept = if kept { vec![ITEM_PIERCE] } else { vec![] };
            assert_eq!(of(ITEM_PIERCE, left, right), (throws(19, 50), kept));
        }
    }

    #[tag(unit)]
    #[test]
    fn two_thrown_weapons_with_different_bonuses_have_a_line_each() {
        let points = [("Throwing Mastery", 6)];
        let of = |stat| {
            let weapons = in_hands(stat, ("tax", 20), ("tkf", 5));
            by_weapon(&chances(&character(BARBARIAN, &points, weapons)).0)
        };
        assert_eq!(
            of(DEADLY_STRIKE),
            [
                (ThrownCriticalStrike, 23, Some(1)),
                (ThrownCriticalStrike, 35, Some(0)),
                (Pierce, 30, None),
            ]
        );
        assert_eq!(
            of(ITEM_PIERCE),
            [
                (ThrownCriticalStrike, 19, None),
                (Pierce, 35, Some(1)),
                (Pierce, 50, Some(0)),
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
            weapon: None,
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
