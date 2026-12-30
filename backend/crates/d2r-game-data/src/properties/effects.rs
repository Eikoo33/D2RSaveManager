//! Effects of the properties of a unique item or of a set item, read from its row alone, without
//! any item: what a saved item would hold for each property, so that it gets the same text.

use super::ranges::SOCKETS;
use super::{CHANCE_TO_CAST, PER_LEVEL, Properties, Property, SKILL, STAT_FUNCTIONS};
use crate::codec_tables::{CodecTables, ItemBase};
use crate::item_stat::ItemStat;
use crate::skills_and_classes::SkillsAndClasses;

/// Function of a property that gives the charges of a skill (`charged`): the skill is its
/// parameter, the number of charges its minimum and the level of the skill its maximum.
const CHARGES: i32 = 19;

/// Function of a property that makes the item indestructible (`indestruct`); its row names no
/// stat.
const INDESTRUCTIBLE: i32 = 20;

/// The stat an indestructible item saves.
const INDESTRUCTIBLE_STAT: &str = "item_indesctructible";

/// Function of a property whose stat takes the parameter as its layer: a monster (`reanimate`)
/// or a state of the wearer (`state`).
const MONSTER_OR_STATE: i32 = 24;

/// Function of a property that makes the item ethereal (`ethereal`).
const ETHEREAL: i32 = 23;

/// Function of a property that gives levels to a skill picked at random (`skill-rand`): the
/// levels are its parameter, the first and the last skill its minimum and its maximum.
const RANDOM_SKILL: i32 = 12;

/// Function of a property that gives levels to the skills of a class picked at random
/// (`randclassskill`): the levels are the `val` of its row, the first and the last class its
/// minimum and its maximum.
const RANDOM_CLASS: i32 = 36;

/// The one monster of `monstats.txt` (table not embedded) the describer can name: the
/// "Returned" of Tomb Reaver.
const NAMED_MONSTER: i32 = 1;

/// What a property gives to an item, by its row alone.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    /// Stats, as an item saves them, with the minimum of the row for a value the game picks. A
    /// stat the game never writes (the durability, a state) is one of them: it has no line.
    Stats(Vec<ItemStat>),
    /// Sockets, never more than the base takes: the same number twice when it is fixed.
    Sockets {
        /// Lowest number of sockets.
        min: i32,
        /// Highest number of sockets.
        max: i32,
    },
    /// The item is ethereal, a flag of the item and no stat.
    Ethereal,
    /// Levels of one skill of a class, which the game picks when it makes the item.
    RandomSkill {
        /// Levels given to the skill.
        levels: i32,
        /// Class of every skill the game can pick.
        class_id: i32,
    },
    /// Levels of the skills of one class, which the game picks when it makes the item.
    RandomClassSkills {
        /// Levels given to the skills.
        levels: i32,
    },
}

impl Properties {
    /// The effect of `property` on an item of the base `base`, its stats from `tables` and its
    /// skills from `skills`. `None` when the tables cannot describe it: a code unknown to
    /// `properties.txt`, a function that is not handled, a skill or a monster without name, a
    /// level or a number of charges that the row does not give.
    pub fn effect(
        &self,
        tables: &CodecTables,
        skills: &SkillsAndClasses,
        base: &ItemBase,
        property: &Property,
    ) -> Option<Effect> {
        let definitions = self.by_code.get(&property.code)?;
        let first = definitions.first()?;
        let stat = |name: &str, layer: i32, value: i32| {
            let id = tables.stat_id(name)?;
            Some(Effect::Stats(vec![ItemStat { id, layer, value }]))
        };
        let Property {
            param, value, max, ..
        } = *property;
        // the item saves the level of a skill on the 6 low bits of the layer
        let casts = (1..=63).contains(&max) && skills.skill(param).is_some();
        match first.function {
            CHARGES if casts && (1..=255).contains(&value) => {
                // a new item has all its charges
                stat(&first.stat, (param << 6) + max, (value << 8) + value)
            }
            INDESTRUCTIBLE => stat(INDESTRUCTIBLE_STAT, 0, 1),
            MONSTER_OR_STATE => {
                let written = tables.stat(tables.stat_id(&first.stat)?)?.desc_func != 0;
                if written && param != NAMED_MONSTER {
                    return None;
                }
                stat(&first.stat, param, value)
            }
            SOCKETS => {
                // the minimum and the maximum are empty when the parameter is the number
                let (min, max) = if (value, max) == (0, 0) {
                    (param, param)
                } else {
                    (value, max)
                };
                (max != 0).then(|| Effect::Sockets {
                    min: min.min(base.max_sockets),
                    max: max.min(base.max_sockets),
                })
            }
            ETHEREAL => Some(Effect::Ethereal),
            RANDOM_SKILL => {
                let class_of = |id| skills.skill(id).map(|skill| skill.class_id);
                let class_id = class_of(value)?;
                skills.class_def(class_id)?;
                (value..=max)
                    .all(|id| class_of(id) == Some(class_id))
                    .then_some(Effect::RandomSkill {
                        levels: param,
                        class_id,
                    })
            }
            RANDOM_CLASS => Some(Effect::RandomClassSkills { levels: first.val }),
            CHANCE_TO_CAST if !casts => None,
            SKILL if skills.skill(param).is_none() => None,
            // the value of an empty parameter is in the minimum (`abs-cold/lvl`)
            PER_LEVEL if param == 0 => {
                let property = Property {
                    param: value,
                    ..property.clone()
                };
                Some(Effect::Stats(self.stats(tables, &property)))
            }
            _ => {
                let mut functions = definitions
                    .iter()
                    .map(|definition| definition.function)
                    .filter(|&function| function != 0)
                    .peekable();
                functions.peek()?;
                functions
                    .all(|function| STAT_FUNCTIONS.contains(&function))
                    .then(|| Effect::Stats(self.stats(tables, property)))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::Effect;
    use crate::codec_tables::CodecTables;
    use crate::game_kind::GameKind::{self, Expansion, Warlock};
    use crate::item_stat::ItemStat;
    use crate::properties::{Properties, Property};
    use crate::skills_and_classes::SkillsAndClasses;
    use crate::uniques_and_sets::UniquesAndSets;

    /// The property `code` of parameter `param`, from `min` to `max`.
    fn property(code: &str, param: i32, min: i32, max: i32) -> Property {
        Property {
            code: code.to_owned(),
            param,
            value: min,
            max,
        }
    }

    /// The effect of `property` on an item of the base `code`, by the tables of the kind of game
    /// `kind`.
    fn effect_on(kind: GameKind, code: &str, property: &Property) -> Option<Effect> {
        let tables = CodecTables::game(kind);
        let base = tables.item(code).expect("a base");
        Properties::game(kind).effect(tables, SkillsAndClasses::game(kind), base, property)
    }

    /// The effect of `property` on a ring, for a property that does not depend on the base.
    fn effect(kind: GameKind, property: &Property) -> Option<Effect> {
        effect_on(kind, "rin", property)
    }

    /// The property `code` of the unique `id` of the kind of game `kind`, the only one of this
    /// code or the first one.
    fn of_unique(kind: GameKind, id: u16, code: &str) -> Property {
        let unique = UniquesAndSets::game(kind).unique(id);
        let properties = &unique.expect("a unique").properties;
        let property = properties.iter().find(|property| property.code == code);
        property.expect("a property").clone()
    }

    #[tag(unit)]
    #[test]
    fn charges_that_are_not_a_number_of_charges_and_a_level_are_not_described() {
        let charged = |skill, charges, level| {
            effect(Warlock, &property("charged", skill, charges, level)).is_some()
        };
        assert!(charged(54, 255, 63));
        // the item saves the charges on 8 bits and the level on 6
        assert!(!charged(54, 256, 63));
        assert!(!charged(54, 255, 64));
        // a level or a number of charges that the row does not give
        assert!(!charged(54, 0, 1));
        assert!(!charged(54, 20, 0));
        assert!(!charged(54, -20, 1));
        assert!(!charged(54, 20, -1));
        // an unknown skill
        assert!(!charged(9999, 20, 1));
    }

    #[tag(unit)]
    #[test]
    fn the_charges_of_a_skill_are_all_there_with_the_skill_and_its_level_as_the_layer() {
        // function 19: Spellsteel, 100 charges of the skill 101 at the level 10, saved as the
        // charges left and the most of them, on 8 bits each
        let expected = ItemStat {
            id: 204,
            layer: 101 * 64 + 10,
            value: 100 * 256 + 100,
        };
        for kind in [Expansion, Warlock] {
            assert_eq!(
                effect(kind, &property("charged", 101, 100, 10)),
                Some(Effect::Stats(vec![expected.clone()]))
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn an_indestructible_property_is_the_stat_the_item_saves() {
        // function 20, which names no stat: Butcher's Pupil
        let expected = ItemStat {
            id: 152,
            layer: 0,
            value: 1,
        };
        for kind in [Expansion, Warlock] {
            let indestructible = of_unique(kind, 130, "indestruct");
            assert_eq!(
                effect(kind, &indestructible),
                Some(Effect::Stats(vec![expected.clone()]))
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_skill_is_not_described() {
        // functions 11 and 22
        assert_eq!(effect(Warlock, &property("hit-skill", 9999, 10, 5)), None);
        let known = ItemStat {
            id: 198,
            layer: 38 * 64 + 5,
            value: 10,
        };
        assert_eq!(
            effect(Warlock, &property("hit-skill", 38, 10, 5)),
            Some(Effect::Stats(vec![known]))
        );
        assert_eq!(effect(Warlock, &property("oskill", 9999, 1, 1)), None);
        assert!(effect(Warlock, &property("oskill", 54, 1, 1)).is_some());
    }

    #[tag(unit)]
    #[test]
    fn a_value_per_level_without_parameter_is_in_the_minimum() {
        // function 17: `abs-cold/lvl` of Griswold's Valor, 2 and 2, and `hp/lvl` of Harlequin
        // Crest, whose parameter is 12
        let gives = |stats: &[(i32, i32)]| {
            let stat = |&(id, value): &(i32, i32)| ItemStat {
                id,
                layer: 0,
                value,
            };
            Some(Effect::Stats(stats.iter().map(stat).collect()))
        };
        let effect = |property: &Property| effect(Warlock, property);
        assert_eq!(
            effect(&property("abs-cold/lvl", 0, 2, 2)),
            gives(&[(234, 2)])
        );
        assert_eq!(effect(&property("hp/lvl", 12, 0, 0)), gives(&[(216, 12)]));
        // a cold damage: the function 17 comes last, the minimum is not the length
        assert_eq!(
            effect(&property("dmg-cold", 0, 3, 6)),
            gives(&[(54, 3), (55, 6), (56, 0)])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_code_the_tables_do_not_explain_is_not_described() {
        // no row in `properties.txt`, whatever the known code it looks like
        for code in ["*hp", "Gethit-skill", "skilltab-war", "Gelid-Affix1"] {
            assert_eq!(effect(Warlock, &property(code, 1, 1, 1)), None, "{code}");
        }
        // a row without function, then a function that no unique nor set item has
        assert_eq!(effect(Warlock, &property("gems%/lvl", 1, 0, 0)), None);
        assert_eq!(effect(Warlock, &property("dur%", 0, 5, 5)), None);
        // the same function after a known one
        let properties = Properties::parse(
            "code\tfunc1\tstat1\tfunc2\tstat2\n\
             odd\t1\tstrength\t13\titem_maxdurability_percent\n",
        );
        let tables = CodecTables::game(Warlock);
        let ring = tables.item("rin").expect("a base");
        let skills = SkillsAndClasses::game(Warlock);
        let odd = property("odd", 0, 5, 5);
        assert_eq!(properties.effect(tables, skills, ring, &odd), None);
    }

    #[tag(unit)]
    #[test]
    fn a_monster_the_strings_do_not_name_is_not_described_unlike_a_state() {
        // function 24: the monster or the state is the layer of the stat
        let gives = |id, layer, value| Some(Effect::Stats(vec![ItemStat { id, layer, value }]));
        for kind in [Expansion, Warlock] {
            let reanimate = |monster| effect(kind, &property("reanimate", monster, 10, 10));
            assert_eq!(reanimate(1), gives(155, 1, 10));
            assert_eq!(reanimate(575), None);
            // the game never writes a state: it needs no name
            assert_eq!(effect(kind, &property("state", 98, 1, 1)), gives(98, 98, 1));
        }
    }

    /// The sockets of the unique `id`, the same in both kinds of game.
    fn sockets_of_unique(id: u16) -> Option<Effect> {
        let [expansion, warlock] = [Expansion, Warlock].map(|kind| {
            let unique = UniquesAndSets::game(kind).unique(id);
            let code = &unique.expect("a unique").code;
            effect_on(kind, code, &of_unique(kind, id, "sock"))
        });
        assert_eq!(expansion, warlock);
        warlock
    }

    #[tag(unit)]
    #[test]
    fn the_number_of_sockets_is_the_range_of_the_row_or_its_parameter() {
        let sockets = |min, max| Some(Effect::Sockets { min, max });
        // function 14: Crown of Ages, 1 to 2; Hellrack, always 2
        assert_eq!(sockets_of_unique(344), sockets(1, 2));
        assert_eq!(sockets_of_unique(328), sockets(2, 2));
        // Black Hades and Whichwild String: the number is the parameter
        assert_eq!(sockets_of_unique(221), sockets(3, 3));
        assert_eq!(sockets_of_unique(192), sockets(2, 2));
        // Blade of Ali Baba: the parameter 3 on a Tulwar, which takes 2
        assert_eq!(sockets_of_unique(157), sockets(2, 2));
        // Heaven's Light: 1 to 3 on a Mighty Scepter, which takes 2
        assert_eq!(sockets_of_unique(371), sockets(1, 2));
        // a row that gives no number
        assert_eq!(effect_on(Warlock, "uap", &property("sock", 0, 0, 0)), None);
    }

    #[tag(unit)]
    #[test]
    fn an_ethereal_property_is_the_flag_of_the_item() {
        // function 23: Ethereal Edge
        for kind in [Expansion, Warlock] {
            let ethereal = of_unique(kind, 324, "ethereal");
            assert_eq!(effect(kind, &ethereal), Some(Effect::Ethereal));
        }
    }

    #[tag(unit)]
    #[test]
    fn a_skill_picked_at_random_gives_its_levels_and_its_class() {
        // function 12: Ormus' Robes, 3 levels of a skill of the Sorceress (class 1), 36 to 60
        for kind in [Expansion, Warlock] {
            let robes = of_unique(kind, 358, "skill-rand");
            assert_eq!(robes, property("skill-rand", 3, 36, 60));
            let expected = Effect::RandomSkill {
                levels: 3,
                class_id: 1,
            };
            assert_eq!(effect(kind, &robes), Some(expected));
        }
    }

    #[tag(unit)]
    #[test]
    fn skills_picked_at_random_in_no_class_or_in_two_are_not_described() {
        let random = |first, last| effect(Warlock, &property("skill-rand", 3, first, last));
        // Lightning Fury of the Amazon, then Fire Bolt of the Sorceress
        assert_eq!(random(35, 36), None);
        assert!(random(36, 36).is_some());
        // Attack, a skill of no class, and an unknown skill
        assert_eq!(random(0, 0), None);
        assert_eq!(random(9999, 9999), None);
    }

    #[tag(unit)]
    #[test]
    fn a_class_picked_at_random_gives_the_levels_of_the_table_of_the_properties() {
        // function 36: Hellfire Torch, `val1` is 3
        for kind in [Expansion, Warlock] {
            assert_eq!(
                effect(kind, &of_unique(kind, 400, "randclassskill")),
                Some(Effect::RandomClassSkills { levels: 3 })
            );
        }
    }
}
