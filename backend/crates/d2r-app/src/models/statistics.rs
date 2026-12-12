//! Statistics of a character and of its mercenary, as the API answers them: the base values
//! and the values with the active items (`d2r_core::statistics`).

use d2r_core::statistics::{
    CharacterStatistics, Elements as CoreElements, MercenaryStatistics, StatValues as CoreValues,
};
use serde::Serialize;

/// A value for each element of the resistances.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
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

impl<T> From<CoreElements<T>> for Elements<T> {
    fn from(elements: CoreElements<T>) -> Self {
        Elements {
            fire: elements.fire,
            cold: elements.cold,
            lightning: elements.lightning,
            poison: elements.poison,
        }
    }
}

/// The statistics of a wearer; `vitality`, `energy`, `mana` and `stamina` are null for a
/// mercenary.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatValues {
    /// Strength.
    pub strength: i64,
    /// Dexterity.
    pub dexterity: i64,
    /// Vitality.
    pub vitality: Option<i64>,
    /// Energy.
    pub energy: Option<i64>,
    /// Maximum life.
    pub life: i64,
    /// Maximum mana.
    pub mana: Option<i64>,
    /// Maximum stamina.
    pub stamina: Option<i64>,
    /// Resistances in Normal, Nightmare and Hell, capped.
    pub resistances: Elements<[i32; 3]>,
    /// Maximum resistances.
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

impl From<CoreValues> for StatValues {
    fn from(values: CoreValues) -> Self {
        StatValues {
            strength: values.strength,
            dexterity: values.dexterity,
            vitality: values.vitality,
            energy: values.energy,
            life: values.life,
            mana: values.mana,
            stamina: values.stamina,
            resistances: values.resistances.into(),
            max_resistances: values.max_resistances.into(),
            attack_speed: values.attack_speed,
            cast_rate: values.cast_rate,
            hit_recovery: values.hit_recovery,
            run_walk: values.run_walk,
            block_rate: values.block_rate,
            magic_find: values.magic_find,
            gold_find: values.gold_find,
            damage_reduced: values.damage_reduced,
            damage_reduced_percent: values.damage_reduced_percent,
            magic_damage_reduced: values.magic_damage_reduced,
        }
    }
}

/// The statistics of a character.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterStats {
    /// Stat points not spent.
    pub unused_stat_points: u32,
    /// Skill points not spent.
    pub unused_skill_points: u32,
    /// Values of the save, without the items.
    pub base: StatValues,
    /// Values with the active items, with the weapon set I then the weapon set II.
    pub equipped: [StatValues; 2],
}

impl From<CharacterStatistics> for CharacterStats {
    fn from(statistics: CharacterStatistics) -> Self {
        CharacterStats {
            unused_stat_points: statistics.unused_stat_points,
            unused_skill_points: statistics.unused_skill_points,
            base: statistics.base.into(),
            equipped: statistics.equipped.map(StatValues::from),
        }
    }
}

/// The statistics of the mercenary of a character.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MercenaryStats {
    /// Its level, for the requirements of its items.
    pub level: u8,
    /// Values of its type at its level, without the items.
    pub base: StatValues,
    /// Values with the items it wears.
    pub equipped: StatValues,
}

impl From<MercenaryStatistics> for MercenaryStats {
    fn from(statistics: MercenaryStatistics) -> Self {
        MercenaryStats {
            level: statistics.level,
            base: statistics.base.into(),
            equipped: statistics.equipped.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use d2r_core::statistics::{
        CharacterStatistics, Elements, MercenaryStatistics, StatValues as CoreValues,
    };

    use super::{CharacterStats, MercenaryStats};

    /// Values of a character, all different.
    fn character_values(strength: i64) -> CoreValues {
        CoreValues {
            strength,
            dexterity: 2,
            vitality: Some(3),
            energy: Some(4),
            life: 5,
            mana: Some(6),
            stamina: Some(7),
            resistances: Elements {
                fire: [8, -32, -92],
                cold: [9, -31, -91],
                lightning: [10, -30, -90],
                poison: [11, -29, -89],
            },
            max_resistances: Elements {
                fire: 76,
                cold: 77,
                lightning: 78,
                poison: 79,
            },
            attack_speed: 12,
            cast_rate: 13,
            hit_recovery: 14,
            run_walk: 15,
            block_rate: 16,
            magic_find: 17,
            gold_find: 18,
            damage_reduced: 19,
            damage_reduced_percent: 20,
            magic_damage_reduced: 21,
        }
    }

    /// [`character_values`] in JSON.
    fn character_json(strength: i64) -> String {
        format!(
            r#"{{"strength":{strength},"dexterity":2,"vitality":3,"energy":4,"life":5,"mana":6,"stamina":7,"resistances":{{"fire":[8,-32,-92],"cold":[9,-31,-91],"lightning":[10,-30,-90],"poison":[11,-29,-89]}},"maxResistances":{{"fire":76,"cold":77,"lightning":78,"poison":79}},"attackSpeed":12,"castRate":13,"hitRecovery":14,"runWalk":15,"blockRate":16,"magicFind":17,"goldFind":18,"damageReduced":19,"damageReducedPercent":20,"magicDamageReduced":21}}"#
        )
    }

    #[test]
    fn character_statistics_are_written_with_the_names_of_the_api() {
        let statistics = CharacterStatistics {
            unused_stat_points: 5,
            unused_skill_points: 2,
            base: character_values(1),
            equipped: [character_values(101), character_values(201)],
        };
        assert_eq!(
            serde_json::to_string(&CharacterStats::from(statistics)).expect("serializable"),
            format!(
                r#"{{"unusedStatPoints":5,"unusedSkillPoints":2,"base":{},"equipped":[{},{}]}}"#,
                character_json(1),
                character_json(101),
                character_json(201)
            )
        );
    }

    #[test]
    fn mercenary_statistics_are_written_with_their_level_and_null_attributes() {
        let values = |strength| CoreValues {
            vitality: None,
            energy: None,
            mana: None,
            stamina: None,
            ..character_values(strength)
        };
        let statistics = MercenaryStatistics {
            level: 94,
            base: values(206),
            equipped: values(211),
        };
        let json = |strength: i64| {
            character_json(strength)
                .replace(
                    r#""vitality":3,"energy":4"#,
                    r#""vitality":null,"energy":null"#,
                )
                .replace(r#""mana":6,"stamina":7"#, r#""mana":null,"stamina":null"#)
        };
        assert_eq!(
            serde_json::to_string(&MercenaryStats::from(statistics)).expect("serializable"),
            format!(
                r#"{{"level":94,"base":{},"equipped":{}}}"#,
                json(206),
                json(211)
            )
        );
    }
}
