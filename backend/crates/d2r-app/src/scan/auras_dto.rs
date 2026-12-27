//! The auras a user can switch on for the values with the skills of a character and of its
//! mercenary, as the API answers them, and the text form of their origins and of their keys.

use std::collections::BTreeMap;

use d2r_core::statistics::auras::{AuraOrigin, AvailableAura};
use serde::Serialize;

use crate::scan::statistics_dto::SourceNames;

/// An aura that acts on a character or on its mercenary, with one weapon set of the character at
/// least.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuraOption {
    /// Its key, `<origin>:<skill_id>` (`mercenary:98`): it names the aura in a choice.
    pub key: String,
    /// Identifier of the skill (`*Id` of `skills.txt`).
    pub skill_id: i32,
    /// The name of the skill, in the item language.
    pub name: String,
    /// Where it comes from: `own` (a skill of the character), `item` (its items), `mercenary`
    /// (the skill of its mercenary) or `mercenaryItem` (the items its mercenary wears).
    pub origin: &'static str,
    /// Its level with the weapon set I, then II: null for a weapon set without it.
    pub levels: [Option<i64>; 2],
    /// The names of the items that give it (`item`, `mercenaryItem`), in the item language;
    /// empty for the other origins.
    pub source_names: Vec<String>,
}

/// The text of `origin` in the API: `own`, `item`, `mercenary` or `mercenaryItem`.
pub(crate) fn origin_text(origin: AuraOrigin) -> &'static str {
    match origin {
        AuraOrigin::Own => "own",
        AuraOrigin::Item => "item",
        AuraOrigin::Mercenary => "mercenary",
        AuraOrigin::MercenaryItem => "mercenaryItem",
    }
}

impl AuraOption {
    /// The options of the auras of `available`, those that act with the weapon set I, then II,
    /// each origin and skill once: sorted by origin, then by skill. `character` names the items
    /// of the character, `mercenary` those of its mercenary.
    pub(crate) fn all(
        available: &[Vec<AvailableAura>; 2],
        character: &SourceNames<'_>,
        mercenary: &SourceNames<'_>,
    ) -> Vec<AuraOption> {
        let mut options = BTreeMap::new();
        for (set, auras) in available.iter().enumerate() {
            for aura in auras {
                let origin = origin_text(aura.origin);
                let names = match aura.origin {
                    AuraOrigin::Own | AuraOrigin::Item => character,
                    AuraOrigin::Mercenary | AuraOrigin::MercenaryItem => mercenary,
                };
                let option = options
                    .entry((aura.origin, aura.skill_id))
                    .or_insert_with(|| AuraOption {
                        key: format!("{origin}:{}", aura.skill_id),
                        skill_id: aura.skill_id,
                        name: (names.skill)(aura.skill_id),
                        origin,
                        levels: [None, None],
                        source_names: Vec::new(),
                    });
                option.levels[set] = Some(aura.level.with_items);
                if matches!(aura.origin, AuraOrigin::Item | AuraOrigin::MercenaryItem) {
                    let sources = aura.level.detail.iter();
                    for name in sources.filter_map(|part| names.name(part.source.clone()).name) {
                        if !option.source_names.contains(&name) {
                            option.source_names.push(name);
                        }
                    }
                }
            }
        }
        options.into_values().collect()
    }
}

#[cfg(test)]
mod tests {
    use d2r_core::statistics::auras::{AuraOrigin, AvailableAura};
    use d2r_core::statistics::{Contribution, SkillLevel, Source};

    use super::AuraOption;
    use crate::scan::statistics_dto::SourceNames;
    use crate::scan::statistics_dto::tests::NAMES;

    /// The aura `skill_id` of `origin`, each of its `parts` giving its value of the level.
    fn aura(origin: AuraOrigin, skill_id: i32, parts: &[(Source, i64)]) -> AvailableAura {
        AvailableAura {
            skill_id,
            origin,
            level: SkillLevel {
                base: 0,
                with_items: parts.iter().map(|(_, value)| value).sum(),
                detail: parts
                    .iter()
                    .map(|(source, value)| Contribution {
                        source: source.clone(),
                        value: *value,
                    })
                    .collect(),
            },
            totals: Default::default(),
        }
    }

    #[test]
    fn an_option_is_written_once_with_its_level_for_each_weapon_set_and_the_items_that_give_it() {
        let item = |index| Source::Item { index };
        let own = |parts: &[_]| aura(AuraOrigin::Own, 98, parts);
        let mercenary = SourceNames {
            item: &|index| format!("Mercenary item {index}"),
            ..NAMES
        };
        let available = [
            vec![
                aura(
                    AuraOrigin::MercenaryItem,
                    120,
                    &[(item(0), 12), (item(1), 3)],
                ),
                own(&[(Source::Base, 1), (item(4), 2)]),
                aura(AuraOrigin::Mercenary, 98, &[(Source::Base, 18)]),
                // the same aura acts on the mercenary too
                own(&[(Source::Base, 1), (item(4), 2)]),
                aura(AuraOrigin::Item, 122, &[(item(3), 1)]),
            ],
            vec![
                own(&[(Source::Base, 1)]),
                aura(AuraOrigin::Item, 102, &[(item(5), 14)]),
                aura(AuraOrigin::Item, 122, &[(item(3), 1), (item(5), 2)]),
            ],
        ];
        let json = |origin, id, levels, sources| {
            format!(
                r#"{{"key":"{origin}:{id}","skillId":{id},"name":"Skill {id}","origin":"{origin}","levels":{levels},"sourceNames":{sources}}}"#
            )
        };
        let expected = [
            json("own", 98, "[3,1]", "[]"),
            json("item", 102, "[null,14]", r#"["Item 5"]"#),
            json("item", 122, "[1,3]", r#"["Item 3","Item 5"]"#),
            json("mercenary", 98, "[18,null]", "[]"),
            json(
                "mercenaryItem",
                120,
                "[15,null]",
                r#"["Mercenary item 0","Mercenary item 1"]"#,
            ),
        ];
        let options = AuraOption::all(&available, &NAMES, &mercenary);
        assert_eq!(
            serde_json::to_string(&options).expect("serializable"),
            format!("[{}]", expected.join(","))
        );
    }
}
