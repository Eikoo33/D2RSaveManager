//! What the passive skills of a character give that no other value of its sheet shows: the chances
//! to dodge, the weapon requirements... Each one with the text that the game writes in the description of the
//! skill (`skilldesc.txt`). The speed of Increased Speed is not here: it is in the lines of the speeds
//! ([`speed_lines`](super::advanced::speed_lines)). The chances of critical strike and of pierce are not here: they count
//! the items too ([`passive_chances`](super::passive_chances)).

use d2r_game_data::codec_tables::CodecTables;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use d2r_game_data::skill_description::DescriptionLine;
use d2r_game_data::skill_use::SkillUse;
use d2r_game_data::skills_and_classes::SkillsAndClasses;
use d2r_game_data::string_table::StringTable;
use d2r_save::character::Character;

use super::auras::AuraChoice;
use super::damage::{Weapon, held_weapons};
use super::passives::passive_statistics;
use super::skills::CharacterSkill;
use super::timed_skills::levels_with;
use crate::describe::text_format::{Arg, format};
use crate::placement::attributes::{StatTotals, WeaponSet};

/// The statistics of the passive skills that no other value of the sheet shows (`itemstatcost.txt`),
/// each one after the formula of its line in the description of its skill (`skilldesc.txt`). The
/// names in four letters are those of `skillcalc.txt`. The line of the replenished quantity has no
/// number, so no formula.
const LINES: [(&str, &str); 7] = [
    ("dm12", "passive_dodge"),
    ("dm12", "passive_avoid"),
    ("dm12", "passive_evade"),
    ("dm12", "passive_weaponblock"),
    ("manc", "passive_mastery_noconsume"),
    ("mair", "passive_mastery_item_req_percent"),
    ("", "passive_mastery_replenish_oncrit"),
];

/// A passive skill of a character, with what it gives that no value of the sheet shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassiveSkillLines {
    /// Identifier of the skill (`*Id` of `skills.txt`).
    pub skill_id: i32,
    /// Its level with the items.
    pub level: i64,
    /// The texts of the game for what it gives, at least one.
    pub lines: Vec<String>,
}

/// The passive skills of `character` that give something that no value of its sheet shows, with
/// its items of `weapon_set` and the active skills of `choice`, their texts in `language`, in the
/// order of [`counted_passives`].
pub fn character_passive_lines(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    choice: &AuraChoice,
    language: Language,
) -> Vec<PassiveSkillLines> {
    let tables = CodecTables::game(kind);
    let skills = SkillsAndClasses::game(kind);
    counted_passives(kind, character, weapon_set, choice)
        .into_iter()
        .map(|(skill, totals)| {
            // the game writes the first line of the table at the bottom
            let description = skills.skill_description(skill.skill_id).iter().rev();
            PassiveSkillLines {
                skill_id: skill.skill_id,
                level: skill.level.with_items,
                lines: description
                    .filter_map(|line| text(tables, line, &totals, language))
                    .collect(),
            }
        })
        .filter(|skill| !skill.lines.is_empty())
        .collect()
}

/// The passive skills of `character` that count with its items of `weapon_set`, each one with the
/// statistics that it gives: those of its class in the order of the save, then those that its
/// items give. A skill that asks for a type of weapon (`passiveitype`) counts with a weapon of
/// this type that the character can use, in either hand. Battle Command raises their levels when
/// `choice` makes it active.
pub(super) fn counted_passives(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    choice: &AuraChoice,
) -> Vec<(CharacterSkill, StatTotals)> {
    let tables = CodecTables::game(kind);
    let skills = SkillsAndClasses::game(kind);
    let levels = levels_with(kind, character, weapon_set, choice);
    let weapons = held_weapons(kind, character, weapon_set);
    let has_weapon = |asked: &str| {
        let mut weapons = weapons.iter();
        asked.is_empty() || weapons.any(|weapon| is_of_type(tables, weapon.as_ref(), asked))
    };
    passive_statistics(tables, skills, &levels, has_weapon)
        .filter(|(skill, ..)| {
            let skill_use = skills.skill_use(skill.skill_id);
            has_both_weapons(tables, &weapons, skill_use.expect("a skill with effects"))
        })
        .map(|(skill, _, totals)| (skill.clone(), totals))
        .collect()
}

/// Whether the two hands hold what a skill of use `skill_use` asks for: a skill that names the weapon
/// of the other hand too (`itypeb1`) asks for one in each hand.
pub(super) fn has_both_weapons(
    tables: &CodecTables,
    weapons: &[Option<Weapon>; 2],
    skill_use: &SkillUse,
) -> bool {
    let [_, other_hand] = &skill_use.weapon_types;
    let asked = &other_hand.allowed;
    let is_asked = |weapon: &Option<Weapon>| {
        let mut asked = asked.iter();
        asked.any(|asked| is_of_type(tables, weapon.as_ref(), asked))
    };
    asked.is_empty() || weapons.iter().all(is_asked)
}

/// Whether `weapon` is of the type `asked`, or of one that descends from it.
fn is_of_type(tables: &CodecTables, weapon: Option<&Weapon>, asked: &str) -> bool {
    weapon.is_some_and(|weapon| tables.is_type(&weapon.base.type_code, asked))
}

/// The text of `line`, in the description of a skill that gives `totals`, in `language`; `None`
/// when it is not the line of a statistic of [`LINES`] that the skill gives.
fn text(
    tables: &CodecTables,
    line: &DescriptionLine,
    totals: &StatTotals,
    language: Language,
) -> Option<String> {
    let value = LINES
        .iter()
        .filter(|(formula, _)| *formula == line.formula)
        .map(|(_, stat)| totals.get(tables.stat_id(stat).expect("a stat of the game")))
        .find(|&value| value != 0)?;
    let text = StringTable::game().get(&line.text_key, language);
    Some(format(text, &[Arg::Int(value)]))
}

#[cfg(test)]
pub(super) mod tests {
    use std::collections::BTreeSet;

    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::item_stat::ItemStat;
    use d2r_game_data::language::Language;
    use d2r_game_data::skills_and_classes::SkillsAndClasses;
    use d2r_game_data::string_table::StringTable;
    use d2r_save::character::Character;
    use d2r_save::item::{Item, Mode};
    use d2r_test_tag::tag;

    use super::{character_passive_lines, counted_passives};
    use crate::placement::attributes::WeaponSet;
    use crate::statistics::auras::AuraChoice;

    /// Classes (`Character.class_id`).
    pub(in crate::statistics) const AMAZON: u8 = 0;
    pub(in crate::statistics) const BARBARIAN: u8 = 4;
    const ASSASSIN: u8 = 6;
    const WARLOCK: u8 = 7;

    /// Identifier of the statistic `item_nonclassskill` (`itemstatcost.txt`).
    const ANY_CLASS_SKILL: i32 = 97;

    pub(in crate::statistics) const NECK: u8 = 2;
    pub(in crate::statistics) const RIGHT_HAND: u8 = 4;
    pub(in crate::statistics) const LEFT_HAND: u8 = 5;
    const RIGHT_HAND_OF_SET_II: u8 = 11;

    /// The identifier of the skill `name`.
    pub(in crate::statistics) fn id(name: &str) -> i32 {
        let skills = SkillsAndClasses::game(GameKind::Warlock);
        skills.skill_named(name).expect(name).id
    }

    /// Item of base `code` on the slot `slot`, that gives the skills `skills` with their levels.
    pub(in crate::statistics) fn worn(code: &str, slot: u8, skills: &[(&str, i32)]) -> Item {
        Item {
            code: code.to_owned(),
            stats: skills
                .iter()
                .map(|&(name, value)| ItemStat {
                    id: ANY_CLASS_SKILL,
                    layer: id(name),
                    value,
                })
                .collect(),
            mode: Mode::Equipped,
            body_location: slot,
            ..Item::new(0)
        }
    }

    /// A character of class `class_id`, with the points `points` in its skills, wearing `items`.
    pub(in crate::statistics) fn character(
        class_id: u8,
        points: &[(&str, u8)],
        items: Vec<Item>,
    ) -> Character {
        let ids = SkillsAndClasses::game(GameKind::Warlock).class_skill_ids(class_id);
        let points: Vec<(i32, u8)> = points.iter().map(|&(name, n)| (id(name), n)).collect();
        let points_of = |skill: i32| points.iter().find(|&&(id, _)| id == skill);
        Character {
            class_id,
            level: 90,
            strength: 200,
            dexterity: 200,
            skills: std::array::from_fn(|index| points_of(ids[index]).map_or(0, |&(_, n)| n)),
            items,
            ..Character::default()
        }
    }

    /// The name, the level and the lines of each passive skill of `character` with
    /// `weapon_set`, in `language`.
    fn shown_with(
        character: &Character,
        weapon_set: WeaponSet,
        language: Language,
    ) -> Vec<(String, i64, Vec<String>)> {
        let kind = GameKind::Warlock;
        let names = SkillsAndClasses::game(kind);
        character_passive_lines(
            kind,
            character,
            weapon_set,
            &AuraChoice::default(),
            language,
        )
        .into_iter()
        .map(|skill| {
            let name = names.skill_name(StringTable::game(), skill.skill_id, language);
            (name, skill.level, skill.lines)
        })
        .collect()
    }

    /// The same with the weapon set I, in English.
    fn shown(character: &Character) -> Vec<(String, i64, Vec<String>)> {
        shown_with(character, WeaponSet::First, Language::En)
    }

    /// An entry of [`shown`].
    fn entry(name: &str, level: i64, lines: &[&str]) -> (String, i64, Vec<String>) {
        let lines = lines.iter().map(|&line| line.to_owned()).collect();
        (name.to_owned(), level, lines)
    }

    #[tag(unit)]
    #[test]
    fn a_passive_skill_gives_its_chance_at_its_level() {
        // dm12 with 10 and 65 at level 1: 10 + 55 × 15 / 100
        let amazon = character(AMAZON, &[("Dodge", 1)], vec![]);
        assert_eq!(shown(&amazon), [entry("Dodge", 1, &["18% chance"])]);
        assert_eq!(
            shown_with(&amazon, WeaponSet::Second, Language::Fr),
            [entry("Esquive", 1, &["18% de chances"])]
        );
    }

    #[tag(unit)]
    #[test]
    fn only_the_skills_whose_effect_no_other_value_shows_are_listed() {
        let points = [
            // in the chances of the skills and the items
            ("Critical Strike", 1),
            ("Dodge", 1),
            ("Avoid", 1),
            // its attack rating is in the statistics
            ("Penetrate", 1),
            ("Evade", 1),
            // in these chances too
            ("Pierce", 1),
        ];
        assert_eq!(
            shown(&character(AMAZON, &points, vec![])),
            [
                entry("Dodge", 1, &["18% chance"]),
                entry("Avoid", 1, &["24% chance"]),
                entry("Evade", 1, &["18% chance"]),
            ]
        );
        // the speed has a line in the advanced statistics
        let points = [
            ("Increased Stamina", 1),
            ("Iron Skin", 1),
            ("Increased Speed", 1),
            ("Natural Resistance", 1),
        ];
        assert_eq!(shown(&character(BARBARIAN, &points, vec![])), []);
    }

    #[tag(unit)]
    #[test]
    fn a_skill_that_an_item_gives_is_listed_after_those_of_the_class() {
        let amulet = worn("amu", NECK, &[("Dodge", 1), ("Evade", 2)]);
        let weapons = [RIGHT_HAND, LEFT_HAND].map(|hand| worn("ktr", hand, &[]));
        let items = [vec![amulet], weapons.to_vec()].concat();
        let assassin = character(ASSASSIN, &[("Weapon Block", 1)], items);
        assert_eq!(
            shown(&assassin),
            [
                entry("Weapon Block", 1, &["26% chance"]),
                entry("Dodge", 1, &["18% chance"]),
                entry("Evade", 2, &["24% chance"]),
            ]
        );
    }

    /// The names of the passive skills of `character` that count with `weapon_set`.
    fn counted(character: &Character, weapon_set: WeaponSet) -> Vec<String> {
        let kind = GameKind::Warlock;
        let names = SkillsAndClasses::game(kind);
        counted_passives(kind, character, weapon_set, &AuraChoice::default())
            .into_iter()
            .map(|(skill, _)| names.skill_name(StringTable::game(), skill.skill_id, Language::En))
            .collect()
    }

    #[tag(unit)]
    #[test]
    fn a_mastery_counts_with_a_weapon_of_its_type_in_either_hand() {
        let points = [("Blade Mastery", 1), ("Axe Mastery", 1)];
        let with = |weapons| counted(&character(BARBARIAN, &points, weapons), WeaponSet::First);
        assert!(with(vec![]).is_empty());
        assert_eq!(with(vec![worn("lsd", RIGHT_HAND, &[])]), ["Blade Mastery"]);
        assert_eq!(with(vec![worn("hax", LEFT_HAND, &[])]), ["Axe Mastery"]);
        let both = vec![worn("hax", RIGHT_HAND, &[]), worn("lsd", LEFT_HAND, &[])];
        assert_eq!(with(both), ["Blade Mastery", "Axe Mastery"]);
    }

    #[tag(unit)]
    #[test]
    fn a_mastery_follows_the_weapon_set() {
        let sword = worn("lsd", RIGHT_HAND_OF_SET_II, &[]);
        let barbarian = character(BARBARIAN, &[("Blade Mastery", 1)], vec![sword]);
        assert!(counted(&barbarian, WeaponSet::First).is_empty());
        assert_eq!(counted(&barbarian, WeaponSet::Second), ["Blade Mastery"]);
    }

    #[tag(unit)]
    #[test]
    fn a_weapon_that_the_character_cannot_use_gives_no_mastery() {
        let points = [("Blade Mastery", 1)];
        let mut weak = character(BARBARIAN, &points, vec![worn("lsd", RIGHT_HAND, &[])]);
        weak.strength = 1;
        assert!(counted(&weak, WeaponSet::First).is_empty());
    }

    #[tag(unit)]
    #[test]
    fn throwing_mastery_gives_what_only_the_thrown_weapons_have() {
        let points = [("Throwing Mastery", 6)];
        let with = |code| {
            let weapon = worn(code, RIGHT_HAND, &[]);
            shown(&character(BARBARIAN, &points, vec![weapon]))
        };
        assert_eq!(
            with("tkf"),
            [entry(
                "Throwing Mastery",
                6,
                &[
                    "36% Chance to not consume Quantity",
                    "Replenish Quantity on Critical Strike",
                ]
            )]
        );
        assert_eq!(with("lsd"), []);
    }

    #[tag(unit)]
    #[test]
    fn weapon_block_asks_for_a_claw_in_each_hand() {
        let points = [("Claw Mastery", 1), ("Weapon Block", 1)];
        let with = |weapons| shown(&character(ASSASSIN, &points, weapons));
        let block = entry("Weapon Block", 1, &["26% chance"]);
        let [claw, knife] = ["ktr", "dgr"].map(|code| move |hand| worn(code, hand, &[]));
        let two_claws = vec![claw(RIGHT_HAND), claw(LEFT_HAND)];
        assert_eq!(with(two_claws), [block]);
        assert_eq!(with(vec![claw(RIGHT_HAND)]), []);
        assert_eq!(with(vec![claw(LEFT_HAND)]), []);
        let beside_a_knife = vec![claw(RIGHT_HAND), knife(LEFT_HAND)];
        assert_eq!(with(beside_a_knife), []);
    }

    #[tag(unit)]
    #[test]
    fn levitate_lowers_the_requirements_of_the_weapon() {
        let points = [("Levitate", 1)];
        let with = |weapons| shown(&character(WARLOCK, &points, weapons));
        assert_eq!(with(vec![]), []);
        assert_eq!(
            with(vec![worn("lsd", RIGHT_HAND, &[])]),
            [entry("Levitation Mastery", 1, &["Weapon Requirements -2%"])]
        );
    }

    /// The passive skills of the classes that are listed, with any weapon: a new one of the game
    /// shows here when its line is that of a statistic of `LINES`.
    #[tag(unit)]
    #[test]
    fn the_skills_listed_are_these_in_both_kinds_of_game() {
        let expected = [
            "Dodge",
            "Avoid",
            "Evade",
            "Throwing Mastery",
            "Weapon Block",
        ];
        for (kind, of_the_warlock) in [
            (GameKind::Expansion, &[][..]),
            (GameKind::Warlock, &["Levitate"][..]),
        ] {
            let skills = SkillsAndClasses::game(kind);
            let weapons = ["ktr", "lsd", "hax", "clb", "vou", "spr", "tkf"];
            let listed: BTreeSet<i32> = (0..8)
                .flat_map(|class_id| {
                    weapons.map(|code| {
                        let held = [RIGHT_HAND, LEFT_HAND].map(|hand| worn(code, hand, &[]));
                        Character {
                            class_id,
                            level: 90,
                            strength: 200,
                            dexterity: 200,
                            skills: [1; 30],
                            items: held.to_vec(),
                            ..Character::default()
                        }
                    })
                })
                .flat_map(|character| {
                    character_passive_lines(
                        kind,
                        &character,
                        WeaponSet::First,
                        &AuraChoice::default(),
                        Language::En,
                    )
                })
                .map(|skill| skill.skill_id)
                .collect();
            let names: Vec<&str> = listed
                .into_iter()
                .map(|id| skills.skill(id).expect("a skill").skill.as_str())
                .collect();
            assert_eq!(names, [&expected[..], of_the_warlock].concat(), "{kind:?}");
        }
    }
}
