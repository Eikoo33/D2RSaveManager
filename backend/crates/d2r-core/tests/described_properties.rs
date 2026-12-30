//! What the properties of the unique and set items give ([`Properties`]), read as the lines the
//! description writes: the text of some properties, then every property of both tables.

use std::collections::BTreeMap;

use d2r_core::describe::item_describer::ItemDescriber;
use d2r_game_data::codec_tables::CodecTables;
use d2r_game_data::game_kind::GameKind::{self, Expansion, Warlock};
use d2r_game_data::item_stat::ItemStat;
use d2r_game_data::language::Language::{En, Fr};
use d2r_game_data::properties::effects::Effect;
use d2r_game_data::properties::{Properties, Property};
use d2r_test_tag::tag;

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
fn a_chance_to_cast_gives_its_stat_with_the_skill_and_its_level() {
    // Cow King's Leathers complete: 25 % chance to cast level 5 of the skill 42 when struck,
    // the skill in the parameter, the chance in the minimum and the level in the maximum
    let property = Property {
        code: "gethit-skill".to_owned(),
        param: 42,
        value: 25,
        max: 5,
    };
    let layer = 42 * 64 + 5;
    assert_eq!(
        Properties::game(Warlock).stats(CodecTables::game(Warlock), &property),
        [ItemStat {
            id: 201,
            layer,
            value: 25
        }]
    );
    let text = ItemDescriber::game(Warlock)
        .summed_stat_text(201, layer, 25, En)
        .map(|summed| summed.text);
    assert_eq!(
        text.as_deref(),
        Some("25% Chance to cast level 5 Static Field when struck")
    );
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
