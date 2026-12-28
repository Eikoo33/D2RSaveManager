//! The chances that the passive skills of a character share with its items, as the API answers
//! them (`d2r_core::statistics::passive_chances`).

use d2r_core::statistics::passive_chances::{
    PassiveChance as CoreChance, PassiveChanceKind as CoreKind,
};
use serde::Serialize;

use crate::scan::statistics_dto::{SourceLine, SourceNames};

/// A chance that a passive skill of a character gives, with what its items add to it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PassiveChance {
    /// What the chance is for.
    pub kind: PassiveChanceKind,
    /// The whole chance, in percent, rounded down.
    pub value: i64,
    /// The text of the game for that chance, in the item language.
    pub text: String,
    /// The successive rolls that make it, at least one, in their order. The pierce has one.
    pub rolls: Vec<ChanceRoll>,
}

/// What a chance is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PassiveChanceKind {
    /// A critical strike.
    CriticalStrike,
    /// A critical strike with a thrown weapon.
    ThrownCriticalStrike,
    /// A missile that passes through its target.
    Pierce,
}

/// A roll of a chance. It only counts when the ones before it failed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChanceRoll {
    /// The chance of this roll alone, in percent, at most 100.
    pub chance: i64,
    /// What it adds to the whole chance: the values of the rolls add up to it.
    pub value: i64,
    /// The parts of `chance`, adding up to it.
    pub sources: Vec<SourceLine>,
}

impl PassiveChance {
    /// The chance of the API, its sources named by `names`.
    pub fn new(chance: CoreChance, names: &SourceNames<'_>) -> Self {
        PassiveChance {
            kind: match chance.kind {
                CoreKind::CriticalStrike => PassiveChanceKind::CriticalStrike,
                CoreKind::ThrownCriticalStrike => PassiveChanceKind::ThrownCriticalStrike,
                CoreKind::Pierce => PassiveChanceKind::Pierce,
            },
            value: chance.value,
            text: chance.text,
            rolls: chance
                .rolls
                .into_iter()
                .map(|roll| ChanceRoll {
                    chance: roll.chance,
                    value: roll.value,
                    sources: names.lines(roll.detail),
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use d2r_core::statistics::passive_chances::{
        PassiveChance as CoreChance, PassiveChanceKind as CoreKind, Roll,
    };
    use d2r_core::statistics::{Contribution, Source};
    use d2r_test_tag::tag;

    use super::PassiveChance;
    use crate::scan::statistics_dto::tests::NAMES;

    /// The chance of `kind` with `rolls`, in JSON.
    fn json(kind: CoreKind, rolls: Vec<Roll>) -> String {
        let chance = CoreChance {
            kind,
            value: 75,
            text: "75% chance".to_owned(),
            rolls,
        };
        serde_json::to_string(&PassiveChance::new(chance, &NAMES)).expect("serializable")
    }

    #[tag(unit)]
    #[test]
    fn a_chance_is_written_with_its_rolls_and_their_sources() {
        let source = Source::Skill {
            skill_id: 9,
            level: 15,
        };
        let roll = Roll {
            chance: 63,
            value: 62,
            detail: vec![Contribution { source, value: 63 }],
        };
        let source = serde_json::to_string(&NAMES.lines(roll.detail.clone())).expect("sources");
        assert!(source.contains(r#""name":"Skill 9""#));
        assert_eq!(
            json(CoreKind::CriticalStrike, vec![roll]),
            format!(
                r#"{{"kind":"criticalStrike","value":75,"text":"75% chance","rolls":[{{"chance":63,"value":62,"sources":{source}}}]}}"#
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn each_kind_has_its_name() {
        for (kind, name) in [
            (CoreKind::CriticalStrike, "criticalStrike"),
            (CoreKind::ThrownCriticalStrike, "thrownCriticalStrike"),
            (CoreKind::Pierce, "pierce"),
        ] {
            let start = format!(r#"{{"kind":"{name}","#);
            assert!(json(kind, vec![]).starts_with(&start), "{name}");
        }
    }
}
