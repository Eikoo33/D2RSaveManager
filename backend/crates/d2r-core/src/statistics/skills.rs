//! Skill levels of a character with the items of a weapon set, as the skill trees of the game
//! show them: the points invested in each skill of its class (the skills section of the
//! save), raised by the skill bonuses of its active items (`placement::attributes`: the items
//! it can use, worn with the weapon set or charms of its inventory, and the set bonuses they
//! make active), with the detail of each level by source. A skill without points invested is
//! only raised when a bonus names it (`item_singleskill`, `item_nonclassskill`); it then gets
//! every bonus that applies to it.

use std::collections::{BTreeMap, BTreeSet};

use d2r_game_data::game_kind::GameKind;
use d2r_game_data::item_stat::ItemStat;
use d2r_game_data::skills_and_classes::{SkillElement, SkillsAndClasses};
use d2r_save::character::Character;
use serde::Serialize;

use super::mercenary_skills::mercenary_skill_at;
use super::{SkillLevel, Source, detail};
use crate::placement::attributes::{
    ItemSource, WeaponSet, character_source_stats, mercenary_level, mercenary_source_stats,
};

/// Identifier of `item_addclassskills` (`itemstatcost.txt`), "+N to <class> Skill Levels",
/// the class in its parameter.
const CLASS_SKILLS: i32 = 83;
/// Identifier of `item_nonclassskill`, "+N to <skill>" of any class, the skill in its
/// parameter.
const NON_CLASS_SKILL: i32 = 97;
/// Identifier of `item_singleskill`, "+N to <skill> (<class> Only)", the skill in its
/// parameter.
const SINGLE_SKILL: i32 = 107;
/// Identifier of `item_allskills`, "+N to All Skills".
const ALL_SKILLS: i32 = 127;
/// Identifier of `item_elemskill`, "+N to Fire Skills", the element in its parameter (its
/// row in `elemtypes.txt`): it raises the skills of that element (`EType` of `skills.txt`),
/// of any class.
const ELEMENT_SKILLS: i32 = 126;
/// Identifier of `item_addskill_tab`, "+N to <tab> Skills (<class> Only)", its parameter the
/// class × 8 + the tab, the tab 0 to 2 being the tree 1 to 3 (`SkillPage` of
/// `skilldesc.txt`), the order of `StrSkillTab1` to `StrSkillTab3` of `charstats.txt`.
const SKILL_TAB: i32 = 188;
/// Identifier of `item_aura`, "Level N <aura> Aura When Equipped", the skill in its parameter
/// and its level in its value.
const AURA: i32 = 151;
/// Identifier of `item_charged_skill`, "Level N <skill> (N/N Charges)", its parameter the skill ×
/// 64 + its level, the charges left in the low byte of its value.
const CHARGED_SKILL: i32 = 204;

/// The level of a skill of a character.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CharacterSkill {
    /// Identifier of the skill (`*Id` of `skills.txt`).
    pub skill_id: i32,
    /// Its level: the points invested (`base`), the level with the items and its parts.
    pub level: SkillLevel,
}

/// The skill levels of a character with the items of a weapon set.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CharacterSkills {
    /// The skills of its class, in the order of the save
    /// ([`SkillsAndClasses::class_skill_ids`]).
    pub class: Vec<CharacterSkill>,
    /// The skills its items name (`item_nonclassskill`) that are not skills of its class,
    /// raised by the `item_allskills` too, sorted by identifier.
    pub items: Vec<CharacterSkill>,
    /// The skill bonuses of its active items that count for it, by source in the order of
    /// the sources, then by kind.
    pub bonuses: Vec<SkillBonus>,
    /// The auras its active items give when equipped (`item_aura`), sorted by identifier: the
    /// levels of the stats alone, those of a same aura added up, each source a line of the
    /// detail.
    pub auras: Vec<CharacterSkill>,
    /// The skills its active items cast by themselves or hold in charges, in the order of the
    /// sources.
    pub casts: Vec<ItemCast>,
}

/// What makes an item cast a skill.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CastTrigger {
    /// An attack (`item_skillonattack`).
    Attack,
    /// A hit (`item_skillonhit`), "on striking".
    Striking,
    /// A kill (`item_skillonkill`).
    Kill,
    /// A hit taken (`item_skillongethit`), "when struck".
    Struck,
    /// The wearer, with a charge (`item_charged_skill`).
    Charges,
}

impl CastTrigger {
    /// The trigger of the stat `id`. The casts at a level gained and at the death are left out: they
    /// are too rare to count.
    fn of_stat(id: i32) -> Option<CastTrigger> {
        match id {
            195 => Some(CastTrigger::Attack),
            196 => Some(CastTrigger::Kill),
            198 => Some(CastTrigger::Striking),
            201 => Some(CastTrigger::Struck),
            CHARGED_SKILL => Some(CastTrigger::Charges),
            _ => None,
        }
    }
}

/// A skill that an active item casts by itself or holds in charges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemCast {
    /// Identifier of the skill (`*Id` of `skills.txt`).
    pub skill_id: i32,
    /// Its level, that of the item: the bonuses to the skills do not raise it.
    pub level: i64,
    /// What makes the item cast it.
    pub trigger: CastTrigger,
    /// The chance to cast it, in percent, `None` for charges.
    pub chance: Option<i64>,
    /// The item, or the set bonus.
    pub source: Source,
}

/// What a skill bonus of an item raises.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SkillBonusKind {
    /// Every skill (`item_allskills`).
    AllSkills,
    /// The skills of the class of the character (`item_addclassskills`).
    ClassSkills,
    /// The skills of a tree of its class (`item_addskill_tab`).
    Tree {
        /// The tree, 1 to 3 (`SkillPage` of `skilldesc.txt`).
        page: u8,
    },
    /// The skills of an element (`item_elemskill`), of any class.
    ElementSkills {
        /// The element, its row in `elemtypes.txt` (1: fire), the `EType` of the skills.
        element: i32,
    },
    /// A skill of its class (`item_singleskill`).
    Skill {
        /// Identifier of the skill (`*Id` of `skills.txt`).
        skill_id: i32,
    },
    /// A skill of any class (`item_nonclassskill`).
    OtherSkill {
        /// Identifier of the skill (`*Id` of `skills.txt`).
        skill_id: i32,
    },
    /// An aura when equipped (`item_aura`), its value the level of the aura.
    Aura {
        /// Identifier of the skill (`*Id` of `skills.txt`).
        skill_id: i32,
    },
}

/// A skill bonus an active item (or a set bonus) gives to a character.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkillBonus {
    /// What it raises.
    pub kind: SkillBonusKind,
    /// The levels it adds, the sum of the stats of its source of that kind.
    pub value: i64,
    /// Where it comes from: an item, its own set bonuses or a whole set.
    pub source: Source,
}

/// The skill levels of `character` with the items of `weapon_set`, its skills read in
/// `skills`, its items in the tables of the kind of game `kind`.
pub fn character_skills(
    kind: GameKind,
    skills: &SkillsAndClasses,
    character: &Character,
    weapon_set: WeaponSet,
) -> CharacterSkills {
    let sources = character_source_stats(kind, character, weapon_set);
    let class_id = i32::from(character.class_id);
    let class: Vec<CharacterSkill> = skills
        .class_skill_tree(character.class_id)
        .into_iter()
        .zip(character.skills)
        .map(|(cell, points)| {
            let skill_id = cell.skill_id;
            let tab = 8 * class_id + i32::from(cell.page) - 1;
            let element = element_of(skills, skill_id);
            let raised = points > 0 || is_named(&sources, skill_id);
            let raises = |stat: &ItemStat| match stat.id {
                NON_CLASS_SKILL | SINGLE_SKILL => stat.layer == skill_id,
                ALL_SKILLS => raised,
                CLASS_SKILLS => raised && stat.layer == class_id,
                SKILL_TAB => raised && stat.layer == tab,
                ELEMENT_SKILLS => raised && element == Some(stat.layer),
                _ => false,
            };
            skill_level(skill_id, i64::from(points), &sources, raises)
        })
        .collect();
    let outside: BTreeSet<i32> = sources
        .iter()
        .flat_map(|(_, stats)| stats)
        .filter(|stat| {
            stat.id == NON_CLASS_SKILL && class.iter().all(|skill| skill.skill_id != stat.layer)
        })
        .map(|stat| stat.layer)
        .collect();
    let items = outside
        .into_iter()
        .map(|skill_id| {
            let element = element_of(skills, skill_id);
            skill_level(skill_id, 0, &sources, |stat| match stat.id {
                NON_CLASS_SKILL => stat.layer == skill_id,
                ALL_SKILLS => true,
                ELEMENT_SKILLS => element == Some(stat.layer),
                _ => false,
            })
        })
        .filter(|skill| skill.level.with_items > 0)
        .collect();
    let bonuses = skill_bonuses(&sources, class_id, &class, |element| {
        class
            .iter()
            .chain(&items)
            .any(|skill| element_of(skills, skill.skill_id) == Some(element))
    });
    CharacterSkills {
        class,
        items,
        bonuses,
        auras: item_auras(&sources),
        casts: item_casts(&sources),
    }
}

/// The auras the items the mercenary of `character` wears give when equipped (`item_aura`),
/// sorted by identifier, as [`CharacterSkills::auras`]: the items whose requirements it does
/// not meet are left out; empty without a mercenary, or when its type or its experience is
/// unknown. Its items are read in the tables of the kind of game `kind`.
pub fn mercenary_item_auras(kind: GameKind, character: &Character) -> Vec<CharacterSkill> {
    mercenary_level(kind, character).map_or_else(Vec::new, |mercenary| {
        item_auras(&mercenary_source_stats(kind, character, mercenary))
    })
}

/// The skills that the items worn by the mercenary of `character` cast by themselves, in the order of
/// the items: those that it can use, as for [`mercenary_item_auras`]. A mercenary does not use the
/// charges.
pub(super) fn mercenary_item_casts(kind: GameKind, character: &Character) -> Vec<ItemCast> {
    let casts = mercenary_level(kind, character).map_or_else(Vec::new, |mercenary| {
        item_casts(&mercenary_source_stats(kind, character, mercenary))
    });
    let casts = casts.into_iter();
    casts
        .filter(|cast| cast.trigger != CastTrigger::Charges)
        .collect()
}

/// The auras `sources` give when equipped (`item_aura`), sorted by identifier: the levels of
/// a same aura add up, the detail giving each source its level, in the order of the sources.
fn item_auras(sources: &[(ItemSource, Vec<ItemStat>)]) -> Vec<CharacterSkill> {
    let mut auras: BTreeMap<i32, Vec<(Source, i64)>> = BTreeMap::new();
    for (source, stats) in sources {
        for stat in stats.iter().filter(|stat| stat.id == AURA) {
            auras
                .entry(stat.layer)
                .or_default()
                .push((Source::from(source.clone()), i64::from(stat.value)));
        }
    }
    auras
        .into_iter()
        .map(|(skill_id, lines)| CharacterSkill {
            skill_id,
            level: SkillLevel {
                base: 0,
                with_items: lines.iter().map(|(_, level)| level).sum(),
                detail: detail(lines),
            },
        })
        .filter(|aura| aura.level.with_items > 0)
        .collect()
}

/// The skills that `sources` cast by themselves or hold in charges, in their order. Their
/// parameter is the skill × 64 + its level. Without a charge left, the skill cannot be used: it is
/// left out.
fn item_casts(sources: &[(ItemSource, Vec<ItemStat>)]) -> Vec<ItemCast> {
    let stats = sources
        .iter()
        .flat_map(|(source, stats)| stats.iter().map(move |stat| (source, stat)));
    stats
        .filter_map(|(source, stat)| {
            let trigger = CastTrigger::of_stat(stat.id)?;
            let chance = (trigger != CastTrigger::Charges).then_some(i64::from(stat.value));
            (chance.is_some() || stat.value & 0xFF > 0).then(|| ItemCast {
                skill_id: stat.layer >> 6,
                level: i64::from(stat.layer & 0x3F),
                trigger,
                chance,
                source: Source::from(source.clone()),
            })
        })
        .collect()
}

/// The element of the skill `skill_id` (`EType` of `skills.txt`) as its row in
/// `elemtypes.txt`, the parameter of `item_elemskill`, read in `skills`; `None` without one.
fn element_of(skills: &SkillsAndClasses, skill_id: i32) -> Option<i32> {
    skills
        .skill_element(skill_id)
        .map(SkillElement::elemtypes_row)
}

/// Whether a stat of `sources` names the skill `skill_id` (`item_singleskill` or
/// `item_nonclassskill`): a skill without points invested is only raised by the items when
/// one of them names it.
fn is_named(sources: &[(ItemSource, Vec<ItemStat>)], skill_id: i32) -> bool {
    sources
        .iter()
        .flat_map(|(_, stats)| stats)
        .any(|stat| matches!(stat.id, NON_CLASS_SKILL | SINGLE_SKILL) && stat.layer == skill_id)
}

/// The skill bonuses of `sources` that count for a character of class `class_id`, of skills
/// `class`, an element bonus when it `has_element`: by source, the stats of a same kind
/// summed, the bonuses at 0 left out.
fn skill_bonuses(
    sources: &[(ItemSource, Vec<ItemStat>)],
    class_id: i32,
    class: &[CharacterSkill],
    has_element: impl Fn(i32) -> bool,
) -> Vec<SkillBonus> {
    let kind_of = |stat: &ItemStat| match stat.id {
        ALL_SKILLS => Some(SkillBonusKind::AllSkills),
        CLASS_SKILLS if stat.layer == class_id => Some(SkillBonusKind::ClassSkills),
        SKILL_TAB => u8::try_from(stat.layer - 8 * class_id)
            .ok()
            .filter(|tab| *tab < 3)
            .map(|tab| SkillBonusKind::Tree { page: tab + 1 }),
        ELEMENT_SKILLS if has_element(stat.layer) => Some(SkillBonusKind::ElementSkills {
            element: stat.layer,
        }),
        SINGLE_SKILL if class.iter().any(|skill| skill.skill_id == stat.layer) => {
            Some(SkillBonusKind::Skill {
                skill_id: stat.layer,
            })
        }
        NON_CLASS_SKILL => Some(SkillBonusKind::OtherSkill {
            skill_id: stat.layer,
        }),
        AURA => Some(SkillBonusKind::Aura {
            skill_id: stat.layer,
        }),
        _ => None,
    };
    sources
        .iter()
        .flat_map(|(source, stats)| {
            let mut kinds: BTreeMap<SkillBonusKind, i64> = BTreeMap::new();
            for stat in stats {
                if let Some(kind) = kind_of(stat) {
                    *kinds.entry(kind).or_default() += i64::from(stat.value);
                }
            }
            kinds
                .into_iter()
                .filter(|(_, value)| *value != 0)
                .map(|(kind, value)| SkillBonus {
                    kind,
                    value,
                    source: Source::from(source.clone()),
                })
        })
        .collect()
}

/// The level of the skill `skill_id` of `base` points invested, raised by the stats of
/// `sources` that `raises`: a `Base` line, then the levels of each source, the lines at 0
/// left out.
fn skill_level(
    skill_id: i32,
    base: i64,
    sources: &[(ItemSource, Vec<ItemStat>)],
    raises: impl Fn(&ItemStat) -> bool,
) -> CharacterSkill {
    let lines: Vec<(Source, i64)> = std::iter::once((Source::Base, base))
        .chain(sources.iter().map(|(source, stats)| {
            let levels = stats
                .iter()
                .filter(|stat| raises(stat))
                .map(|stat| i64::from(stat.value))
                .sum();
            (Source::from(source.clone()), levels)
        }))
        .collect();
    CharacterSkill {
        skill_id,
        level: SkillLevel {
            base,
            with_items: lines.iter().map(|(_, value)| value).sum(),
            detail: detail(lines),
        },
    }
}

/// The position of the skill that sets a mercenary apart: `Skill2` of `hireling.txt`.
const VARIANT: usize = 1;

/// The skill of the mercenary of `character` that depends on its type (`Skill2` of
/// `hireling.txt`), at its level with the items it wears: an aura, a passive skill or a skill that
/// it casts. `None` without a mercenary, or when its type or its experience is unknown.
pub(super) fn mercenary_skill(
    kind: GameKind,
    skills: &SkillsAndClasses,
    character: &Character,
) -> Option<CharacterSkill> {
    mercenary_skill_at(kind, skills, character, VARIANT)
}

#[cfg(test)]
mod tests {
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::item_stat::ItemStat;
    use d2r_game_data::language::Language;
    use d2r_game_data::skills_and_classes::{SkillsAndClasses, tree_name};
    use d2r_game_data::string_table::StringTable;
    use d2r_save::character::Character;
    use d2r_save::item::{Item, Mode, QualityData};
    use d2r_test_tag::tag;

    use super::{
        CastTrigger, CharacterSkill, CharacterSkills, SkillBonus, SkillBonusKind, character_skills,
        mercenary_item_auras,
    };
    use crate::describe::item_describer::ItemDescriber;
    use crate::placement::attributes::WeaponSet;
    use crate::statistics::{Contribution, SkillLevel, Source};

    /// Identifier of the first skill of the Amazon, Magic Arrow (`skills.txt`).
    const MAGIC_ARROW: i32 = 6;
    /// Identifier of Fire Arrow, the second skill of the Amazon.
    const FIRE_ARROW: i32 = 7;
    /// Identifier of `item_addclassskills` (`itemstatcost.txt`), its parameter the class.
    const CLASS_SKILLS: i32 = 83;
    /// Identifier of `item_allskills`.
    const ALL_SKILLS: i32 = 127;
    /// Identifier of Exploding Arrow, a fire skill of the Amazon.
    const EXPLODING_ARROW: i32 = 16;
    /// Identifier of Fire Bolt, a fire skill of the Sorceress.
    const FIRE_BOLT: i32 = 36;
    /// Identifier of `item_elemskill`, its parameter the element.
    const ELEMENT_SKILLS: i32 = 126;
    /// The fire element (row of `elemtypes.txt`).
    const FIRE: i32 = 1;
    /// Identifiers of Fire Ball, Fire Wall, Meteor and Fire Mastery, skills of the Sorceress.
    const FIRE_BALL: i32 = 47;
    const FIRE_WALL: i32 = 51;
    const METEOR: i32 = 56;
    const FIRE_MASTERY: i32 = 61;
    /// Identifier of Teeth, a skill of the Necromancer.
    const TEETH: i32 = 67;
    /// Identifier of the strength stat.
    const STRENGTH: i32 = 0;
    /// Identifier of Teleport, a skill of the Sorceress.
    const TELEPORT: i32 = 54;
    /// Identifier of Battle Orders, a skill of the Barbarian.
    const BATTLE_ORDERS: i32 = 149;
    /// Identifier of Battle Command, a skill of the Barbarian.
    const BATTLE_COMMAND: i32 = 155;
    /// Identifier of `item_nonclassskill`, its parameter the skill.
    const SKILL: i32 = 97;
    /// Identifier of `item_singleskill`, its parameter the skill.
    const SINGLE_SKILL: i32 = 107;
    /// Identifier of `item_addskill_tab`, its parameter the class × 8 + the tab.
    const SKILL_TAB: i32 = 188;
    /// Identifier of Bash, first skill of the Barbarian, in his tree 1 (Combat Skills).
    const BASH: i32 = 126;
    /// Identifier of Blade Mastery, in the tree 2 of the Barbarian (Masteries).
    const BLADE_MASTERY: i32 = 127;
    /// Identifier of Howl, in the tree 3 of the Barbarian (Warcries).
    const HOWL: i32 = 130;
    /// Class identifier of the Amazon.
    const AMAZON: i32 = 0;
    /// Class identifier of the Sorceress.
    const SORCERESS: i32 = 1;
    /// Class identifier of the Barbarian.
    const BARBARIAN: i32 = 4;

    /// Item of base `code` worn on the slot `slot`, with `stats`: identifier, parameter
    /// (layer) and value.
    fn worn(code: &str, slot: u8, stats: &[(i32, i32, i32)]) -> Item {
        Item {
            code: code.to_owned(),
            stats: stats
                .iter()
                .map(|&(id, layer, value)| ItemStat { id, layer, value })
                .collect(),
            mode: Mode::Equipped,
            body_location: slot,
            ..Item::new(0)
        }
    }

    /// Amazon of level 50 wearing `items`, with `points` invested in her skills by their
    /// index in the order of the save.
    fn amazon(points: &[(usize, u8)], items: Vec<Item>) -> Character {
        let mut skills = [0; 30];
        for &(index, value) in points {
            skills[index] = value;
        }
        Character {
            class_id: 0,
            level: 50,
            strength: 100,
            dexterity: 100,
            skills,
            items,
            ..Character::default()
        }
    }

    /// The level of the skill `skill_id` among `skills`.
    fn level_of(skills: &CharacterSkills, skill_id: i32) -> CharacterSkill {
        skills
            .class
            .iter()
            .chain(&skills.items)
            .find(|skill| skill.skill_id == skill_id)
            .cloned()
            .expect("a skill listed")
    }

    /// The parts `lines`.
    fn detail(lines: &[(Source, i64)]) -> Vec<Contribution> {
        lines
            .iter()
            .map(|(source, value)| Contribution {
                source: source.clone(),
                value: *value,
            })
            .collect()
    }

    /// Skill `skill_id` of `base` points invested, raised to `with_items` by the parts
    /// `lines`.
    fn skill(skill_id: i32, base: i64, with_items: i64, lines: &[(Source, i64)]) -> CharacterSkill {
        CharacterSkill {
            skill_id,
            level: SkillLevel {
                base,
                with_items,
                detail: detail(lines),
            },
        }
    }

    /// The skill levels of `character` with the weapon set I.
    fn first_set(character: &Character) -> CharacterSkills {
        character_skills(
            GameKind::Warlock,
            SkillsAndClasses::game(GameKind::Warlock),
            character,
            WeaponSet::First,
        )
    }

    #[tag(unit)]
    #[test]
    fn without_items_the_levels_are_the_points_invested_in_the_order_of_the_save() {
        let mut points = [0; 30];
        points[0] = 1;
        points[29] = 5;
        let amazon = Character {
            class_id: 0,
            level: 50,
            skills: points,
            ..Character::default()
        };
        let expected: Vec<CharacterSkill> = (MAGIC_ARROW..)
            .zip(points)
            .map(|(skill_id, points)| {
                let base = i64::from(points);
                let lines = if base > 0 {
                    vec![(Source::Base, base)]
                } else {
                    vec![]
                };
                skill(skill_id, base, base, &lines)
            })
            .collect();
        assert_eq!(
            first_set(&amazon),
            CharacterSkills {
                class: expected,
                items: vec![],
                bonuses: vec![],
                auras: vec![],
                casts: vec![],
            }
        );
    }

    /// The parameter of a cast is the skill × 64 + its level. A value of charges is those left, and
    /// the highest number × 256. The casts at a level gained (199) and at the death (197) are left
    /// out, and so is a skill without a charge left.
    #[tag(unit)]
    #[test]
    fn the_items_give_the_skills_that_they_cast_or_hold_in_charges() {
        let of = |skill_id: i32, level: i32| skill_id * 64 + level;
        let first = [
            (195, of(38, 5), 10),
            (196, of(39, 6), 20),
            (197, of(40, 7), 30),
            (198, of(41, 8), 40),
            (199, of(42, 9), 50),
            (201, of(43, 10), 60),
        ];
        let charged = [(204, of(44, 11), 20 * 256 + 1), (204, of(45, 12), 20 * 256)];
        // more skills do not raise the level of a cast
        let more = (ALL_SKILLS, 0, 3);
        let items = vec![
            worn("amu", 2, &charged),
            worn("cap", 1, &[&first[..], &[more]].concat()),
        ];
        let casts = first_set(&amazon(&[], items)).casts;
        let given: Vec<_> = casts
            .iter()
            .map(|cast| (cast.skill_id, cast.level, cast.trigger, cast.chance))
            .collect();
        assert_eq!(
            given,
            [
                (38, 5, CastTrigger::Attack, Some(10)),
                (39, 6, CastTrigger::Kill, Some(20)),
                (41, 8, CastTrigger::Striking, Some(40)),
                (43, 10, CastTrigger::Struck, Some(60)),
                (44, 11, CastTrigger::Charges, None),
            ]
        );
        let sources = casts.into_iter().map(|cast| cast.source);
        let [helm, amulet] = [Source::Item { index: 1 }, Source::Item { index: 0 }];
        let mut expected = vec![helm; 4];
        expected.push(amulet);
        assert_eq!(sources.collect::<Vec<_>>(), expected);
    }

    #[tag(unit)]
    #[test]
    fn all_skills_and_the_class_skills_of_its_class_raise_the_learned_skills_by_source() {
        let items = vec![
            // +3 to Sorceress skills: another class, nothing
            worn("cap", 1, &[(CLASS_SKILLS, SORCERESS, 3)]),
            // +1 to all skills, +2 to Amazon skills; +10 to strength, no skill
            worn(
                "amu",
                2,
                &[
                    (ALL_SKILLS, 0, 1),
                    (CLASS_SKILLS, AMAZON, 2),
                    (STRENGTH, 0, 10),
                ],
            ),
        ];
        let skills = first_set(&amazon(&[(0, 1), (1, 2)], items));
        assert_eq!(
            level_of(&skills, MAGIC_ARROW),
            skill(
                MAGIC_ARROW,
                1,
                4,
                &[(Source::Base, 1), (Source::Item { index: 1 }, 3)]
            )
        );
        assert_eq!(
            level_of(&skills, FIRE_ARROW),
            skill(
                FIRE_ARROW,
                2,
                5,
                &[(Source::Base, 2), (Source::Item { index: 1 }, 3)]
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_tab_bonus_raises_the_learned_skills_of_the_tree_of_its_tab_in_its_class() {
        let items = vec![
            // +1 to Warcries (Barbarian Only): tab 2, tree 3
            worn("cap", 1, &[(SKILL_TAB, BARBARIAN << 3 | 2, 1)]),
            // +2 to Combat Skills (Barbarian Only): tab 0, tree 1
            worn("amu", 2, &[(SKILL_TAB, BARBARIAN << 3, 2)]),
            // +3 to Bow and Crossbow Skills (Amazon Only): another class, nothing
            worn("rin", 6, &[(SKILL_TAB, AMAZON << 3, 3)]),
        ];
        let barbarian = Character {
            class_id: 4,
            ..amazon(&[(0, 1), (1, 1), (4, 1)], items)
        };
        let skills = first_set(&barbarian);
        let levels: Vec<(i32, i64, Vec<Contribution>)> = [BASH, BLADE_MASTERY, HOWL]
            .into_iter()
            .map(|id| {
                let skill = level_of(&skills, id);
                (id, skill.level.with_items, skill.level.detail)
            })
            .collect();
        assert_eq!(
            levels,
            vec![
                (
                    BASH,
                    3,
                    detail(&[(Source::Base, 1), (Source::Item { index: 1 }, 2)])
                ),
                (BLADE_MASTERY, 1, detail(&[(Source::Base, 1)])),
                (
                    HOWL,
                    2,
                    detail(&[(Source::Base, 1), (Source::Item { index: 0 }, 1)])
                ),
            ]
        );
        assert_eq!(
            skills.bonuses,
            vec![
                bonus(
                    SkillBonusKind::Tree { page: 3 },
                    1,
                    Source::Item { index: 0 }
                ),
                bonus(
                    SkillBonusKind::Tree { page: 1 },
                    2,
                    Source::Item { index: 1 }
                ),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_bonus_to_a_skill_raises_that_skill_alone() {
        let items = vec![
            // +2 to Magic Arrow (Amazon Only), +1 to Magic Arrow
            worn(
                "amu",
                2,
                &[(SINGLE_SKILL, MAGIC_ARROW, 2), (SKILL, MAGIC_ARROW, 1)],
            ),
        ];
        let skills = first_set(&amazon(&[(0, 1), (1, 1)], items));
        assert_eq!(
            level_of(&skills, MAGIC_ARROW),
            skill(
                MAGIC_ARROW,
                1,
                4,
                &[(Source::Base, 1), (Source::Item { index: 0 }, 3)]
            )
        );
        assert_eq!(
            level_of(&skills, FIRE_ARROW),
            skill(FIRE_ARROW, 1, 1, &[(Source::Base, 1)])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_skill_without_points_and_no_bonus_naming_it_stays_at_0() {
        let items = vec![worn(
            "amu",
            2,
            &[
                (ALL_SKILLS, 0, 1),
                (CLASS_SKILLS, AMAZON, 1),
                (SKILL_TAB, AMAZON << 3, 1),
            ],
        )];
        let skills = first_set(&amazon(&[], items));
        assert_eq!(
            level_of(&skills, MAGIC_ARROW),
            skill(MAGIC_ARROW, 0, 0, &[])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_skill_without_points_named_by_a_bonus_gets_every_bonus_of_its_class() {
        let items = vec![
            // +2 to Magic Arrow (Amazon Only)
            worn("amu", 2, &[(SINGLE_SKILL, MAGIC_ARROW, 2)]),
            // +1 to all skills, +1 to Amazon skills, +1 to Bow and Crossbow Skills
            worn(
                "cap",
                1,
                &[
                    (ALL_SKILLS, 0, 1),
                    (CLASS_SKILLS, AMAZON, 1),
                    (SKILL_TAB, AMAZON << 3, 1),
                ],
            ),
        ];
        let skills = first_set(&amazon(&[], items));
        assert_eq!(
            level_of(&skills, MAGIC_ARROW),
            skill(
                MAGIC_ARROW,
                0,
                5,
                &[
                    (Source::Item { index: 1 }, 3),
                    (Source::Item { index: 0 }, 2)
                ]
            )
        );
        // Fire Arrow, no point, no bonus naming it: nothing
        assert_eq!(level_of(&skills, FIRE_ARROW), skill(FIRE_ARROW, 0, 0, &[]));
    }

    #[tag(unit)]
    #[test]
    fn the_skills_of_the_items_outside_the_class_are_listed_by_identifier_with_their_sources() {
        let items = vec![
            // +1 to Battle Orders, +1 to Battle Command
            worn(
                "cap",
                1,
                &[(SKILL, BATTLE_ORDERS, 1), (SKILL, BATTLE_COMMAND, 1)],
            ),
            // +2 to Teleport, +1 to Magic Arrow: a skill of the class, in the trees, with
            // the +1 to all skills
            worn(
                "amu",
                2,
                &[
                    (SKILL, TELEPORT, 2),
                    (SKILL, MAGIC_ARROW, 1),
                    (ALL_SKILLS, 0, 1),
                ],
            ),
            // +1 to Teleport; -2 to Battle Command: a skill brought back to 0, the +1 to all
            // skills counted, is not listed
            worn(
                "rin",
                6,
                &[(SKILL, TELEPORT, 1), (SKILL, BATTLE_COMMAND, -2)],
            ),
        ];
        let skills = first_set(&amazon(&[], items));
        // named by their bonuses, they get the +1 to all skills too
        assert_eq!(
            skills.items,
            vec![
                skill(
                    TELEPORT,
                    0,
                    4,
                    &[
                        (Source::Item { index: 1 }, 3),
                        (Source::Item { index: 2 }, 1)
                    ]
                ),
                skill(
                    BATTLE_ORDERS,
                    0,
                    2,
                    &[
                        (Source::Item { index: 0 }, 1),
                        (Source::Item { index: 1 }, 1)
                    ]
                ),
            ]
        );
        assert_eq!(
            level_of(&skills, MAGIC_ARROW),
            skill(MAGIC_ARROW, 0, 2, &[(Source::Item { index: 1 }, 2)])
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_the_character_cannot_use_gives_nothing() {
        // a Barbarian helm on an Amazon: +2 to all skills, +1 to Teleport
        let items = vec![worn("ba1", 1, &[(ALL_SKILLS, 0, 2), (SKILL, TELEPORT, 1)])];
        let skills = first_set(&amazon(&[(0, 1)], items));
        assert_eq!(
            level_of(&skills, MAGIC_ARROW),
            skill(MAGIC_ARROW, 1, 1, &[(Source::Base, 1)])
        );
        assert_eq!(skills.items, vec![]);
    }

    /// Bonus `kind` of `value` levels given by `source`.
    fn bonus(kind: SkillBonusKind, value: i64, source: Source) -> SkillBonus {
        SkillBonus {
            kind,
            value,
            source,
        }
    }

    #[tag(unit)]
    #[test]
    fn the_skill_bonuses_that_count_for_the_class_are_listed_by_source_then_kind_summed() {
        let items = vec![
            worn(
                "cap",
                1,
                &[
                    // another class: nothing
                    (CLASS_SKILLS, SORCERESS, 3),
                    (SKILL_TAB, BARBARIAN << 3, 1),
                    (SINGLE_SKILL, BASH, 3),
                    // a tab outside the three trees: nothing
                    (SKILL_TAB, AMAZON << 3 | 3, 1),
                    (STRENGTH, 0, 10),
                    (SKILL, TELEPORT, 2),
                    (SINGLE_SKILL, MAGIC_ARROW, 1),
                    (SKILL_TAB, AMAZON << 3 | 2, 2),
                    (CLASS_SKILLS, AMAZON, 1),
                    (ALL_SKILLS, 0, 1),
                    // the same bonus twice on an item: summed
                    (SKILL, TELEPORT, 1),
                ],
            ),
            worn(
                "amu",
                2,
                &[
                    (SKILL, BATTLE_ORDERS, 1),
                    // bonuses adding up to 0: not listed
                    (SKILL, MAGIC_ARROW, 1),
                    (SKILL, MAGIC_ARROW, -1),
                    (ALL_SKILLS, 0, 2),
                ],
            ),
        ];
        // no point invested: the bonuses are listed all the same
        let skills = first_set(&amazon(&[], items));
        let cap = || Source::Item { index: 0 };
        let amulet = || Source::Item { index: 1 };
        assert_eq!(
            skills.bonuses,
            vec![
                bonus(SkillBonusKind::AllSkills, 1, cap()),
                bonus(SkillBonusKind::ClassSkills, 1, cap()),
                bonus(SkillBonusKind::Tree { page: 3 }, 2, cap()),
                bonus(
                    SkillBonusKind::Skill {
                        skill_id: MAGIC_ARROW
                    },
                    1,
                    cap()
                ),
                bonus(SkillBonusKind::OtherSkill { skill_id: TELEPORT }, 3, cap()),
                bonus(SkillBonusKind::AllSkills, 2, amulet()),
                bonus(
                    SkillBonusKind::OtherSkill {
                        skill_id: BATTLE_ORDERS
                    },
                    1,
                    amulet()
                ),
            ]
        );
    }

    /// Set item of row `row` of `setitems.txt` and of base `code`, worn on `slot`, with
    /// `stats` (identifier, parameter, value) in its own set bonus list 1.
    fn set_piece(code: &str, row: u16, slot: u8, stats: &[(i32, i32, i32)]) -> Item {
        let own = worn(code, slot, stats).stats;
        Item {
            quality: QualityData::Set { row },
            set_bonus_mask: u8::from(!own.is_empty()),
            set_bonus_stats: vec![own],
            ..worn(code, slot, &[])
        }
    }

    #[tag(unit)]
    #[test]
    fn the_own_set_bonuses_and_the_whole_sets_raise_the_skills() {
        let items = vec![
            // Cathan's Seal, +1 to all skills with 2 pieces of Cathan's Traps
            set_piece("rin", 29, 6, &[(ALL_SKILLS, 0, 1)]),
            set_piece("amu", 28, 2, &[]),
            // Hwanin's Majesty, +2 to all skills with its four pieces
            set_piece("xrn", 108, 1, &[]),
            set_piece("xcl", 109, 3, &[]),
            set_piece("mbl", 110, 8, &[]),
            set_piece("9vo", 111, 4, &[]),
        ];
        // a strong Amazon of level 90, who can use every piece
        let character = Character {
            level: 90,
            strength: 200,
            ..amazon(&[(0, 1)], items)
        };
        let skills = first_set(&character);
        assert_eq!(
            level_of(&skills, MAGIC_ARROW),
            skill(
                MAGIC_ARROW,
                1,
                4,
                &[
                    (Source::Base, 1),
                    (Source::OwnSetBonus { index: 0 }, 1),
                    (
                        Source::SetBonus {
                            set_key: "Hwanin's Majesty".to_owned(),
                            pieces: 4
                        },
                        2
                    ),
                ]
            )
        );
        assert_eq!(
            skills.bonuses,
            vec![
                bonus(
                    SkillBonusKind::AllSkills,
                    1,
                    Source::OwnSetBonus { index: 0 }
                ),
                bonus(
                    SkillBonusKind::AllSkills,
                    2,
                    Source::SetBonus {
                        set_key: "Hwanin's Majesty".to_owned(),
                        pieces: 4
                    }
                ),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_element_bonus_raises_the_raised_skills_of_its_element_of_any_class() {
        let items = vec![
            // +2 to Fire Bolt, a fire skill of the Sorceress, +1 to Teleport, of no element
            worn("amu", 2, &[(SKILL, FIRE_BOLT, 2), (SKILL, TELEPORT, 1)]),
            // +1 to Fire Skills
            worn("lgl", 10, &[(ELEMENT_SKILLS, FIRE, 1)]),
        ];
        // Magic Arrow (no element) and Fire Arrow (fire) learned, Exploding Arrow (fire) not
        let skills = first_set(&amazon(&[(0, 1), (1, 1)], items));
        let amulet = || Source::Item { index: 0 };
        let gloves = || Source::Item { index: 1 };
        assert_eq!(
            level_of(&skills, MAGIC_ARROW),
            skill(MAGIC_ARROW, 1, 1, &[(Source::Base, 1)])
        );
        assert_eq!(
            level_of(&skills, FIRE_ARROW),
            skill(FIRE_ARROW, 1, 2, &[(Source::Base, 1), (gloves(), 1)])
        );
        assert_eq!(
            level_of(&skills, EXPLODING_ARROW),
            skill(EXPLODING_ARROW, 0, 0, &[])
        );
        assert_eq!(
            skills.items,
            vec![
                skill(FIRE_BOLT, 0, 3, &[(amulet(), 2), (gloves(), 1)]),
                skill(TELEPORT, 0, 1, &[(amulet(), 1)]),
            ]
        );
        assert_eq!(
            skills.bonuses.last(),
            Some(&bonus(
                SkillBonusKind::ElementSkills { element: FIRE },
                1,
                gloves()
            ))
        );
    }

    #[tag(unit)]
    #[test]
    fn an_element_bonus_counts_only_with_a_skill_of_its_element() {
        // a Barbarian, no fire skill of his own: +1 to Fire Skills is not listed
        let gloves = worn("lgl", 10, &[(ELEMENT_SKILLS, FIRE, 1)]);
        let barbarian = Character {
            class_id: 4,
            ..amazon(&[(0, 1)], vec![gloves.clone()])
        };
        assert_eq!(first_set(&barbarian).bonuses, vec![]);
        // with Fire Bolt from an item, it is
        let amulet = worn("amu", 2, &[(SKILL, FIRE_BOLT, 1)]);
        let barbarian = Character {
            items: vec![gloves, amulet],
            ..barbarian
        };
        assert_eq!(
            first_set(&barbarian).bonuses,
            vec![
                bonus(
                    SkillBonusKind::OtherSkill {
                        skill_id: FIRE_BOLT
                    },
                    1,
                    Source::Item { index: 1 }
                ),
                bonus(
                    SkillBonusKind::ElementSkills { element: FIRE },
                    1,
                    Source::Item { index: 0 }
                ),
            ]
        );
    }

    /// For each class and each of its tabs: the text the game gives to `item_addskill_tab` of
    /// that class and tab, the name of the tree the game shows, and the first skill of that
    /// tree (the skill trees of the game: Magic Arrow is a Bow and Crossbow skill...).
    const TABS: [(u8, i32, &str, &str, i32); 24] = [
        (0, 0, "+1 to Bow and Crossbow Skills", "Bow and Crossbow", 6),
        (
            0,
            1,
            "+1 to Passive and Magic Skills",
            "Passive and Magic",
            8,
        ),
        (
            0,
            2,
            "+1 to Javelin and Spear Skills",
            "Javelin and Spear",
            10,
        ),
        (1, 0, "+1 to Fire Skills", "Fire Spells", 36),
        (1, 1, "+1 to Lightning Skills", "Lightning Spells", 38),
        (1, 2, "+1 to Cold Skills", "Cold Spells", 39),
        (2, 0, "+1 to Curses", "Curses", 66),
        (2, 1, "+1 to Poison and Bone Skills", "Poison and Bone", 67),
        (2, 2, "+1 to Summoning Skills", "Summoning", 70),
        (3, 0, "+1 to Combat Skills", "Combat Skills", 96),
        (3, 1, "+1 to Offensive Auras", "Offensive Auras", 98),
        (3, 2, "+1 to Defensive Auras", "Defensive Auras", 99),
        (4, 0, "+1 to Combat Skills", "Combat Skills", 126),
        (4, 1, "+1 to Masteries", "Combat Masteries", 127),
        (4, 2, "+1 to Warcries", "Warcries", 130),
        (5, 0, "+1 to Summoning Skills", "Summoning", 221),
        (5, 1, "+1 to Shape Shifting Skills", "Shape Shifting", 223),
        (5, 2, "+1 to Elemental Skills", "Elemental", 225),
        (6, 0, "+1 to Traps", "Traps", 251),
        (6, 1, "+1 to Shadow Disciplines", "Shadow Disciplines", 252),
        (6, 2, "+1 to Martial Arts", "Martial Arts", 254),
        (7, 0, "+1 to Demon Skills", "Demon", 373),
        (7, 1, "+1 to Eldritch Skills", "Eldritch", 383),
        (7, 2, "+1 to Chaos Skills", "Chaos", 393),
    ];

    #[tag(unit)]
    #[test]
    fn the_tab_of_a_tab_bonus_is_the_tree_of_its_page_for_every_class() {
        let describer = ItemDescriber::game(GameKind::Warlock);
        let strings = StringTable::game();
        let game = SkillsAndClasses::game(GameKind::Warlock);
        for (class_id, tab, text, tree, first_skill) in TABS {
            let layer = 8 * i32::from(class_id) + tab;
            let stat = ItemStat {
                id: SKILL_TAB,
                layer,
                value: 1,
            };
            // the game describes the bonus as a bonus of that tab of that class
            let lines = describer.describe_stats(std::slice::from_ref(&stat), 90, Language::En);
            assert!(lines[0].starts_with(text), "{class_id} {tab}: {lines:?}");
            // a character of that class with a point in every skill
            let character = Character {
                class_id,
                ..amazon(&[], vec![worn("amu", 2, &[(SKILL_TAB, layer, 1)])])
            };
            let character = Character {
                skills: [1; 30],
                ..character
            };
            let skills = first_set(&character);
            let raised: Vec<i32> = skills
                .class
                .iter()
                .filter(|skill| skill.level.with_items == 2)
                .map(|skill| skill.skill_id)
                .collect();
            // the skills raised are those of the page tab + 1, the tree of that name
            let page = u8::try_from(tab + 1).expect("a page");
            let of_the_page: Vec<i32> = game
                .class_skill_tree(class_id)
                .into_iter()
                .filter(|cell| cell.page == page)
                .map(|cell| cell.skill_id)
                .collect();
            assert_eq!(raised, of_the_page, "{class_id} {tab}");
            assert!(raised.contains(&first_skill), "{class_id} {tab}");
            assert_eq!(tree_name(strings, class_id, page, Language::En), tree);
            assert_eq!(
                skills.bonuses,
                vec![bonus(
                    SkillBonusKind::Tree { page },
                    1,
                    Source::Item { index: 0 }
                )]
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn the_partial_and_full_set_bonuses_raise_the_skills_they_name() {
        // Trang-Oul's Avatar on a Necromancer: +18 to Fire Ball with 2 pieces, +13 to Fire
        // Wall with 3, +10 to Meteor with 4, +3 to Necromancer skills and +3 to Fire Mastery
        // with the 5 (`sets.txt`)
        let pieces = || {
            vec![
                set_piece("uh9", 85, 1, &[]),
                set_piece("xul", 86, 3, &[]),
                set_piece("ne9", 87, 5, &[]),
                set_piece("xmg", 88, 10, &[]),
                set_piece("utc", 89, 8, &[]),
            ]
        };
        let necromancer = |items: Vec<Item>| Character {
            class_id: 2,
            level: 90,
            strength: 200,
            // a point in Teeth
            ..amazon(&[(1, 1)], items)
        };
        let set = |pieces| Source::SetBonus {
            set_key: "Trang-Oul's Avatar".to_owned(),
            pieces,
        };
        // three pieces: Fire Ball and Fire Wall
        let three = first_set(&necromancer(pieces().into_iter().take(3).collect()));
        assert_eq!(
            three.items,
            vec![
                skill(FIRE_BALL, 0, 18, &[(set(3), 18)]),
                skill(FIRE_WALL, 0, 13, &[(set(3), 13)]),
            ]
        );
        assert_eq!(
            level_of(&three, TEETH),
            skill(TEETH, 1, 1, &[(Source::Base, 1)])
        );
        // the five: Meteor, Fire Mastery and the Necromancer skills too
        let five = first_set(&necromancer(pieces()));
        assert_eq!(
            five.items,
            vec![
                skill(FIRE_BALL, 0, 18, &[(set(5), 18)]),
                skill(FIRE_WALL, 0, 13, &[(set(5), 13)]),
                skill(METEOR, 0, 10, &[(set(5), 10)]),
                skill(FIRE_MASTERY, 0, 3, &[(set(5), 3)]),
            ]
        );
        assert_eq!(
            level_of(&five, TEETH),
            skill(TEETH, 1, 4, &[(Source::Base, 1), (set(5), 3)])
        );
        let other = |skill_id| SkillBonusKind::OtherSkill { skill_id };
        assert_eq!(
            five.bonuses,
            vec![
                bonus(SkillBonusKind::ClassSkills, 3, set(5)),
                bonus(other(FIRE_BALL), 18, set(5)),
                bonus(other(FIRE_WALL), 13, set(5)),
                bonus(other(METEOR), 10, set(5)),
                bonus(other(FIRE_MASTERY), 3, set(5)),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn each_weapon_set_counts_its_own_hands() {
        let character = amazon(
            &[(0, 1)],
            vec![
                worn("hax", 4, &[(ALL_SKILLS, 0, 1)]),
                worn("hax", 11, &[(ALL_SKILLS, 0, 2), (SKILL, TELEPORT, 1)]),
            ],
        );
        let levels = |weapon_set| {
            let skills = character_skills(
                GameKind::Warlock,
                SkillsAndClasses::game(GameKind::Warlock),
                &character,
                weapon_set,
            );
            let teleport = skills.items.iter().map(|skill| skill.skill_id).collect();
            (level_of(&skills, MAGIC_ARROW).level.with_items, teleport)
        };
        assert_eq!(levels(WeaponSet::First), (2, vec![]));
        assert_eq!(levels(WeaponSet::Second), (3, vec![TELEPORT]));
    }

    /// Identifier of `item_aura`, "Level N <aura> Aura When Equipped", its parameter the skill.
    const AURA: i32 = 151;
    /// Identifiers of Might, Holy Fire, Meditation and Fanaticism, auras of the Paladin.
    const MIGHT: i32 = 98;
    const HOLY_FIRE: i32 = 102;
    const MEDITATION: i32 = 120;
    const FANATICISM: i32 = 122;

    #[tag(unit)]
    #[test]
    fn the_levels_of_a_same_item_aura_add_up_each_item_a_line_of_its_detail() {
        let items = vec![
            // Level 1 Fanaticism, +3 to all skills, +1 to fire skills: they raise no aura
            worn(
                "hax",
                4,
                &[
                    (AURA, FANATICISM, 1),
                    (ALL_SKILLS, 0, 3),
                    (ELEMENT_SKILLS, FIRE, 1),
                    (CLASS_SKILLS, AMAZON, 1),
                ],
            ),
            // Level 3 Fanaticism and level 2 Holy Fire
            worn("amu", 2, &[(AURA, FANATICISM, 3), (AURA, HOLY_FIRE, 2)]),
            // Level 3 Fanaticism again, and a level 0 Meditation: no aura
            worn("rin", 6, &[(AURA, FANATICISM, 3), (AURA, MEDITATION, 0)]),
            // an aura on an item it cannot use: nothing
            worn("ba1", 1, &[(AURA, MIGHT, 5)]),
            // Level 4 Holy Fire on the gloves
            worn("lgl", 10, &[(AURA, HOLY_FIRE, 4)]),
        ];
        let skills = first_set(&amazon(&[], items));
        let weapon = || Source::Item { index: 0 };
        let amulet = || Source::Item { index: 1 };
        let ring = || Source::Item { index: 2 };
        let gloves = || Source::Item { index: 4 };
        assert_eq!(
            skills.auras,
            vec![
                skill(HOLY_FIRE, 0, 6, &[(amulet(), 2), (gloves(), 4)]),
                skill(
                    FANATICISM,
                    0,
                    7,
                    &[(amulet(), 3), (weapon(), 1), (ring(), 3)]
                ),
            ]
        );
        assert_eq!(skills.items, vec![]);
    }

    /// The Amazon of [`amazon`] with a desert mercenary of act 2 in Hell (type 34) of level 94
    /// wearing `merc_items`.
    fn hiring(merc_items: Vec<Item>) -> Character {
        Character {
            has_mercenary: true,
            mercenary_type: Some(34),
            mercenary_experience: Some(110_609_912),
            merc_items,
            ..amazon(&[], vec![])
        }
    }

    #[tag(unit)]
    #[test]
    fn the_item_auras_of_the_mercenary_add_up_over_the_items_it_can_use() {
        let merc_items = vec![
            worn("cap", 1, &[(AURA, MIGHT, 2), (ALL_SKILLS, 0, 1)]),
            worn("hax", 4, &[(AURA, FANATICISM, 3), (AURA, MIGHT, 1)]),
            // a Barbarian helm, which the mercenary cannot use: nothing
            worn("ba1", 1, &[(AURA, HOLY_FIRE, 5)]),
        ];
        let helm = || Source::Item { index: 0 };
        let weapon = || Source::Item { index: 1 };
        assert_eq!(
            mercenary_item_auras(GameKind::Warlock, &hiring(merc_items)),
            vec![
                skill(MIGHT, 0, 3, &[(helm(), 2), (weapon(), 1)]),
                skill(FANATICISM, 0, 3, &[(weapon(), 3)]),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn without_a_mercenary_there_is_no_mercenary_aura() {
        let character = amazon(&[], vec![worn("hax", 4, &[(AURA, MIGHT, 2)])]);
        assert_eq!(mercenary_item_auras(GameKind::Warlock, &character), vec![]);
    }

    #[tag(unit)]
    #[test]
    fn every_aura_of_an_active_item_is_a_bonus_of_its_source() {
        let items = vec![
            worn("hax", 4, &[(AURA, FANATICISM, 1), (ALL_SKILLS, 0, 1)]),
            worn("amu", 2, &[(AURA, FANATICISM, 3), (AURA, MEDITATION, 0)]),
        ];
        let skills = first_set(&amazon(&[], items));
        let aura = |skill_id| SkillBonusKind::Aura { skill_id };
        assert_eq!(
            skills.bonuses,
            vec![
                // the sources in the order of the slots: the amulet, then the weapon
                bonus(aura(FANATICISM), 3, Source::Item { index: 1 }),
                bonus(SkillBonusKind::AllSkills, 1, Source::Item { index: 0 }),
                bonus(aura(FANATICISM), 1, Source::Item { index: 0 }),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_aura_of_a_skill_of_its_class_is_apart_from_that_skill() {
        // a Paladin, 5 points in Fanaticism (index 26 in the order of the save), +1 to all
        // skills and a level 2 Fanaticism aura
        let mut points = [0; 30];
        points[26] = 5;
        let paladin = Character {
            class_id: 3,
            skills: points,
            ..amazon(
                &[],
                vec![worn("hax", 4, &[(AURA, FANATICISM, 2), (ALL_SKILLS, 0, 1)])],
            )
        };
        let skills = first_set(&paladin);
        let weapon = || Source::Item { index: 0 };
        assert_eq!(
            level_of(&skills, FANATICISM),
            skill(FANATICISM, 5, 6, &[(Source::Base, 5), (weapon(), 1)])
        );
        assert_eq!(skills.items, vec![]);
        assert_eq!(
            skills.auras,
            vec![skill(FANATICISM, 0, 2, &[(weapon(), 2)])]
        );
    }
}
