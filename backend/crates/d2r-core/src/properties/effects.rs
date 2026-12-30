//! Effects of the properties of a unique item or of a set item, read from its row alone, without
//! any item: what a saved item would hold for each property, so that it gets the same text.

use d2r_save::item::ItemStat;

use super::ranges::SOCKETS;
use super::{CHANCE_TO_CAST, PER_LEVEL, Properties, Property, SKILL, STAT_FUNCTIONS};
use crate::codec_tables::{CodecTables, ItemBase};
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
    use std::collections::BTreeMap;

    use d2r_save::item::ItemStat;
    use d2r_test_tag::tag;

    use super::Effect;
    use crate::describe::item_describer::ItemDescriber;
    use crate::game_mode::GameKind::{self, Expansion, Warlock};
    use crate::language::Language::{En, Fr};
    use crate::properties::{Properties, Property};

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
        let describer = ItemDescriber::game(kind);
        let base = describer.codec.item(code).expect("a base");
        describer.properties.effect(
            describer.codec,
            describer.skills_and_classes,
            base,
            property,
        )
    }

    /// The effect of `property` on a ring, for a property that does not depend on the base.
    fn effect(kind: GameKind, property: &Property) -> Option<Effect> {
        effect_on(kind, "rin", property)
    }

    /// The property `code` of the unique `id` of the kind of game `kind`, the only one of this
    /// code or the first one.
    fn of_unique(kind: GameKind, id: u16, code: &str) -> Property {
        let unique = ItemDescriber::game(kind).uniques_and_sets.unique(id);
        let properties = &unique.expect("a unique").properties;
        let property = properties.iter().find(|property| property.code == code);
        property.expect("a property").clone()
    }

    /// The stats of `effect`, none for another effect or for a property that is not described.
    fn stats_of(effect: Option<&Effect>) -> &[ItemStat] {
        match effect {
            Some(Effect::Stats(stats)) => stats,
            _ => &[],
        }
    }

    /// The lines, in English then in French, of an item that holds the stats `property` gives;
    /// `None` when the property is not described.
    fn lines(kind: GameKind, property: &Property) -> Option<[Vec<String>; 2]> {
        let effect = effect(kind, property)?;
        let stats = stats_of(Some(&effect));
        let describer = ItemDescriber::game(kind);
        Some([En, Fr].map(|language| describer.describe_stats(stats, 1, language)))
    }

    fn texts(en: &str, fr: &str) -> Option<[Vec<String>; 2]> {
        Some([vec![en.to_owned()], vec![fr.to_owned()]])
    }

    #[tag(unit)]
    #[test]
    fn the_charges_of_a_skill_are_written_as_on_a_new_item() {
        // function 19: Spellsteel, Teleport of level 1 with 20 charges
        for kind in [Expansion, Warlock] {
            assert_eq!(
                lines(kind, &of_unique(kind, 135, "charged")),
                texts(
                    "Level 1 Teleport (20/20 Charges)",
                    "Niveau 1 Téléportation (20/20 charges)"
                )
            );
        }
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
    fn an_indestructible_item_holds_the_stat_of_the_game() {
        // function 20: The Grandfather
        for kind in [Expansion, Warlock] {
            assert_eq!(
                lines(kind, &of_unique(kind, 261, "indestruct")),
                texts("Indestructible", "Indestructible")
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_reanimation_names_its_monster_when_the_strings_do() {
        // function 24: Tomb Reaver, the monster 1
        for kind in [Expansion, Warlock] {
            assert_eq!(
                lines(kind, &of_unique(kind, 298, "reanimate")),
                texts(
                    "10% Reanimate as: Returned",
                    "10% ranimé(s) sous forme de\u{a0}: Ranimé"
                )
            );
        }
        // Grim's Burning Dead: the monster 575, whose name is in no table of the application
        let burning_dead = of_unique(Warlock, 182, "reanimate");
        assert_eq!(burning_dead, property("reanimate", 575, 15, 15));
        assert_eq!(effect(Warlock, &burning_dead), None);
    }

    #[tag(unit)]
    #[test]
    fn a_state_is_described_without_any_line() {
        // function 24: the full bonus of a set, a visual effect the game never writes
        assert_eq!(
            lines(Warlock, &property("state", 0, 1, 1)),
            Some([vec![], vec![]])
        );
    }

    #[tag(unit)]
    #[test]
    fn the_other_functions_give_their_stats_with_the_minimum() {
        // The Gnasher: function 7
        assert_eq!(
            lines(Warlock, &of_unique(Warlock, 0, "dmg%")),
            texts("+60% Enhanced Damage", "+60% de dégâts supplémentaires")
        );
        // functions 1 and 3, then 15, 16 and 17
        for (code, stats) in [("res-all", 4), ("dmg-cold", 3)] {
            let effect = effect(Warlock, &property(code, 50, 5, 10));
            assert_eq!(stats_of(effect.as_ref()).len(), stats, "{code}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_skill_cast_without_level_is_not_described() {
        // function 11: Boneslayer Blade, 50 % chance to cast Holy Bolt, whose row gives no level
        // and whose copy of the reference saves has the level 20
        let cast = of_unique(Warlock, 137, "gethit-skill");
        assert_eq!(cast, property("gethit-skill", 101, 50, 0));
        assert_eq!(effect(Warlock, &cast), None);
        assert_eq!(
            lines(Warlock, &property("hit-skill", 38, 10, 5)),
            texts(
                "10% Chance to cast level 5 Charged Bolt on striking",
                "10% de chances de lancer Trait de Foudre - niv.\u{a0}5 en touchant"
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_skill_is_not_described() {
        // functions 11 and 22
        assert_eq!(effect(Warlock, &property("hit-skill", 9999, 10, 5)), None);
        assert_eq!(effect(Warlock, &property("oskill", 9999, 1, 1)), None);
        assert!(effect(Warlock, &property("oskill", 54, 1, 1)).is_some());
    }

    #[tag(unit)]
    #[test]
    fn a_value_per_level_without_parameter_is_in_the_minimum() {
        // function 17: `abs-cold/lvl` of Griswold's Valor, 2 and 2, and `hp/lvl` of Harlequin
        // Crest, whose parameter is 12
        let values = |property: &Property| -> Vec<i32> {
            let effect = effect(Warlock, property);
            let stats = stats_of(effect.as_ref()).iter();
            stats.map(|stat| stat.value).collect()
        };
        assert_eq!(values(&property("abs-cold/lvl", 0, 2, 2)), [2]);
        assert_eq!(values(&property("hp/lvl", 12, 0, 0)), [12]);
        // a cold damage: the function 17 comes last, the minimum is not the length
        assert_eq!(values(&property("dmg-cold", 0, 3, 6)), [3, 6, 0]);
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
        let describer = ItemDescriber::game(Warlock);
        let properties = Properties::parse(
            "code\tfunc1\tstat1\tfunc2\tstat2\n\
             odd\t1\tstrength\t13\titem_maxdurability_percent\n",
        );
        let ring = describer.codec.item("rin").expect("a base");
        let skills = describer.skills_and_classes;
        let odd = property("odd", 0, 5, 5);
        assert_eq!(properties.effect(describer.codec, skills, ring, &odd), None);
    }

    /// The sockets of the unique `id`, the same in both kinds of game.
    fn sockets_of_unique(id: u16) -> Option<Effect> {
        let [expansion, warlock] = [Expansion, Warlock].map(|kind| {
            let unique = ItemDescriber::game(kind).uniques_and_sets.unique(id);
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

    /// What the properties of the items of a table give.
    #[derive(Debug, Default, PartialEq)]
    struct Count {
        /// Properties written on at least one line of stats.
        written: usize,
        /// Properties whose stats the game never writes, by code.
        silent: BTreeMap<String, usize>,
        /// Numbers of sockets.
        sockets: usize,
        /// Ethereal items.
        ethereal: usize,
        /// Skills and classes picked at random.
        random: usize,
        /// Properties that are not described: identifier of the item and code.
        undescribed: Vec<String>,
    }

    /// Classifies the properties of `items`: identifier and code of the base of the item, then
    /// its properties.
    fn count<'a>(
        kind: GameKind,
        items: impl Iterator<Item = (i32, &'a String, Vec<&'a Property>)>,
    ) -> Count {
        let mut count = Count::default();
        for (id, base, properties) in items {
            for property in properties {
                let code = &property.code;
                let effect = effect_on(kind, base, property);
                let stats = stats_of(effect.as_ref());
                let lines = ItemDescriber::game(kind).describe_stats(stats, 99, En);
                match effect {
                    Some(Effect::Stats(_)) => {
                        assert_ne!(stats, [], "{id} {code}");
                        // a skill or a monster without name is written `#<identifier>`
                        assert!(!lines.concat().contains('#'), "{id} {code}");
                        if lines.is_empty() {
                            *count.silent.entry(code.clone()).or_default() += 1;
                        } else {
                            count.written += 1;
                        }
                    }
                    Some(Effect::Sockets { min, max }) => {
                        assert!((1..=max).contains(&min), "{id} {code}");
                        count.sockets += 1;
                    }
                    Some(Effect::Ethereal) => count.ethereal += 1,
                    Some(Effect::RandomSkill { .. } | Effect::RandomClassSkills { .. }) => {
                        count.random += 1;
                    }
                    None => count.undescribed.push(format!("{id} {code}")),
                }
            }
        }
        count
    }

    /// The counts of `silent`, by code.
    fn silent(codes: &[(&str, usize)]) -> BTreeMap<String, usize> {
        let owned = |&(code, count): &(&str, usize)| (code.to_owned(), count);
        codes.iter().map(owned).collect()
    }

    fn count_uniques(kind: GameKind) -> Count {
        let uniques = ItemDescriber::game(kind).uniques_and_sets.uniques();
        let rows = uniques.into_iter();
        count(
            kind,
            rows.map(|row| (row.id, &row.code, row.properties.iter().collect())),
        )
    }

    #[tag(unit)]
    #[test]
    fn every_property_of_the_unique_items_is_described_or_counted() {
        let unwritten = [("bloody", 2), ("cold-len", 2), ("dur", 37), ("pois-len", 2)];
        // seven skills cast without level, then the codes that `properties.txt` does not have
        let casts = [
            "136 hit-skill",
            "137 gethit-skill",
            "245 gethit-skill",
            "254 att-skill",
            "259 att-skill",
            "264 gethit-skill",
            "270 gethit-skill",
        ];
        let split = |count: Count| {
            let (without_level, others): (Vec<String>, Vec<String>) = count
                .undescribed
                .into_iter()
                .partition(|row| row.ends_with("-skill") && !row.ends_with("Gethit-skill"));
            assert_eq!(without_level, casts);
            let count = Count {
                undescribed: Vec::new(),
                ..count
            };
            (count, others)
        };
        let (expansion, others) = split(count_uniques(Expansion));
        assert_eq!(
            expansion,
            Count {
                written: 2425,
                silent: silent(&unwritten),
                sockets: 16,
                ethereal: 4,
                random: 2,
                undescribed: Vec::new(),
            }
        );
        assert_eq!(others, ["22 *enr", "36 *hp", "53 *hp", "214 *charged"]);
        let (warlock, others) = split(count_uniques(Warlock));
        assert_eq!(
            warlock,
            Count {
                written: 2602,
                silent: silent(&unwritten),
                sockets: 17,
                ethereal: 4,
                random: 2,
                undescribed: Vec::new(),
            }
        );
        // the 44 codes listed by `the_codes_of_the_game_that_properties_txt_does_not_have_are_kept`
        // and the monster of Grim's Burning Dead
        assert_eq!(others.len(), 45, "{others:?}");
        assert!(others.contains(&"182 reanimate".to_owned()));
    }

    #[tag(unit)]
    #[test]
    fn every_property_of_the_set_items_is_described_or_counted() {
        let count = |kind| {
            let set_items = ItemDescriber::game(kind).uniques_and_sets.set_items();
            let rows = set_items.into_iter();
            count(
                kind,
                rows.map(|row| {
                    let bonuses = row.own_bonuses.iter().map(|(_, property)| property);
                    let properties = row.properties.iter().chain(bonuses);
                    (row.id, &row.code, properties.collect())
                }),
            )
        };
        let expected = |written| Count {
            written,
            silent: silent(&[("dur", 1)]),
            sockets: 9,
            ..Count::default()
        };
        assert_eq!(count(Expansion), expected(615));
        assert_eq!(count(Warlock), expected(670));
    }
}
