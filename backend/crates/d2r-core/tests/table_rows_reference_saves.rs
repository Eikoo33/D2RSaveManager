//! The description of the rows of `uniqueitems.txt` and `setitems.txt` (`describe_rows`), compared
//! with the one of the items of the reference saves (`backend/testdata/saves/`) made from these
//! rows: with the values of the item in place of its ranges, both give the same lines.

use std::collections::BTreeMap;
use std::path::Path;

use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::describe::table_rows::WithoutLine;
use d2r_core::game_mode::{GameKind, GameMode};
use d2r_core::language::Language;
use d2r_core::properties::Property;
use d2r_core::properties::ranges::Carrier;
use d2r_save::character::read_d2s;
use d2r_save::item::{Item, QualityData};
use d2r_save::stash::read_d2i;

/// The kind of game of the save `file` and the items in it, those of a character, of its
/// mercenary, of its corpse and of its golem, or those of every tab of a shared stash.
fn saved_items(file: &Path) -> (GameKind, Vec<Item>) {
    let bytes = std::fs::read(file).expect("a reference save");
    let name = file.file_name().unwrap().to_str().unwrap();
    if name.ends_with(".d2i") {
        let mode = GameMode::of_shared_stash(name);
        let items = read_d2i(&bytes).into_iter().flat_map(|tab| tab.items);
        return (mode.game_kind, items.collect());
    }
    let character = read_d2s(&bytes).expect("a readable reference character");
    let items = [
        character.items,
        character.merc_items,
        character.corpse_items,
        character.golem_items,
    ];
    (GameKind::describing(character.game_version), items.concat())
}

/// `property` with the value `item` holds in place of its range, a fixed one or a range of sockets
/// kept as it is; `None` when the item holds no value for it.
fn at_the_value_of(describer: ItemDescriber, property: &Property, item: &Item) -> Option<Property> {
    let roll = describer.properties.roll(describer.codec, property);
    let Some(Carrier::Stats { ids, layer }) = roll.map(|roll| roll.carrier) else {
        return Some(property.clone());
    };
    let held = item
        .stats
        .iter()
        .find(|stat| ids.contains(&stat.id) && stat.layer == layer)?;
    Some(Property {
        value: held.value,
        max: held.value,
        ..property.clone()
    })
}

/// `text`, a value per character level apart: the card of an item computes it, the description of
/// a row gives its rule.
fn without_level(text: String) -> String {
    let endings = [
        "(Based on Character Level)",
        "(Selon niv. du perso.)",
        "Per Level",
        "par niveau",
    ];
    if endings.iter().any(|ending| text.ends_with(ending)) {
        "a value per level".to_owned()
    } else {
        text
    }
}

/// The key of the name and the properties of the row of `item`, a unique item or a set item, in
/// the tables of the kind of game `kind`.
fn row(kind: GameKind, item: &Item) -> Option<(&'static String, &'static [Property])> {
    let tables = ItemDescriber::game(kind).uniques_and_sets;
    match item.quality {
        QualityData::Unique { row } => tables
            .unique(row)
            .map(|unique| (&unique.name_key, unique.properties.as_slice())),
        QualityData::Set { row } => tables
            .set_item(row)
            .map(|set_item| (&set_item.name_key, set_item.properties.as_slice())),
        _ => None,
    }
}

/// How the lines of a saved item compare with those of its row.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Comparison {
    /// The same lines, in the same order, in every language.
    Same,
    /// Other lines, which are those of its row in the Expansion.
    SameAsExpansion,
    /// Other lines.
    Different,
    /// The item misses a value that its row rolls.
    MissingRoll,
    /// The row has properties that `describe_rows` leaves out and that the item shows.
    LeftOut,
}

fn compare(describer: ItemDescriber, item: &Item, properties: &[Property]) -> Comparison {
    let own: Option<Vec<Property>> = properties
        .iter()
        .map(|property| at_the_value_of(describer, property, item))
        .collect();
    let Some(own) = own else {
        return Comparison::MissingRoll;
    };
    let rows: Vec<(usize, &Property)> = own.iter().enumerate().collect();
    let mut comparison = Comparison::Same;
    for language in Language::ALL {
        let row = describer.describe_rows(&rows, language);
        // the sockets and the ethereal state are no stat of the item
        let shown = |&(row, reason): &(usize, WithoutLine)| {
            reason != WithoutLine::NoText && !["sock", "ethereal"].contains(&own[row].code.as_str())
        };
        if row.without_line.iter().any(shown) {
            return Comparison::LeftOut;
        }
        let of_the_row = row.lines.into_iter().map(|line| without_level(line.text));
        let of_the_item = describer.describe_stats(&item.stats, 50, language);
        if !of_the_row.eq(of_the_item.into_iter().map(without_level)) {
            comparison = Comparison::Different;
        }
    }
    comparison
}

#[test]
fn the_items_of_the_reference_saves_have_the_lines_of_their_rows() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/saves");
    let mut comparisons: BTreeMap<Comparison, Vec<String>> = BTreeMap::new();
    for entry in std::fs::read_dir(folder).expect("the reference saves") {
        let (kind, items) = saved_items(&entry.expect("a reference save").path());
        let describer = ItemDescriber::game(kind);
        for item in items {
            let Some((name, properties)) = row(kind, &item) else {
                continue;
            };
            // the stats of the item alone: neither its set bonuses nor what its sockets add
            let mut comparison = compare(describer, &item, properties);
            if comparison == Comparison::Different {
                let expansion = GameKind::Expansion;
                let (_, properties) = row(expansion, &item).expect("a row of the Expansion");
                if compare(ItemDescriber::game(expansion), &item, properties) == Comparison::Same {
                    comparison = Comparison::SameAsExpansion;
                }
            }
            comparisons
                .entry(comparison)
                .or_default()
                .push(name.clone());
        }
    }
    for names in comparisons.values_mut() {
        names.sort();
    }
    // every other item is the one of the row of the Expansion: it was made before the row changed
    assert_eq!(
        comparisons[&Comparison::SameAsExpansion],
        [
            "Coldkill",
            "Dimoaks Hew",
            "Gravenspine",
            "Isenhart's Lightbrand",
            "Lavagout",
            "Manald Heal",
            "Manald Heal",
            "Manald Heal",
            "Manald Heal",
        ]
    );
    assert!(!comparisons.contains_key(&Comparison::Different));
    assert_eq!(comparisons[&Comparison::MissingRoll], ["The Atlantian"]);
    assert_eq!(comparisons[&Comparison::LeftOut].len(), 39);
    assert_eq!(comparisons[&Comparison::Same].len(), 177);
}
