//! The base part of the reference description (`d2r_core::describe::reference_base`) of every
//! unique and set item of the catalogue, and its agreement with the description of the items of
//! the reference saves.

use std::path::{Path, PathBuf};

use d2r_core::collection_catalogue::Catalogue;
use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::describe::reference_base::ReferenceBase;
use d2r_core::game_mode::GameMode;
use d2r_game_data::codec_tables::{Category, ethereal_value};
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language::{self, En};
use d2r_game_data::properties::Property;
use d2r_save::character::read_d2s;
use d2r_save::item::Item;
use d2r_save::stash::read_d2i;
use d2r_test_tag::tag;

// itemstatcost.txt
const ITEM_ARMOR_PERCENT: i32 = 16;
const ITEM_REQ_PERCENT: i32 = 91;
const ITEM_LEVELREQ: i32 = 92;

/// The base parts of the uniques and set items of the catalogue of `kind`.
fn base_parts(kind: GameKind, language: Language) -> Vec<ReferenceBase> {
    let describer = ItemDescriber::game(kind);
    Catalogue::game(kind)
        .entries()
        .iter()
        .filter(|entry| entry.key.starts_with("unique:") || entry.key.starts_with("set:"))
        .map(|entry| {
            describer
                .reference_base(&entry.key, language)
                .unwrap_or_else(|error| panic!("{kind:?}: {error}"))
        })
        .collect()
}

/// How many of `bases` answer `condition`.
fn count(bases: &[ReferenceBase], condition: impl Fn(&ReferenceBase) -> bool) -> usize {
    bases.iter().filter(|base| condition(base)).count()
}

#[tag(unit)]
#[test]
fn every_unique_and_set_item_of_the_catalogue_has_a_base_part() {
    for (kind, language, counts) in [
        (
            GameKind::Expansion,
            En,
            [512, 127, 227, 236, 133, 119, 16, 10, 34, 461],
        ),
        (
            GameKind::Warlock,
            Language::Fr,
            [544, 135, 241, 239, 136, 120, 17, 10, 39, 478],
        ),
    ] {
        let bases = base_parts(kind, language);
        assert_eq!(
            [
                bases.len(),
                count(&bases, |base| base.set_key.is_some()),
                count(&bases, |base| base.defense.is_some()),
                count(&bases, |base| base.one_hand_damage.is_some()
                    || base.two_hand_damage.is_some()),
                count(&bases, |base| base.one_hand_damage.is_some()),
                count(&bases, |base| base.two_hand_damage.is_some()),
                count(&bases, |base| base.one_hand_damage.is_some()
                    && base.two_hand_damage.is_some()),
                count(&bases, |base| base.throw_damage.is_some()),
                count(&bases, |base| base.required_class.is_some()),
                count(&bases, |base| base.max_durability.is_some()),
            ],
            counts,
            "{kind:?}: entries, set items, with a defense, with a damage in hand, in one hand, in \
             both hands, in both ways, when thrown, with a class, with a durability"
        );
        for base in bases {
            let key = &base.key;
            assert!(base.level_req.is_some(), "{key}: a level");
            assert_eq!(
                base.one_hand_damage.is_some() || base.two_hand_damage.is_some(),
                base.category == Category::Weapon,
                "{key}: a damage for the weapons only"
            );
        }
    }
}

#[tag(unit)]
#[test]
fn no_unique_nor_set_item_has_a_requirement_percent_in_a_range_nor_a_required_level_property() {
    for kind in GameKind::ALL {
        let describer = ItemDescriber::game(kind);
        let gives = |property: &Property, id| {
            describer
                .properties
                .stats(describer.codec, property)
                .iter()
                .any(|stat| stat.id == id)
        };
        let uniques = describer.uniques_and_sets.uniques();
        let set_items = describer.uniques_and_sets.set_items();
        let properties: Vec<&Property> = uniques
            .iter()
            .flat_map(|unique| &unique.properties)
            .chain(set_items.iter().flat_map(|item| &item.properties))
            .collect();
        assert!(
            properties
                .iter()
                .any(|property| gives(property, ITEM_REQ_PERCENT))
        );
        for property in properties {
            assert!(
                !gives(property, ITEM_REQ_PERCENT) || property.value == property.max,
                "{kind:?} {property:?}"
            );
            assert!(!gives(property, ITEM_LEVELREQ), "{kind:?} {property:?}");
        }
    }
}

/// The reference saves of `backend/testdata/saves/`.
fn reference_saves() -> Vec<PathBuf> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/saves");
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder)
        .expect("reference saves")
        .map(|entry| entry.expect("a reference save").path())
        .collect();
    files.sort();
    files
}

/// The kind of game of the save `file` and its items, those in the sockets of another one
/// included: of a character, its own, those of its mercenary, of its corpse and of its golem;
/// of a shared stash, those of every tab.
fn items_of(file: &Path) -> (GameKind, Vec<Item>) {
    let bytes = std::fs::read(file).expect("a reference save");
    let name = file.file_name().and_then(|name| name.to_str());
    let name = name.expect("a file name");
    let (kind, items) = if name.ends_with(".d2s") {
        let character = read_d2s(&bytes).expect("a readable reference character");
        (
            GameKind::describing(character.game_version),
            [
                character.items,
                character.merc_items,
                character.corpse_items,
                character.golem_items,
            ]
            .concat(),
        )
    } else {
        let tabs = read_d2i(&bytes);
        (
            GameMode::of_shared_stash(name).game_kind,
            tabs.into_iter().flat_map(|tab| tab.items).collect(),
        )
    };
    let socketed: Vec<Item> = items
        .iter()
        .flat_map(|item| item.socketed.clone())
        .collect();
    (kind, [items, socketed].concat())
}

#[tag(integration)]
#[test]
fn the_base_part_of_an_owned_item_agrees_with_its_description() {
    let mut compared = (0, 0);
    let mut upgraded = Vec::new();
    for file in reference_saves() {
        let (kind, items) = items_of(&file);
        let describer = ItemDescriber::game(kind);
        for item in items {
            // an ethereal item requires 10 points less and has half its durability
            if item.flags.is_ethereal() {
                continue;
            }
            // what its sockets hold changes its requirements
            let item = Item {
                socketed: Vec::new(),
                ..item
            };
            let owned = describer.describe_item(&item, 99, En);
            let key = match (owned.unique_id, owned.set_item_id) {
                (Some(id), _) => format!("unique:{id}"),
                (_, Some(id)) => format!("set:{id}"),
                _ => continue,
            };
            let context = format!("{} {key} {}", file.display(), owned.name);
            let base = describer.reference_base(&key, En).expect("its row");
            // the cube upgraded the base of the item: it is no longer the one of its row
            if base.code != owned.code {
                upgraded.push((owned.name, base.code, owned.code));
                continue;
            }
            if owned.unique_id.is_some() {
                compared.0 += 1;
            } else {
                compared.1 += 1;
            }
            assert_eq!(
                (
                    &base.name,
                    &base.base_name,
                    &base.code,
                    base.category,
                    base.category_label,
                    (base.quality, base.quality_label),
                    base.tier,
                    (base.unique_id, base.set_item_id, &base.set_key),
                    (base.inv_width, base.inv_height),
                    &base.required_class,
                    base.level_req,
                ),
                (
                    &owned.name,
                    &owned.base_name,
                    &owned.code,
                    owned.category,
                    owned.category_label,
                    (owned.quality, owned.quality_label),
                    owned.tier,
                    (owned.unique_id, owned.set_item_id, &owned.set_key),
                    (owned.inv_width, owned.inv_height),
                    &owned.required_class,
                    owned.level_req,
                ),
                "{context}"
            );
            assert_eq!(
                base.max_durability.map(i64::from),
                owned.max_durability.filter(|&max| max > 0).map(i64::from),
                "{context}: durability"
            );
            // the item saves one value of the range, or the highest value + 1, as those with an
            // enhanced defense
            assert_eq!(base.defense.is_some(), owned.defense.is_some(), "{context}");
            for (range, defense) in base.defense.iter().zip(owned.defense) {
                let range = i64::from(range.min)..=i64::from(range.max) + 1;
                assert!(range.contains(&i64::from(defense)), "{context}: {defense}");
            }
            let attributes = (base.strength_req, base.dexterity_req);
            let owned_attributes = (owned.strength_req, owned.dexterity_req);
            if key == "unique:161" {
                // this Atlantean was made before its row got its -20%: 127 and 88 in its save
                assert_eq!(owned_attributes, (Some(127), Some(88)), "{context}");
                assert_eq!(attributes, (Some(102), Some(71)), "{context}");
            } else {
                assert_eq!(attributes, owned_attributes, "{context}");
            }
        }
    }
    assert_eq!(
        upgraded,
        [("Goldwrap", "tbl", "utc")].map(|(name, row, owned)| (
            name.to_owned(),
            row.to_owned(),
            owned.to_owned()
        ))
    );
    assert_eq!(compared, (213, 62), "uniques and set items compared");
}

#[tag(integration)]
#[test]
fn the_defense_of_the_owned_ethereal_armours_is_half_more_than_that_of_their_base() {
    let mut exact = Vec::new();
    let mut in_range = 0;
    for file in reference_saves() {
        let (kind, items) = items_of(&file);
        let describer = ItemDescriber::game(kind);
        for item in items.iter().filter(|item| item.flags.is_ethereal()) {
            let base = describer.codec.item(&item.code).expect("its base");
            let (Some((min, max)), Some(saved)) = (base.defense, item.defense) else {
                continue;
            };
            let saved = u32::try_from(saved).expect("a defense");
            if item.stats.iter().any(|stat| stat.id == ITEM_ARMOR_PERCENT) {
                // an enhanced defense: the highest value of the base, plus 1
                assert_eq!(saved, ethereal_value(max + 1), "{}", item.code);
                exact.push((item.code.clone(), saved));
            } else {
                let range = ethereal_value(min)..=ethereal_value(max);
                assert!(range.contains(&saved), "{}: {saved}", item.code);
                in_range += 1;
            }
        }
    }
    exact.sort();
    // the Heavy Gloves (`vgl`, 5 to 6) hold 10: 10.5 rounded down
    let expected = [
        ("tbt", 18),
        ("uvb", 99),
        ("vgl", 10),
        ("xrn", 171),
        ("xrs", 304),
    ];
    assert_eq!(
        exact,
        expected.map(|(code, defense)| (code.to_owned(), defense))
    );
    assert_eq!(in_range, 6);
}
