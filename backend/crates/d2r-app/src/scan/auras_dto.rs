//! The auras a user can switch on for the values with the skills of a character and of its
//! mercenary, as the API answers them, and the text form of their origins and of their keys.

use std::collections::BTreeMap;

use d2r_core::statistics::Source;
use d2r_core::statistics::auras::{AuraChoice, AuraOrigin, AvailableAura};
use serde::{Serialize, Serializer};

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
    #[serde(serialize_with = "serialize_origin")]
    pub origin: AuraOrigin,
    /// Its level with the weapon set I, then II: null for a weapon set without it.
    pub levels: [Option<i64>; 2],
    /// The items that give it (`item`, `mercenaryItem`), each one once; empty for a skill (`own`,
    /// `mercenary`).
    pub sources: Vec<AuraSource>,
    /// The items that only raise its level (`own`, `mercenary`), each one once; empty for an aura
    /// that items give.
    pub level_sources: Vec<AuraSource>,
}

/// An item, or the bonuses of a whole set, that gives an aura or raises its level.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuraSource {
    /// The name of the item or of the set, in the item language.
    pub name: String,
    /// Id (`ItemRecord.id`) of the item, null for a set.
    pub item_id: Option<String>,
    /// The number of the slot of the item (1 head … 12 left hand of the second weapon set), null
    /// for an item that is not worn (a charm) and for a set.
    pub slot: Option<u16>,
}

impl AuraSource {
    /// `source` as `names` names it, `None` for the base level of a skill. The own set bonuses of
    /// an item are that item.
    fn of(source: &Source, names: &SourceNames<'_>) -> Option<AuraSource> {
        let slot = match source {
            Source::Item { index } | Source::OwnSetBonus { index } => (names.item_slot)(*index),
            _ => None,
        };
        let named = names.name(source.clone());
        Some(AuraSource {
            name: named.name?,
            item_id: named.item_id,
            slot,
        })
    }
}

/// Writes `origin` as its text.
fn serialize_origin<S: Serializer>(origin: &AuraOrigin, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(origin_text(*origin))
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

/// The choice of the auras of `options` that `keys` names, their [`AuraOption::key`]s separated by
/// commas: no aura for an empty text. A key that names no option is ignored. The character has one
/// aura of its own active at a time: the first of the options is kept.
pub(crate) fn choice_of(options: &[AuraOption], keys: &str) -> AuraChoice {
    let mut choice = AuraChoice::default();
    for option in options {
        if !keys.split(',').any(|key| key == option.key) {
            continue;
        }
        if option.origin == AuraOrigin::Own {
            // the same one with the two weapon sets
            for own in &mut choice.own {
                own.get_or_insert(option.skill_id);
            }
        } else {
            choice.others.insert((option.origin, option.skill_id));
        }
    }
    choice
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
                let names = match aura.origin {
                    AuraOrigin::Own | AuraOrigin::Item => character,
                    AuraOrigin::Mercenary | AuraOrigin::MercenaryItem => mercenary,
                };
                let option = options
                    .entry((aura.origin, aura.skill_id))
                    .or_insert_with(|| AuraOption {
                        key: format!("{}:{}", origin_text(aura.origin), aura.skill_id),
                        skill_id: aura.skill_id,
                        name: (names.skill)(aura.skill_id),
                        origin: aura.origin,
                        levels: [None, None],
                        sources: Vec::new(),
                        level_sources: Vec::new(),
                    });
                option.levels[set] = Some(aura.level.with_items);
                let sources = match aura.origin {
                    AuraOrigin::Item | AuraOrigin::MercenaryItem => &mut option.sources,
                    AuraOrigin::Own | AuraOrigin::Mercenary => &mut option.level_sources,
                };
                let parts = aura.level.detail.iter();
                for source in parts.filter_map(|part| AuraSource::of(&part.source, names)) {
                    if !sources.contains(&source) {
                        sources.push(source);
                    }
                }
            }
        }
        options.into_values().collect()
    }
}

#[cfg(test)]
mod tests {
    use d2r_core::statistics::auras::{AuraChoice, AuraOrigin, AvailableAura};
    use d2r_core::statistics::{Contribution, SkillLevel, Source};
    use d2r_test_tag::tag;

    use super::{AuraOption, choice_of};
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

    #[tag(unit)]
    #[test]
    fn a_choice_holds_the_options_that_its_keys_name() {
        let options = [
            (AuraOrigin::Own, 98),
            (AuraOrigin::Own, 113),
            (AuraOrigin::Item, 122),
            (AuraOrigin::Mercenary, 98),
            (AuraOrigin::MercenaryItem, 120),
        ]
        .map(|(origin, skill_id)| aura(origin, skill_id, &[(Source::Base, 1)]));
        let options = AuraOption::all(&[options.into(), Vec::new()], &NAMES, &NAMES);
        let chosen = |keys| {
            let AuraChoice { own, others } = choice_of(&options, keys);
            (own, others.into_iter().collect::<Vec<_>>())
        };
        assert_eq!(chosen(""), ([None; 2], vec![]));
        assert_eq!(
            chosen("item:122,mercenaryItem:120,own:113"),
            (
                [Some(113); 2],
                vec![(AuraOrigin::Item, 122), (AuraOrigin::MercenaryItem, 120)]
            )
        );
        // an aura it does not have, a wrong origin, a text that is not a key
        let ignored = "own:122,item:98,mercenary:98,mercenary,:98,item:+122, item:122";
        assert_eq!(
            chosen(ignored),
            ([None; 2], vec![(AuraOrigin::Mercenary, 98)])
        );
        assert_eq!(chosen("own:113,own:98"), ([Some(98); 2], vec![]));
    }

    /// The JSON of `options`.
    fn json_of(options: &[AuraOption]) -> String {
        serde_json::to_string(options).expect("serializable")
    }

    #[tag(unit)]
    #[test]
    fn an_option_is_written_once_with_its_level_for_each_weapon_set_and_its_items() {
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
                aura(
                    AuraOrigin::Mercenary,
                    98,
                    &[(Source::Base, 16), (item(2), 2)],
                ),
                // the same aura acts on the mercenary too
                own(&[(Source::Base, 1), (item(4), 2)]),
                aura(AuraOrigin::Item, 122, &[(item(3), 1)]),
            ],
            vec![
                own(&[(Source::Base, 1), (item(6), 1)]),
                aura(AuraOrigin::Item, 102, &[(item(5), 14)]),
                aura(AuraOrigin::Item, 122, &[(item(3), 1), (item(5), 2)]),
            ],
        ];
        // the items that give the aura, then those that only raise its level
        let json = |origin, id, levels, sources, level_sources| {
            format!(
                r#"{{"key":"{origin}:{id}","skillId":{id},"name":"Skill {id}","origin":"{origin}","levels":{levels},"sources":[{sources}],"levelSources":[{level_sources}]}}"#
            )
        };
        let source = |name, index: usize| {
            // the item 0 is not worn, each other one is at the slot of its index
            let slot = if index == 0 {
                "null".to_owned()
            } else {
                index.to_string()
            };
            format!(r#"{{"name":"{name} {index}","itemId":"/Owner#{index}","slot":{slot}}}"#)
        };
        let item = |index| source("Item", index);
        let of_the_mercenary = |index| source("Mercenary item", index);
        let two = |first: String, second: String| format!("{first},{second}");
        let expected = [
            json("own", 98, "[3,2]", String::new(), two(item(4), item(6))),
            json("item", 102, "[null,14]", item(5), String::new()),
            json("item", 122, "[1,3]", two(item(3), item(5)), String::new()),
            json(
                "mercenary",
                98,
                "[18,null]",
                String::new(),
                of_the_mercenary(2),
            ),
            json(
                "mercenaryItem",
                120,
                "[15,null]",
                two(of_the_mercenary(0), of_the_mercenary(1)),
                String::new(),
            ),
        ];
        let options = AuraOption::all(&available, &NAMES, &mercenary);
        assert_eq!(json_of(&options), format!("[{}]", expected.join(",")));
    }

    /// An item is there once, with its own set bonuses; two items of the same name are two sources.
    /// The bonus of a whole set is no item.
    #[tag(unit)]
    #[test]
    fn each_item_that_gives_an_aura_is_a_source_of_its_own() {
        let names = SourceNames {
            item: &|_| "Dream".to_owned(),
            ..NAMES
        };
        let given = aura(
            AuraOrigin::Item,
            118,
            &[
                (Source::Item { index: 1 }, 15),
                (Source::OwnSetBonus { index: 1 }, 1),
                (Source::Item { index: 5 }, 15),
                (
                    Source::SetBonus {
                        set_key: "Sander's Folly".to_owned(),
                        pieces: 2,
                    },
                    1,
                ),
            ],
        );
        let options = AuraOption::all(&[vec![given], Vec::new()], &names, &NAMES);
        let sources = [
            r#"{"name":"Dream","itemId":"/Owner#1","slot":1}"#,
            r#"{"name":"Dream","itemId":"/Owner#5","slot":5}"#,
            r#"{"name":"Set Sander's Folly","itemId":null,"slot":null}"#,
        ];
        assert_eq!(
            json_of(&options),
            format!(
                r#"[{{"key":"item:118","skillId":118,"name":"Skill 118","origin":"item","levels":[32,null],"sources":[{}],"levelSources":[]}}]"#,
                sources.join(",")
            )
        );
    }
}
