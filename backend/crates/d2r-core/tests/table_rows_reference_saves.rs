//! The description of the rows of `uniqueitems.txt` and `setitems.txt` (`describe_rows`), compared
//! with the one of the items of the reference saves (`backend/testdata/saves/`) made from these
//! rows: with the values of the item in place of its ranges, both give the same lines. The whole
//! reference description of these items (`describe_reference`) is compared in the same way.

use std::collections::BTreeMap;
use std::path::Path;

use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::describe::table_rows::WithoutLine;
use d2r_core::game_mode::GameMode;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::item_stat::ItemStat;
use d2r_game_data::language::Language;
use d2r_game_data::properties::Property;
use d2r_game_data::properties::ranges::Carrier;
use d2r_game_data::skills_and_classes::SkillsAndClasses;
use d2r_game_data::uniques_and_sets::UniquesAndSets;
use d2r_save::character::read_d2s;
use d2r_save::item::{Item, QualityData};
use d2r_save::stash::read_d2i;
use d2r_test_tag::tag;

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

#[tag(integration)]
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
    assert_eq!(comparisons[&Comparison::LeftOut].len(), 47);
    assert_eq!(comparisons[&Comparison::Same].len(), 230);
}

/// The tables of uniques and of set items that hold one row only, the one of `item`, with
/// `properties` for its properties, and the key of this row.
fn table_of_one(
    describer: ItemDescriber,
    kind: GameKind,
    item: &Item,
    properties: &[Property],
) -> (UniquesAndSets, String) {
    let mut header = "index\t*ID\tcode\titem".to_owned();
    let (key, id) = match item.quality {
        QualityData::Unique { row } => (format!("unique:{row}"), row),
        QualityData::Set { row } => (format!("set:{row}"), row),
        _ => unreachable!("an item without row"),
    };
    assert!(describer.codec.item(&item.code).is_some());
    let mut values = format!("One\t{id}\t{0}\t{0}", item.code);
    for (number, property) in (1..).zip(properties) {
        header += &format!("\tprop{number}\tpar{number}\tmin{number}\tmax{number}");
        let Property {
            code,
            param,
            value,
            max,
        } = property;
        values += &format!("\t{code}\t{param}\t{value}\t{max}");
    }
    let table = format!("{header}\n{values}\n");
    let (uniques, set_items) = match item.quality {
        QualityData::Unique { .. } => (table.as_str(), ""),
        _ => ("", table.as_str()),
    };
    let skills = SkillsAndClasses::game(kind);
    let tables = UniquesAndSets::parse(uniques, set_items, "", skills);
    (tables, key)
}

/// `stats`, the charges of a skill all there, as on a new item.
fn with_every_charge(stats: &[ItemStat]) -> Vec<ItemStat> {
    // itemstatcost.txt: item_charged_skill
    let full = |stat: &ItemStat| match stat.id {
        204 => ItemStat {
            value: (stat.value >> 8 << 8) + (stat.value >> 8),
            ..stat.clone()
        },
        _ => stat.clone(),
    };
    stats.iter().map(full).collect()
}

/// How the reference description of a saved item compares with the item: its row, in the tables of
/// the kind of game `kind`, with the values of the item in place of its ranges.
fn compare_reference(kind: GameKind, item: &Item) -> Comparison {
    let describer = ItemDescriber::game(kind);
    let (_, properties) = row(kind, item).expect("a row");
    let own: Option<Vec<Property>> = properties
        .iter()
        .map(|property| at_the_value_of(describer, property, item))
        .collect();
    let (tables, key) = table_of_one(describer, kind, item, &own.expect("its values"));
    let of_one = ItemDescriber {
        uniques_and_sets: &tables,
        ..describer
    };
    // itemstatcost.txt, item_addclassskills: the class the game picked for a Hellfire Torch
    let random = properties.iter().any(|row| row.code == "randclassskill");
    let class = item.stats.iter().find(|stat| random && stat.id == 83);
    let stats = with_every_charge(&item.stats);
    let mut comparison = Comparison::Same;
    for language in Language::ALL {
        let reference = of_one.describe_reference(&key, language).expect("its row");
        let picked =
            class.map(|class| describer.describe_stats(std::slice::from_ref(class), 50, language));
        let of_the_item = describer.describe_stats(&stats, 50, language);
        let of_the_item = of_the_item.into_iter().map(|line| match &picked {
            Some(picked) if picked[0] == line => describer.random_class_skills_text(3, language),
            _ => without_level(line),
        });
        let of_the_row = reference.properties.into_iter().map(|line| line.text);
        if !of_the_row.map(without_level).eq(of_the_item) {
            comparison = if reference.undescribed > 0 {
                Comparison::LeftOut
            } else {
                Comparison::Different
            };
        }
    }
    comparison
}

#[tag(integration)]
#[test]
fn the_items_left_out_by_the_rows_have_the_lines_of_their_reference_description() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/saves");
    let mut comparisons: BTreeMap<Comparison, Vec<String>> = BTreeMap::new();
    for entry in std::fs::read_dir(folder).expect("the reference saves") {
        let (kind, items) = saved_items(&entry.expect("a reference save").path());
        for item in items {
            let Some((name, properties)) = row(kind, &item) else {
                continue;
            };
            if compare(ItemDescriber::game(kind), &item, properties) != Comparison::LeftOut {
                continue;
            }
            let mut comparison = compare_reference(kind, &item);
            if comparison == Comparison::Different
                && compare_reference(GameKind::Expansion, &item) == Comparison::Same
            {
                comparison = Comparison::SameAsExpansion;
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
    // made before the row changed
    assert_eq!(comparisons[&Comparison::SameAsExpansion], ["Ethereal Edge"]);
    // a skill cast without level, or codes that the tables do not explain
    assert_eq!(
        comparisons[&Comparison::LeftOut],
        [
            "Boneslayer Blade",
            "Crafted Bone Break",
            "Crafted Flame Rift",
            "Stormrider",
        ]
    );
    assert_eq!(comparisons[&Comparison::Same].len(), 42);
    assert_eq!(comparisons.len(), 3);
}

#[tag(integration)]
#[test]
fn an_item_always_ethereal_has_the_requirements_of_its_copy() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/saves");
    let mut compared = Vec::new();
    for entry in std::fs::read_dir(folder).expect("the reference saves") {
        let (kind, items) = saved_items(&entry.expect("a reference save").path());
        let describer = ItemDescriber::game(kind);
        for item in items {
            let QualityData::Unique { row } = item.quality else {
                continue;
            };
            let key = format!("unique:{row}");
            let reference = describer.describe_reference(&key, Language::En);
            let reference = reference.expect("its row");
            if !reference.ethereal {
                continue;
            }
            let owned = describer.describe_item(&item, 50, Language::En);
            assert!(owned.ethereal);
            let base = reference.base;
            assert_eq!(
                (base.strength_req, base.dexterity_req),
                (owned.strength_req, owned.dexterity_req)
            );
            // the copy holds the durability of its base. The description gives none for Ethereal
            // Edge, which is indestructible, and 9 for Wraithflight: to check in the game
            let of_the_base = describer.reference_base(&key, Language::En);
            let of_the_base = of_the_base.expect("its row").max_durability;
            assert_eq!(
                of_the_base.map(i64::from),
                owned.max_durability.map(i64::from)
            );
            compared.push((base.name, base.max_durability));
        }
    }
    assert_eq!(
        compared,
        [
            ("Ethereal Edge".to_owned(), None),
            ("Wraith Flight".to_owned(), Some(9)),
        ]
    );
}

#[tag(integration)]
#[test]
fn the_own_bonuses_of_a_set_item_are_the_lists_its_copy_saves() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/saves");
    let mut lists = 0;
    let mut as_the_expansion = Vec::new();
    for entry in std::fs::read_dir(folder).expect("the reference saves") {
        let (kind, items) = saved_items(&entry.expect("a reference save").path());
        for item in items {
            let QualityData::Set { row } = item.quality else {
                continue;
            };
            let own = |kind| -> Vec<Vec<String>> {
                let describer = ItemDescriber::game(kind);
                let reference = describer.describe_reference(&format!("set:{row}"), Language::En);
                let bonuses = reference.expect("its row").set_bonuses.into_iter();
                bonuses
                    .filter(|bonus| bonus.own)
                    .map(|bonus| bonus.lines.into_iter().map(without_level).collect())
                    .collect()
            };
            let saved: Vec<Vec<String>> = item
                .set_bonus_stats
                .iter()
                .map(|list| ItemDescriber::game(kind).describe_stats(list, 50, Language::En))
                .map(|lines| lines.into_iter().map(without_level).collect())
                .collect();
            if own(kind) != saved {
                // made before the row changed
                assert_eq!(own(GameKind::Expansion), saved, "set:{row}");
                as_the_expansion.push(row);
            }
            lists += saved.len();
        }
    }
    as_the_expansion.sort_unstable();
    assert_eq!((lists, as_the_expansion), (64, vec![14, 51]));
}
