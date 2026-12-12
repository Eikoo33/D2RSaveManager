//! Statistics of a wearer, as the character sheet of the game shows them: the base values
//! (the save for the character, `hireling.txt` for its mercenary) and the values with the
//! bonuses of its active items (`placement::attributes`).

use d2r_save::character::Character;

use crate::codec_tables::CodecTables;
use crate::mercenaries::Mercenaries;
use crate::placement::attributes::{
    StatTotals, WeaponSet, character_totals, mercenary_items_totals, mercenary_level,
};
use crate::skills_and_classes::SkillsAndClasses;

/// A value for each element of the resistances.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Elements<T> {
    /// Fire.
    pub fire: T,
    /// Cold.
    pub cold: T,
    /// Lightning.
    pub lightning: T,
    /// Poison.
    pub poison: T,
}

impl<T> Elements<T> {
    /// The values `f` makes of each value.
    pub fn map<U>(self, mut f: impl FnMut(T) -> U) -> Elements<U> {
        Elements {
            fire: f(self.fire),
            cold: f(self.cold),
            lightning: f(self.lightning),
            poison: f(self.poison),
        }
    }

    /// The pairs of the values of `self` and `other`, element by element.
    pub fn zip<U>(self, other: Elements<U>) -> Elements<(T, U)> {
        Elements {
            fire: (self.fire, other.fire),
            cold: (self.cold, other.cold),
            lightning: (self.lightning, other.lightning),
            poison: (self.poison, other.poison),
        }
    }
}

/// The statistics of a wearer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatValues {
    /// Strength.
    pub strength: i64,
    /// Dexterity.
    pub dexterity: i64,
    /// Vitality, `None` for a mercenary.
    pub vitality: Option<i64>,
    /// Energy, `None` for a mercenary.
    pub energy: Option<i64>,
    /// Maximum life.
    pub life: i64,
    /// Maximum mana, `None` for a mercenary.
    pub mana: Option<i64>,
    /// Maximum stamina, `None` for a mercenary.
    pub stamina: Option<i64>,
    /// Resistances in Normal, Nightmare and Hell: the penalty of the difficulty applied,
    /// between −100 and the maximum resistance.
    pub resistances: Elements<[i32; 3]>,
    /// Maximum resistances: 75 raised by the maximum resistance of the items, at most 95.
    pub max_resistances: Elements<i64>,
    /// Increased attack speed, in percent.
    pub attack_speed: i64,
    /// Faster cast rate, in percent.
    pub cast_rate: i64,
    /// Faster hit recovery, in percent.
    pub hit_recovery: i64,
    /// Faster run/walk, in percent.
    pub run_walk: i64,
    /// Faster block rate, in percent.
    pub block_rate: i64,
    /// Magic find, in percent.
    pub magic_find: i64,
    /// Gold find, in percent.
    pub gold_find: i64,
    /// Damage reduced, in points.
    pub damage_reduced: i64,
    /// Damage reduced, in percent.
    pub damage_reduced_percent: i64,
    /// Magic damage reduced, in points.
    pub magic_damage_reduced: i64,
}

/// The statistics of a character.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CharacterStatistics {
    /// Stat points not spent.
    pub unused_stat_points: u32,
    /// Skill points not spent.
    pub unused_skill_points: u32,
    /// Values of the save, without the items.
    pub base: StatValues,
    /// Values with the active items, with the weapon set I then the weapon set II.
    pub equipped: [StatValues; 2],
}

/// The statistics of a mercenary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MercenaryStatistics {
    /// Its level, from its experience (`hireling.txt`).
    pub level: u8,
    /// Values of its type at its level (`hireling.txt`), without the items.
    pub base: StatValues,
    /// Values with the items it wears.
    pub equipped: StatValues,
}

/// The statistics of `character`.
pub fn character_statistics(tables: &CodecTables, character: &Character) -> CharacterStatistics {
    let class = SkillsAndClasses::game().class_def(i32::from(character.class_id));
    let base = Base {
        strength: i64::from(character.strength),
        dexterity: i64::from(character.dexterity),
        energy: Some(i64::from(character.energy)),
        vitality: Some(i64::from(character.vitality)),
        life: i64::from(character.max_life),
        mana: Some(i64::from(character.max_mana)),
        stamina: Some(i64::from(character.max_stamina)),
        resistances: Elements::default(),
        rates: class.map_or(Rates::default(), |class| Rates {
            life_per_vitality: i64::from(class.life_per_vitality),
            stamina_per_vitality: i64::from(class.stamina_per_vitality),
            mana_per_energy: i64::from(class.mana_per_energy),
        }),
    };
    let equipped = |weapon_set| base.with(tables, &character_totals(tables, character, weapon_set));
    CharacterStatistics {
        unused_stat_points: character.unused_stat_points,
        unused_skill_points: character.unused_skill_points,
        base: base.with(tables, &StatTotals::default()),
        equipped: [equipped(WeaponSet::First), equipped(WeaponSet::Second)],
    }
}

/// The statistics of the mercenary of `character`; `None` without a mercenary, or when its
/// type or its experience is unknown.
pub fn mercenary_statistics(
    tables: &CodecTables,
    character: &Character,
) -> Option<MercenaryStatistics> {
    let (mercenary_type, level) = mercenary_level(character)?;
    let attributes = Mercenaries::game()
        .attributes(mercenary_type, level)
        .expect("a type with a level has attributes");
    let base = Base {
        strength: i64::from(attributes.strength),
        dexterity: i64::from(attributes.dexterity),
        vitality: None,
        energy: None,
        life: i64::from(attributes.life),
        mana: None,
        stamina: None,
        resistances: attributes.resistances.map(i64::from),
        // the vitality and the energy of its items give it nothing
        rates: Rates::default(),
    };
    Some(MercenaryStatistics {
        level,
        base: base.with(tables, &StatTotals::default()),
        equipped: base.with(tables, &mercenary_items_totals(tables, character, level)),
    })
}

/// The base values of a wearer, without its items.
struct Base {
    strength: i64,
    dexterity: i64,
    vitality: Option<i64>,
    energy: Option<i64>,
    life: i64,
    mana: Option<i64>,
    stamina: Option<i64>,
    /// Resistances, before the penalty of the difficulty.
    resistances: Elements<i64>,
    /// What a point of vitality and of energy of the items gives.
    rates: Rates,
}

/// The maximum life, stamina and mana a point of vitality or energy gives, in quarters
/// (`charstats.txt`).
#[derive(Clone, Copy, Default)]
struct Rates {
    /// `LifePerVitality`.
    life_per_vitality: i64,
    /// `StaminaPerVitality`.
    stamina_per_vitality: i64,
    /// `ManaPerMagic`.
    mana_per_energy: i64,
}

impl Base {
    /// The values of the wearer with the bonuses `totals` of its active items.
    fn with(&self, tables: &CodecTables, totals: &StatTotals) -> StatValues {
        let stat = |name: &str| totals.get(tables.stat_id(name).expect("a stat of the game"));
        let item_energy = stat("energy");
        let item_vitality = stat("vitality");
        let rates = self.rates;
        let max_resistances =
            MAX_RESISTANCES.map(|name| (BASE_MAX_RESISTANCE + stat(name)).min(HIGHEST_RESISTANCE));
        StatValues {
            strength: self.strength + stat("strength"),
            dexterity: self.dexterity + stat("dexterity"),
            vitality: self.vitality.map(|vitality| vitality + item_vitality),
            energy: self.energy.map(|energy| energy + item_energy),
            life: maximum(
                self.life,
                stat("maxhp"),
                item_vitality * rates.life_per_vitality,
                stat("item_maxhp_percent"),
            ),
            mana: self.mana.map(|mana| {
                maximum(
                    mana,
                    stat("maxmana"),
                    item_energy * rates.mana_per_energy,
                    stat("item_maxmana_percent"),
                )
            }),
            stamina: self.stamina.map(|stamina| {
                maximum(
                    stamina,
                    stat("maxstamina"),
                    item_vitality * rates.stamina_per_vitality,
                    0,
                )
            }),
            resistances: self
                .resistances
                .zip(RESISTANCES)
                .map(|(base, name)| base + stat(name))
                .zip(max_resistances)
                .map(|(resistance, max)| {
                    PENALTIES.map(|penalty| {
                        let value = (resistance - penalty).min(max).max(LOWEST_RESISTANCE);
                        i32::try_from(value).expect("a resistance between -100 and 95")
                    })
                }),
            max_resistances,
            attack_speed: stat("item_fasterattackrate"),
            cast_rate: stat("item_fastercastrate"),
            hit_recovery: stat("item_fastergethitrate"),
            run_walk: stat("item_fastermovevelocity"),
            block_rate: stat("item_fasterblockrate"),
            magic_find: stat("item_magicbonus"),
            gold_find: stat("item_goldbonus"),
            damage_reduced: stat("normal_damage_reduction"),
            damage_reduced_percent: stat("damageresist"),
            magic_damage_reduced: stat("magic_damage_reduction"),
        }
    }
}

/// A maximum life, mana or stamina: the base value `base` raised by the points `flat`, the
/// quarters `quarters` (of the vitality or the energy of the items) and `percent` % of the
/// base value alone (`itemstatcost.txt` `op` 11: a percentage of the base stat of the
/// wearer), rounded down once, as the game keeps the fractions until it shows the value.
fn maximum(base: i64, flat: i64, quarters: i64, percent: i64) -> i64 {
    (400 * (base + flat) + 100 * quarters + 4 * base * percent).div_euclid(400)
}

/// Stats of the resistances (`itemstatcost.txt`).
const RESISTANCES: Elements<&str> = Elements {
    fire: "fireresist",
    cold: "coldresist",
    lightning: "lightresist",
    poison: "poisonresist",
};

/// Stats of the maximum resistances.
const MAX_RESISTANCES: Elements<&str> = Elements {
    fire: "maxfireresist",
    cold: "maxcoldresist",
    lightning: "maxlightresist",
    poison: "maxpoisonresist",
};

/// Penalty of the resistances in Normal, Nightmare and Hell.
const PENALTIES: [i64; 3] = [0, 40, 100];

/// Maximum resistance without the bonuses of the items.
const BASE_MAX_RESISTANCE: i64 = 75;

/// Highest maximum resistance, whatever the items.
const HIGHEST_RESISTANCE: i64 = 95;

/// Lowest resistance.
const LOWEST_RESISTANCE: i64 = -100;

#[cfg(test)]
mod tests {
    use d2r_save::character::Character;
    use d2r_save::item::{Item, ItemStat, Mode};

    use super::{
        CharacterStatistics, Elements, StatValues, character_statistics, mercenary_statistics,
    };
    use crate::codec_tables::CodecTables;

    const STRENGTH: i32 = 0;
    const ENERGY: i32 = 1;
    const DEXTERITY: i32 = 2;
    const VITALITY: i32 = 3;
    const LIFE: i32 = 7;
    const MANA: i32 = 9;
    const STAMINA: i32 = 11;
    const DAMAGE_REDUCED: i32 = 34;
    const MAGIC_DAMAGE_REDUCED: i32 = 35;
    const DAMAGE_REDUCED_PERCENT: i32 = 36;
    const FIRE_RESISTANCE: i32 = 39;
    const MAX_FIRE_RESISTANCE: i32 = 40;
    const LIGHTNING_RESISTANCE: i32 = 41;
    const MAX_LIGHTNING_RESISTANCE: i32 = 42;
    const COLD_RESISTANCE: i32 = 43;
    const MAX_COLD_RESISTANCE: i32 = 44;
    const POISON_RESISTANCE: i32 = 45;
    const MAX_POISON_RESISTANCE: i32 = 46;
    const LIFE_PERCENT: i32 = 76;
    const MANA_PERCENT: i32 = 77;
    const GOLD_FIND: i32 = 79;
    const MAGIC_FIND: i32 = 80;
    const ATTACK_SPEED: i32 = 93;
    const RUN_WALK: i32 = 96;
    const HIT_RECOVERY: i32 = 99;
    const BLOCK_RATE: i32 = 102;
    const CAST_RATE: i32 = 105;

    /// Identifiers of the stats of `itemstatcost.txt` the tests use, checked by their name.
    #[test]
    fn the_stats_of_the_tests_are_those_of_the_game() {
        let tables = CodecTables::game();
        let names = [
            (STRENGTH, "strength"),
            (ENERGY, "energy"),
            (DEXTERITY, "dexterity"),
            (VITALITY, "vitality"),
            (LIFE, "maxhp"),
            (MANA, "maxmana"),
            (STAMINA, "maxstamina"),
            (DAMAGE_REDUCED, "normal_damage_reduction"),
            (MAGIC_DAMAGE_REDUCED, "magic_damage_reduction"),
            (DAMAGE_REDUCED_PERCENT, "damageresist"),
            (FIRE_RESISTANCE, "fireresist"),
            (MAX_FIRE_RESISTANCE, "maxfireresist"),
            (LIGHTNING_RESISTANCE, "lightresist"),
            (MAX_LIGHTNING_RESISTANCE, "maxlightresist"),
            (COLD_RESISTANCE, "coldresist"),
            (MAX_COLD_RESISTANCE, "maxcoldresist"),
            (POISON_RESISTANCE, "poisonresist"),
            (MAX_POISON_RESISTANCE, "maxpoisonresist"),
            (LIFE_PERCENT, "item_maxhp_percent"),
            (MANA_PERCENT, "item_maxmana_percent"),
            (GOLD_FIND, "item_goldbonus"),
            (MAGIC_FIND, "item_magicbonus"),
            (ATTACK_SPEED, "item_fasterattackrate"),
            (RUN_WALK, "item_fastermovevelocity"),
            (HIT_RECOVERY, "item_fastergethitrate"),
            (BLOCK_RATE, "item_fasterblockrate"),
            (CAST_RATE, "item_fastercastrate"),
        ];
        for (id, name) in names {
            assert_eq!(tables.stat_id(name), Some(id), "{name}");
        }
    }

    /// Item of base `code` with `stats`, worn on the slot `slot`.
    fn worn(code: &str, slot: u8, stats: &[(i32, i32)]) -> Item {
        Item {
            code: code.to_owned(),
            stats: stats
                .iter()
                .map(|&(id, value)| ItemStat {
                    id,
                    layer: 0,
                    value,
                })
                .collect(),
            mode: Mode::Equipped,
            body_location: slot,
            ..Item::new(0)
        }
    }

    /// Amazon of level 50, wearing `items`: strength 82, dexterity 40, energy 35, vitality 60,
    /// 5 stat and 2 skill points unspent, life 500, mana 120, stamina 300 in the save.
    fn amazon(items: Vec<Item>) -> Character {
        Character {
            class_id: 0,
            level: 50,
            strength: 82,
            dexterity: 40,
            energy: 35,
            vitality: 60,
            unused_stat_points: 5,
            unused_skill_points: 2,
            max_life: 500,
            max_mana: 120,
            max_stamina: 300,
            items,
            ..Character::default()
        }
    }

    /// Statistics of `character`.
    fn of(character: &Character) -> CharacterStatistics {
        character_statistics(CodecTables::game(), character)
    }

    /// The statistics of the naked Amazon of [`amazon`].
    fn naked() -> StatValues {
        StatValues {
            strength: 82,
            dexterity: 40,
            vitality: Some(60),
            energy: Some(35),
            life: 500,
            mana: Some(120),
            stamina: Some(300),
            resistances: Elements {
                fire: [0, -40, -100],
                cold: [0, -40, -100],
                lightning: [0, -40, -100],
                poison: [0, -40, -100],
            },
            max_resistances: Elements {
                fire: 75,
                cold: 75,
                lightning: 75,
                poison: 75,
            },
            attack_speed: 0,
            cast_rate: 0,
            hit_recovery: 0,
            run_walk: 0,
            block_rate: 0,
            magic_find: 0,
            gold_find: 0,
            damage_reduced: 0,
            damage_reduced_percent: 0,
            magic_damage_reduced: 0,
        }
    }

    #[test]
    fn a_naked_character_has_the_values_of_its_save() {
        assert_eq!(
            of(&amazon(vec![])),
            CharacterStatistics {
                unused_stat_points: 5,
                unused_skill_points: 2,
                base: naked(),
                equipped: [naked(), naked()],
            }
        );
    }

    #[test]
    fn the_items_add_their_attributes_speeds_find_and_reductions() {
        let items = vec![
            worn(
                "cap",
                1,
                &[
                    (STRENGTH, 10),
                    (DEXTERITY, 11),
                    (VITALITY, 0),
                    (ENERGY, 13),
                    (ATTACK_SPEED, 20),
                    (CAST_RATE, 21),
                    (HIT_RECOVERY, 22),
                    (RUN_WALK, 23),
                    (BLOCK_RATE, 24),
                ],
            ),
            worn(
                "amu",
                2,
                &[
                    (MAGIC_FIND, 30),
                    (GOLD_FIND, 31),
                    (DAMAGE_REDUCED, 7),
                    (DAMAGE_REDUCED_PERCENT, 8),
                    (MAGIC_DAMAGE_REDUCED, 9),
                ],
            ),
        ];
        let statistics = of(&amazon(items));
        assert_eq!(statistics.base, naked());
        let [first, second] = statistics.equipped;
        assert_eq!(first, second);
        assert_eq!(
            first,
            StatValues {
                strength: 92,
                dexterity: 51,
                energy: Some(48),
                // 13 energy × 6 / 4 for an Amazon: 19.5
                mana: Some(139),
                attack_speed: 20,
                cast_rate: 21,
                hit_recovery: 22,
                run_walk: 23,
                block_rate: 24,
                magic_find: 30,
                gold_find: 31,
                damage_reduced: 7,
                damage_reduced_percent: 8,
                magic_damage_reduced: 9,
                ..naked()
            }
        );
    }

    #[test]
    fn vitality_energy_flat_and_percent_bonuses_raise_life_mana_and_stamina() {
        let items = vec![
            worn("cap", 1, &[(VITALITY, 10), (LIFE, 25), (LIFE_PERCENT, 10)]),
            worn("amu", 2, &[(MANA, 20), (MANA_PERCENT, 10), (STAMINA, 15)]),
        ];
        let [first, _] = of(&amazon(items)).equipped;
        assert_eq!(
            first,
            StatValues {
                vitality: Some(70),
                // 500 + 25 + 10 vitality × 12 / 4 + 10 % of the base 500
                life: 605,
                // 120 + 20 + 10 % of the base 120
                mana: Some(152),
                // 300 + 15 + 10 vitality × 4 / 4
                stamina: Some(325),
                ..naked()
            }
        );
    }

    #[test]
    fn the_quarters_and_the_percents_are_summed_before_rounding_down() {
        // an Assassin: 5 / 4 stamina per vitality, 7 / 4 mana per energy
        let assassin = Character {
            class_id: 6,
            max_mana: 125,
            ..amazon(vec![worn(
                "cap",
                1,
                &[(VITALITY, 3), (ENERGY, 1), (MANA_PERCENT, 2)],
            )])
        };
        let [first, _] = of(&assassin).equipped;
        // 300 + 3.75
        assert_eq!(first.stamina, Some(303));
        // 125 + 1.75 + 2.5: 129.25, not 125 + 1 + 2
        assert_eq!(first.mana, Some(129));
        // 500 + 3 × 12 / 4
        assert_eq!(first.life, 509);
    }

    #[test]
    fn a_class_unknown_to_the_game_gets_nothing_from_vitality_and_energy() {
        let unknown = Character {
            class_id: 9,
            ..amazon(vec![worn("cap", 1, &[(VITALITY, 10), (ENERGY, 10)])])
        };
        let [first, _] = of(&unknown).equipped;
        assert_eq!(
            (first.life, first.mana, first.stamina),
            (500, Some(120), Some(300))
        );
    }

    #[test]
    fn the_resistances_get_the_penalty_of_each_difficulty_within_their_bounds() {
        let items = vec![
            worn(
                "cap",
                1,
                &[
                    (FIRE_RESISTANCE, 30),
                    (COLD_RESISTANCE, 100),
                    (MAX_COLD_RESISTANCE, 10),
                ],
            ),
            worn(
                "amu",
                2,
                &[
                    (COLD_RESISTANCE, 20),
                    (LIGHTNING_RESISTANCE, 200),
                    (MAX_LIGHTNING_RESISTANCE, 30),
                    (POISON_RESISTANCE, -50),
                    (MAX_POISON_RESISTANCE, 3),
                ],
            ),
        ];
        let [first, _] = of(&amazon(items)).equipped;
        assert_eq!(
            first.resistances,
            Elements {
                fire: [30, -10, -70],
                // capped at 75 + 10
                cold: [85, 80, 20],
                // capped at 95, never more
                lightning: [95, 95, 95],
                // never below −100
                poison: [-50, -90, -100],
            }
        );
        assert_eq!(
            first.max_resistances,
            Elements {
                fire: 75,
                cold: 85,
                lightning: 95,
                poison: 78,
            }
        );
    }

    #[test]
    fn each_weapon_set_counts_its_own_hands() {
        let items = vec![
            worn("hax", 4, &[(ATTACK_SPEED, 20)]),
            worn("hax", 11, &[(CAST_RATE, 30)]),
        ];
        let [first, second] = of(&amazon(items)).equipped;
        assert_eq!((first.attack_speed, first.cast_rate), (20, 0));
        assert_eq!((second.attack_speed, second.cast_rate), (0, 30));
    }

    /// The Amazon of [`amazon`] with a desert mercenary of act 2 in Hell (type 34) of level 94
    /// wearing `merc_items`, and herself `items`.
    fn hiring(merc_items: Vec<Item>, items: Vec<Item>) -> Character {
        Character {
            has_mercenary: true,
            mercenary_type: Some(34),
            mercenary_experience: Some(110_609_912),
            merc_items,
            ..amazon(items)
        }
    }

    /// The statistics of the naked mercenary of [`hiring`]: `hireling.txt` at level 94.
    fn naked_mercenary() -> StatValues {
        StatValues {
            strength: 206,
            dexterity: 167,
            vitality: None,
            energy: None,
            life: 2190,
            mana: None,
            stamina: None,
            // 161, capped at 75
            resistances: Elements {
                fire: [75, 75, 61],
                cold: [75, 75, 61],
                lightning: [75, 75, 61],
                poison: [75, 75, 61],
            },
            ..naked()
        }
    }

    #[test]
    fn a_mercenary_has_the_values_of_its_type_and_level_then_those_of_its_items() {
        let merc_items = vec![worn(
            "cap",
            1,
            &[
                (STRENGTH, 5),
                (VITALITY, 10),
                (ENERGY, 10),
                (LIFE, 20),
                (LIFE_PERCENT, 10),
                (MANA, 10),
                (FIRE_RESISTANCE, 10),
                (MAGIC_FIND, 25),
            ],
        )];
        let items = vec![worn("amu", 2, &[(STRENGTH, 50)])];
        let statistics = mercenary_statistics(CodecTables::game(), &hiring(merc_items, items))
            .expect("a known mercenary");
        assert_eq!(statistics.level, 94);
        assert_eq!(statistics.base, naked_mercenary());
        assert_eq!(
            statistics.equipped,
            StatValues {
                strength: 211,
                // 2190 + 20 + 10 % of 2190; the vitality gives no life to a mercenary
                life: 2429,
                resistances: Elements {
                    fire: [75, 75, 71],
                    ..naked_mercenary().resistances
                },
                magic_find: 25,
                ..naked_mercenary()
            }
        );
    }

    /// The reference character `bytes` (`backend/testdata/saves/`).
    fn reference(bytes: &[u8]) -> Character {
        d2r_save::character::read_d2s(bytes).expect("a reference save")
    }

    /// Resistances fire, cold, lightning and poison of the three difficulties.
    fn resistances(
        fire: [i32; 3],
        cold: [i32; 3],
        lightning: [i32; 3],
        poison: [i32; 3],
    ) -> Elements<[i32; 3]> {
        Elements {
            fire,
            cold,
            lightning,
            poison,
        }
    }

    /// Eikar, Warlock of level 95 (`charstats.txt`: 3 life, 1 stamina and 2 mana per point).
    #[test]
    fn statistics_of_the_reference_warlock() {
        let eikar = reference(include_bytes!("../../../testdata/saves/Eikar.d2s"));
        let statistics = of(&eikar);
        assert_eq!(
            (
                statistics.unused_stat_points,
                statistics.unused_skill_points
            ),
            (0, 0)
        );
        let base = StatValues {
            strength: 47,
            dexterity: 20,
            vitality: Some(478),
            energy: Some(20),
            life: 1662,
            mana: Some(161),
            stamina: Some(633),
            ..naked()
        };
        assert_eq!(statistics.base, base);
        let [first, second] = statistics.equipped;
        assert_eq!(
            first,
            StatValues {
                strength: 68,
                dexterity: 27,
                vitality: Some(513),
                energy: Some(76),
                life: 1927,
                mana: Some(423),
                stamina: Some(763),
                resistances: resistances([52, 12, -48], [75, 75, 16], [75, 62, 2], [75, 75, 27]),
                cast_rate: 130,
                hit_recovery: 20,
                run_walk: 20,
                magic_find: 111,
                gold_find: 156,
                damage_reduced_percent: 10,
                magic_damage_reduced: 8,
                ..base.clone()
            }
        );
        assert_eq!(
            second,
            StatValues {
                strength: 68,
                dexterity: 27,
                vitality: Some(495),
                energy: Some(27),
                life: 1873,
                mana: Some(325),
                stamina: Some(745),
                resistances: resistances(
                    [11, -29, -89],
                    [75, 35, -25],
                    [61, 21, -39],
                    [75, 46, -14]
                ),
                cast_rate: 60,
                hit_recovery: 20,
                run_walk: 20,
                magic_find: 111,
                gold_find: 156,
                damage_reduced_percent: 10,
                magic_damage_reduced: 2,
                ..base
            }
        );
    }

    /// Lydia, Amazon of level 94 (`charstats.txt`: 3 life, 1 stamina and 1.5 mana per point).
    #[test]
    fn statistics_of_the_reference_amazon() {
        let lydia = reference(include_bytes!("../../../testdata/saves/Lydia.d2s"));
        let statistics = of(&lydia);
        assert_eq!(
            (
                statistics.unused_stat_points,
                statistics.unused_skill_points
            ),
            (0, 0)
        );
        let base = StatValues {
            strength: 29,
            dexterity: 123,
            vitality: Some(393),
            energy: Some(15),
            life: 1415,
            mana: Some(154),
            stamina: Some(550),
            ..naked()
        };
        assert_eq!(statistics.base, base);
        let [first, second] = statistics.equipped;
        assert_eq!(
            first,
            StatValues {
                strength: 32,
                dexterity: 159,
                life: 1450,
                mana: Some(194),
                stamina: Some(555),
                resistances: resistances(
                    [21, -19, -79],
                    [8, -32, -92],
                    [62, 22, -38],
                    [38, -2, -62]
                ),
                attack_speed: 60,
                run_walk: 20,
                magic_find: 36,
                gold_find: 385,
                ..base.clone()
            }
        );
        assert_eq!(
            second,
            StatValues {
                strength: 32,
                dexterity: 159,
                energy: Some(25),
                life: 1450,
                mana: Some(435),
                stamina: Some(555),
                resistances: resistances([75, 56, -4], [75, 43, -17], [75, 75, 37], [75, 73, 13]),
                attack_speed: 40,
                cast_rate: 70,
                run_walk: 20,
                magic_find: 36,
                gold_find: 92,
                ..base
            }
        );
    }

    /// The mercenaries of Eikar and Lydia: desert mercenaries of act 2 of level 94 (types 34
    /// and 11), who wear nothing in the reference saves.
    #[test]
    fn statistics_of_the_reference_mercenaries() {
        for bytes in [
            &include_bytes!("../../../testdata/saves/Eikar.d2s")[..],
            &include_bytes!("../../../testdata/saves/Lydia.d2s")[..],
        ] {
            let statistics = mercenary_statistics(CodecTables::game(), &reference(bytes))
                .expect("a known mercenary");
            assert_eq!(statistics.base, naked_mercenary());
            assert_eq!(statistics.equipped, naked_mercenary());
        }
    }

    #[test]
    fn a_character_without_a_mercenary_has_no_mercenary_statistics() {
        assert_eq!(
            mercenary_statistics(CodecTables::game(), &amazon(vec![])),
            None
        );
    }
}
