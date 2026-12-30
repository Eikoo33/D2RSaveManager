//! The description of the rows of `uniqueitems.txt` and `setitems.txt` of both kinds of game
//! (`describe_rows`): the lines of some items, then every row.

use std::collections::BTreeSet;

use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::describe::table_rows::{RowsDescription, WithoutLine};
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language::{self, En, Fr};
use d2r_game_data::properties::Property;
use d2r_test_tag::tag;

/// The key of the name and the properties of every unique item, then of every set item.
fn rows(kind: GameKind) -> Vec<(&'static str, &'static [Property])> {
    let tables = ItemDescriber::game(kind).uniques_and_sets;
    let uniques = tables.uniques().into_iter();
    let set_items = tables.set_items().into_iter();
    uniques
        .map(|row| (row.name_key.as_str(), row.properties.as_slice()))
        .chain(set_items.map(|row| (row.name_key.as_str(), row.properties.as_slice())))
        .collect()
}

fn describe(kind: GameKind, properties: &[Property], language: Language) -> RowsDescription {
    let rows: Vec<(usize, &Property)> = properties.iter().enumerate().collect();
    ItemDescriber::game(kind).describe_rows(&rows, language)
}

/// The lines of the item `name`, the same in both kinds of game.
fn lines(name: &str, language: Language) -> Vec<String> {
    let [expansion, warlock] = [GameKind::Expansion, GameKind::Warlock].map(|kind| {
        let rows = rows(kind);
        let (_, properties) = rows.iter().find(|&&(key, _)| key == name).expect("an item");
        let lines = describe(kind, properties, language).lines;
        lines.into_iter().map(|line| line.text).collect::<Vec<_>>()
    });
    assert_eq!(expansion, warlock, "{name}");
    warlock
}

#[tag(unit)]
#[test]
fn a_rolled_enhanced_damage_beside_fixed_values() {
    assert_eq!(
        lines("The Gnasher", En),
        [
            "+(60-70)% Enhanced Damage",
            "+20% Chance of Crushing Blow",
            "+50% Chance of Open Wounds",
            "+8 to Strength",
        ]
    );
    assert_eq!(
        lines("The Gnasher", Fr),
        [
            "+(60-70)% de dégâts supplémentaires",
            "+20% de chances de coup écrasant",
            "+50% de chances de blessures ouvertes",
            "+8 à la Force",
        ]
    );
}

#[tag(unit)]
#[test]
fn a_rolled_value_of_every_resistance() {
    assert_eq!(
        lines("The Ward", En),
        [
            "10% Increased Chance of Blocking",
            "+100% Enhanced Defense",
            "+40 Defense",
            "+10 to Strength",
            "All Resistances +(30-50)",
            "Magic Damage Reduced by 2",
        ]
    );
    assert_eq!(
        lines("The Ward", Fr),
        [
            "10% de chances suppl. de bloquer",
            "Défense augmentée de +100%",
            "+40 à la défense",
            "+10 à la Force",
            "+(30-50) à toutes les résistances",
            "Dégâts magiques réduits de 2",
        ]
    );
}

#[tag(unit)]
#[test]
fn resistances_rolled_one_by_one() {
    assert_eq!(
        lines("Rockstopper", En),
        [
            "+30% Faster Hit Recovery",
            "+(160-220)% Enhanced Defense",
            "+15 to Vitality",
            "Cold Resist +(20-40)%",
            "Lightning Resist +(20-40)%",
            "Fire Resist +(20-50)%",
            "Physical Damage Received Reduced by 10%",
        ]
    );
    assert_eq!(
        lines("Rockstopper", Fr),
        [
            "Récupération très rapide après un coup\u{a0}: +30%",
            "Défense augmentée de +(160-220)%",
            "+15 à la Vitalité",
            "Résistance au Froid\u{a0}: +(20-40)%",
            "Résistance à la Foudre\u{a0}: +(20-40)%",
            "Résistance au Feu\u{a0}: +(20-50)%",
            "Dégâts physiques subis réduits de 10\u{a0}%",
        ]
    );
}

#[tag(unit)]
#[test]
fn values_per_level() {
    assert_eq!(
        lines("Harlequin Crest", En),
        [
            "+2 to All Skills",
            "+2 to all Attributes",
            "+1.5 to Life Per Level",
            "+1.5 to Mana Per Level",
            "Physical Damage Received Reduced by 10%",
            "50% Better Chance of Getting Magic Items",
        ]
    );
    assert_eq!(
        lines("Harlequin Crest", Fr),
        [
            "+2 à toutes les compétences",
            "+2 à toutes les caractéristiques",
            "+1,5 aux points de vie par niveau",
            "+1,5 au Mana par niveau",
            "Dégâts physiques subis réduits de 10\u{a0}%",
            "50% de chances suppl. d’obtenir des objets magiques",
        ]
    );
}

#[tag(unit)]
#[test]
fn a_fixed_lightning_damage_and_a_fraction_per_level() {
    assert_eq!(
        lines("Highlord's Wrath", En),
        [
            "+1 to All Skills",
            "+20% Increased Attack Speed",
            "Adds 1-30 lightning damage",
            "+0.375% Deadly Strike Per Level",
            "Lightning Resist +35%",
            "Attacker Takes Lightning Damage of 15",
        ]
    );
    assert_eq!(
        lines("Highlord's Wrath", Fr),
        [
            "+1 à toutes les compétences",
            "+20% à la vitesse d’attaque",
            "Ajoute 1 à 30 pts de dégâts de Foudre",
            "+0,375% de chances de coup mortel par niveau",
            "Résistance à la Foudre\u{a0}: +35%",
            "L’adversaire subit des dégâts de Foudre de 15",
        ]
    );
}

#[tag(unit)]
#[test]
fn a_negative_range() {
    assert_eq!(
        lines("Flame Rift", En),
        [
            "Monster Fire Immunity is Sundered",
            "Fire Resist (-90 – -70)%",
        ]
    );
    assert_eq!(
        lines("Flame Rift", Fr),
        [
            "L’immunité au feu des monstres est brisée.",
            "Résistance au Feu\u{a0}: (-90 – -70)%",
        ]
    );
}

#[tag(unit)]
#[test]
fn a_cold_damage_whose_two_ends_are_rolled() {
    assert_eq!(
        lines("The Eye of Etlich", En),
        [
            "+1 to All Skills",
            "Adds (1-2)-(3-5) cold damage",
            "(3-7)% Life stolen per hit",
            "+(10-40) Defense vs. Missile",
            "+(1-5) to Light Radius",
        ]
    );
    assert_eq!(
        lines("The Eye of Etlich", Fr),
        [
            "+1 à toutes les compétences",
            "Ajoute (1-2) à (3-5) pts de dégâts de Froid",
            "(3-7)% de vie volée à chaque coup",
            "+(10-40) de défense contre les projectiles",
            "+(1-5) à la portée lumineuse",
        ]
    );
}

#[tag(unit)]
#[test]
fn a_set_item_whose_value_per_level_is_in_its_bounds() {
    assert_eq!(
        lines("Griswold's Valor", En),
        [
            "+(50-75)% Enhanced Defense",
            "All Resistances +5",
            "+0.25 Absorbs Cold Damage Per Level",
            "(20-30)% Better Chance of Getting Magic Items",
            "Requirements -40%",
        ]
    );
    assert_eq!(
        lines("Griswold's Valor", Fr),
        [
            "Défense augmentée de +(50-75)%",
            "+5 à toutes les résistances",
            "+0,25 absorbe les dégâts de Froid par niveau",
            "(20-30)% de chances suppl. d’obtenir des objets magiques",
            "Conditions requises\u{a0}: -40%",
        ]
    );
}

/// What a sweep of the rows of a kind of game counts.
#[derive(Debug, Default, PartialEq, Eq)]
struct Count {
    items: usize,
    lines: usize,
    /// Lines with a range.
    ranged: usize,
    /// Lines that write two ranges.
    two_ranges: usize,
    no_text: usize,
    other_function: usize,
    unknown_code: usize,
    unknown_value: usize,
}

fn count(kind: GameKind) -> Count {
    let ItemDescriber {
        codec, properties, ..
    } = ItemDescriber::game(kind);
    let mut count = Count::default();
    for (name, row) in rows(kind) {
        let [english, french] = [En, Fr].map(|language| describe(kind, row, language));
        // the language changes the words only
        assert_eq!(english.without_line, french.without_line, "{name}");
        let ranges = |description: &RowsDescription| -> Vec<Option<(i64, i64)>> {
            description.lines.iter().map(|line| line.range).collect()
        };
        assert_eq!(ranges(&english), ranges(&french), "{name}");
        count.items += 1;
        for line in &english.lines {
            assert!(!line.text.is_empty(), "{name}");
            count.lines += 1;
            let written = line.text.matches('(').count();
            count.ranged += usize::from(line.range.is_some());
            count.two_ranges += usize::from(line.text.contains(")-("));
            if let Some((min, max)) = line.range {
                assert!(min < max && written > 0, "{name}: {}", line.text);
            }
        }
        for &(index, reason) in &english.without_line {
            let property = &row[index];
            match reason {
                WithoutLine::NoText => count.no_text += 1,
                WithoutLine::OtherFunction => count.other_function += 1,
                WithoutLine::UnknownCode => count.unknown_code += 1,
                WithoutLine::UnknownValue => count.unknown_value += 1,
            }
            // only the skills cast at the level 0
            if reason == WithoutLine::UnknownValue {
                assert!(property.code.ends_with("-skill"), "{name}: {property:?}");
                assert_eq!(property.max, 0, "{name}: {property:?}");
            }
        }
        for property in row {
            // both ends of a range give the same stats, on the same layers
            let highest = Property {
                value: property.max,
                ..property.clone()
            };
            let keys = |property| {
                let stats = properties.stats(codec, property).into_iter();
                stats.map(|stat| (stat.id, stat.layer)).collect::<Vec<_>>()
            };
            assert_eq!(keys(property), keys(&highest), "{name}: {property:?}");
        }
    }
    count
}

#[tag(unit)]
#[test]
fn every_unique_and_set_item_is_described() {
    assert_eq!(
        count(GameKind::Expansion),
        Count {
            items: 561,
            lines: 2790,
            ranged: 673,
            two_ranges: 3,
            no_text: 42,
            other_function: 92,
            unknown_code: 4,
            unknown_value: 7,
        }
    );
    assert_eq!(
        count(GameKind::Warlock),
        Count {
            items: 573,
            lines: 3002,
            ranged: 793,
            two_ranges: 3,
            no_text: 42,
            other_function: 94,
            unknown_code: 44,
            unknown_value: 7,
        }
    );
}

#[tag(unit)]
#[test]
fn the_properties_without_text_are_the_durability_the_length_of_the_cold_and_the_visual_ones() {
    let mut codes = BTreeSet::new();
    for kind in GameKind::ALL {
        for (_, row) in rows(kind) {
            let silent = describe(kind, row, En).without_line.into_iter();
            codes.extend(
                silent
                    .filter(|&(_, reason)| reason == WithoutLine::NoText)
                    .map(|(index, _)| row[index].code.as_str()),
            );
        }
    }
    assert_eq!(codes, BTreeSet::from(["bloody", "cold-len", "dur"]));
}

#[tag(unit)]
#[test]
fn every_own_bonus_of_a_set_item_is_described() {
    for (kind, expected) in [(GameKind::Expansion, 154), (GameKind::Warlock, 174)] {
        let mut bonuses = 0;
        for set_item in ItemDescriber::game(kind).uniques_and_sets.set_items() {
            for (_, bonus) in &set_item.own_bonuses {
                bonuses += 1;
                for language in Language::ALL {
                    let description = describe(kind, std::slice::from_ref(bonus), language);
                    assert_eq!(description.without_line, [], "{bonus:?}");
                    assert_eq!(description.lines.len(), 1, "{bonus:?}");
                }
            }
        }
        assert_eq!(bonuses, expected, "{kind:?}");
    }
}
