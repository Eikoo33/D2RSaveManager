//! The auras a user can switch on for the values with the skills of a character and of its
//! mercenary, as the API answers them, and the text form of their origins and of their keys.

use std::collections::{BTreeMap, BTreeSet};

use d2r_core::statistics::Source;
use d2r_core::statistics::auras::{AuraChoice, AuraOrigin, AvailableAura};
use d2r_core::statistics::timed_skills::TimedSkillId;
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
    /// Where it comes from: `item` (the items of the character), `mercenary` (the skill of its
    /// mercenary) or `mercenaryItem` (the items its mercenary wears).
    #[serde(serialize_with = "serialize_origin")]
    pub origin: AuraOrigin,
    /// Its level with the weapon set I, then II: null for a weapon set without it.
    pub levels: [Option<i64>; 2],
    /// Whether it changes a value of the sheet of the character, with one of the weapon sets at
    /// least, when no other origin gives the same aura.
    pub reaches_character: bool,
    /// The same for the sheet of the mercenary.
    pub reaches_mercenary: bool,
    /// The items that give it (`item`, `mercenaryItem`), each one once; empty for the skill of
    /// the mercenary.
    pub sources: Vec<AuraSource>,
    /// The items that only raise its level (`mercenary`), each one once; empty for an aura
    /// that items give.
    pub level_sources: Vec<AuraSource>,
}

/// The auras that change a value of a sheet, with the weapon set I, then II.
#[derive(Clone, Debug, Default)]
pub(crate) struct AvailableAuras {
    /// Those of the sheet of the character.
    pub(crate) character: [Vec<AvailableAura>; 2],
    /// Those of the sheet of its mercenary.
    pub(crate) mercenary: [Vec<AvailableAura>; 2],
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
    /// `source` as `names` names it, `None` for what is no item: the base level of a skill, and a
    /// skill that raises the level (Battle Command). The own set bonuses of an item are that item.
    fn of(source: &Source, names: &SourceNames<'_>) -> Option<AuraSource> {
        let slot = match source {
            Source::Item { index } | Source::OwnSetBonus { index } => (names.item_slot)(*index),
            Source::Skill { .. } => return None,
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

/// The auras of `available` that count for a user whose choice is
/// `keys`, the [`AuraOption::key`]s of the auras of the items and of the mercenary separated by
/// commas: none for an empty text, all of them without it. A key of no other aura is ignored. `own`
/// is the aura of the character itself with each weapon set, that of its buttons, and `timed` the
/// skills with a duration that the user chose.
pub(crate) fn aura_choice(
    available: &AvailableAuras,
    keys: Option<&str>,
    own: [Option<i32>; 2],
    timed: &BTreeSet<TimedSkillId>,
) -> AuraChoice {
    let mut choice = AuraChoice {
        own,
        timed: timed.clone(),
        ..AuraChoice::by_default(
            &[&available.character[..], &available.mercenary]
                .concat()
                .concat(),
        )
    };
    if let Some(keys) = keys {
        let keys: Vec<&str> = keys.split(',').collect();
        choice
            .others
            .retain(|&(origin, skill_id)| keys.contains(&key_of(origin, skill_id).as_str()));
    }
    choice
}

/// The key of the aura `skill_id` of `origin` ([`AuraOption::key`]).
fn key_of(origin: AuraOrigin, skill_id: i32) -> String {
    format!("{}:{skill_id}", origin_text(origin))
}

impl AuraOption {
    /// The options of the auras of `available`, but
    /// for those of the character itself, which are on its buttons: each origin and skill once,
    /// sorted by origin, then by skill. `character` names the items of the character, `mercenary`
    /// those of its mercenary.
    pub(crate) fn all(
        available: &AvailableAuras,
        character: &SourceNames<'_>,
        mercenary: &SourceNames<'_>,
    ) -> Vec<AuraOption> {
        let mut options = BTreeMap::new();
        // whether the sheet is that of the character, or that of its mercenary
        for (sets, is_the_character) in
            [(&available.character, true), (&available.mercenary, false)]
        {
            let auras = sets.iter().enumerate();
            let auras = auras.flat_map(|(set, auras)| auras.iter().map(move |aura| (set, aura)));
            for (set, aura) in auras.filter(|(_, aura)| aura.origin != AuraOrigin::Own) {
                let names = match aura.origin {
                    AuraOrigin::Own | AuraOrigin::Item => character,
                    AuraOrigin::Mercenary | AuraOrigin::MercenaryItem => mercenary,
                };
                let option = options
                    .entry((aura.origin, aura.skill_id))
                    .or_insert_with(|| AuraOption {
                        key: key_of(aura.origin, aura.skill_id),
                        skill_id: aura.skill_id,
                        name: (names.skill)(aura.skill_id),
                        origin: aura.origin,
                        levels: [None, None],
                        reaches_character: false,
                        reaches_mercenary: false,
                        sources: Vec::new(),
                        level_sources: Vec::new(),
                    });
                option.levels[set] = Some(aura.level.with_items);
                option.reaches_character |= is_the_character;
                option.reaches_mercenary |= !is_the_character;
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
    use std::collections::BTreeSet;

    use d2r_core::statistics::auras::{AuraOrigin, AvailableAura};
    use d2r_core::statistics::{Contribution, SkillLevel, Source};
    use d2r_test_tag::tag;

    use super::{AuraOption, AvailableAuras, aura_choice};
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

    /// `aura` with the weapon set I, on the sheet of the character alone.
    fn of_the_character(aura: AvailableAura) -> AvailableAuras {
        AvailableAuras {
            character: [vec![aura], Vec::new()],
            ..AvailableAuras::default()
        }
    }

    #[tag(unit)]
    #[test]
    fn a_choice_holds_the_auras_that_its_keys_name_and_the_own_one_of_each_weapon_set() {
        let auras = [
            (AuraOrigin::Own, 98),
            (AuraOrigin::Own, 113),
            (AuraOrigin::Item, 122),
            (AuraOrigin::Mercenary, 98),
            (AuraOrigin::MercenaryItem, 120),
        ]
        .map(|(origin, skill_id)| aura(origin, skill_id, &[(Source::Base, 1)]));
        // each aura with one of the weapon sets at least, of one of the sheets
        let (first, second) = auras.split_at(3);
        let available = AvailableAuras {
            character: [first.to_vec(), Vec::new()],
            mercenary: [Vec::new(), second.to_vec()],
        };
        let own = [Some(113), None];
        let timed = BTreeSet::from([149.into()]);
        let chosen = |keys| {
            let choice = aura_choice(&available, keys, own, &timed);
            assert_eq!((choice.own, &choice.timed), (own, &timed));
            choice.others.into_iter().collect::<Vec<_>>()
        };
        let [item, mercenary, mercenary_item] = [
            (AuraOrigin::Item, 122),
            (AuraOrigin::Mercenary, 98),
            (AuraOrigin::MercenaryItem, 120),
        ];
        assert_eq!(chosen(None), [item, mercenary, mercenary_item]);
        assert_eq!(chosen(Some("")), []);
        assert_eq!(
            chosen(Some("mercenaryItem:120,item:122")),
            [item, mercenary_item]
        );
        // an aura of the character itself, one it does not have, a text that is not a key
        let ignored = "own:98,item:98,mercenary:98,mercenary,:98,item:+122, item:122";
        assert_eq!(chosen(Some(ignored)), [mercenary]);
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
        let mut of_the_mercenary = [
            vec![
                aura(
                    AuraOrigin::MercenaryItem,
                    120,
                    &[(item(0), 12), (item(1), 3)],
                ),
                // the auras of the character itself are on its buttons
                own(&[(Source::Base, 1), (item(4), 2)]),
                aura(
                    AuraOrigin::Mercenary,
                    98,
                    &[(Source::Base, 16), (item(2), 2)],
                ),
            ],
            Vec::new(),
        ];
        let fanaticism = || aura(AuraOrigin::Item, 122, &[(item(3), 1)]);
        let of_the_character = [
            vec![own(&[(Source::Base, 1), (item(4), 2)]), fanaticism()],
            vec![
                own(&[(Source::Base, 1), (item(6), 1)]),
                aura(AuraOrigin::Item, 102, &[(item(5), 14)]),
                aura(AuraOrigin::Item, 122, &[(item(3), 1), (item(5), 2)]),
            ],
        ];
        // the same aura acts on the mercenary too
        let [first, _] = &mut of_the_mercenary;
        first.push(fanaticism());
        let available = AvailableAuras {
            character: of_the_character,
            mercenary: of_the_mercenary,
        };
        // the items that give the aura, then those that only raise its level
        let json = |origin, id, levels, reaches: (bool, bool), sources, level_sources| {
            let (character, mercenary) = reaches;
            format!(
                r#"{{"key":"{origin}:{id}","skillId":{id},"name":"Skill {id}","origin":"{origin}","levels":{levels},"reachesCharacter":{character},"reachesMercenary":{mercenary},"sources":[{sources}],"levelSources":[{level_sources}]}}"#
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
            json(
                "item",
                102,
                "[null,14]",
                (true, false),
                item(5),
                String::new(),
            ),
            json(
                "item",
                122,
                "[1,3]",
                (true, true),
                two(item(3), item(5)),
                String::new(),
            ),
            json(
                "mercenary",
                98,
                "[18,null]",
                (false, true),
                String::new(),
                of_the_mercenary(2),
            ),
            json(
                "mercenaryItem",
                120,
                "[15,null]",
                (false, true),
                two(of_the_mercenary(0), of_the_mercenary(1)),
                String::new(),
            ),
        ];
        let options = AuraOption::all(&available, &NAMES, &mercenary);
        assert_eq!(json_of(&options), format!("[{}]", expected.join(",")));
    }

    /// Battle Command raises the level: a skill is no item.
    #[tag(unit)]
    #[test]
    fn a_skill_that_raises_the_level_of_an_aura_is_not_among_its_items() {
        let command = Source::Skill {
            skill_id: 155,
            level: 13,
        };
        let raised = aura(
            AuraOrigin::Mercenary,
            98,
            &[(Source::Base, 18), (command, 1)],
        );
        let options = AuraOption::all(&of_the_character(raised), &NAMES, &NAMES);
        assert_eq!(options.len(), 1);
        let option = &options[0];
        assert_eq!(option.levels, [Some(19), None]);
        assert_eq!(option.level_sources, []);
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
        let options = AuraOption::all(&of_the_character(given), &names, &NAMES);
        let sources = [
            r#"{"name":"Dream","itemId":"/Owner#1","slot":1}"#,
            r#"{"name":"Dream","itemId":"/Owner#5","slot":5}"#,
            r#"{"name":"Set Sander's Folly","itemId":null,"slot":null}"#,
        ];
        assert_eq!(
            json_of(&options),
            format!(
                r#"[{{"key":"item:118","skillId":118,"name":"Skill 118","origin":"item","levels":[32,null],"reachesCharacter":true,"reachesMercenary":false,"sources":[{}],"levelSources":[]}}]"#,
                sources.join(",")
            )
        );
    }
}
