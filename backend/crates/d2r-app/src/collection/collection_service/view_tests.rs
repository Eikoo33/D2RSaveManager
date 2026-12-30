//! The Collection tab: the view of the collection of the mode shown.

use std::collections::{BTreeMap, HashMap};
use std::num::NonZeroU16;
use std::sync::Mutex;

use d2r_core::game_mode::GameMode;
use d2r_core::scan_labels::Location;
use d2r_game_data::codec_tables::Category;
use d2r_game_data::language::Language;
use d2r_test_tag::tag;

use super::tests::{
    EXPANSION, NOW, WARLOCK, clock, described, held, reference_saves, reference_snapshot, runeword,
    set_item, snapshot, socketed,
};
use super::{CollectionService, KnownCollections};
use crate::collection::collection_dto::{
    CollectionCopy, CollectionEntry, CollectionGroup, CollectionState, CollectionView, EntryFind,
    EntryPicture, EntryState, FindOrigin, OriginLabels, ProgressPoint, RecentFind,
};
use crate::collection::mode_collection::{Collection, Find, Origin};
use crate::scan::MiscItems;
use crate::scan::items_dto::OwnerKind;
use crate::scan::search_index::IndexedItem;
use crate::scan::sets_and_uniques_dto::SetOwner;
use crate::scan::snapshot::Snapshot;
use crate::testing::clock::FakeClock;
use crate::testing::collection_store::FakeCollectionStore;
use crate::testing::dated_collection_store::FakeDatedCollectionStore;
use crate::time::timestamp::Timestamp;

/// 2026-01-01T00:00:00Z.
const NEW_YEAR: i64 = 1_767_225_600_000;
/// Milliseconds in an hour.
const HOUR: i64 = 3_600_000;

/// The view of the collection of the mode of `snapshot` kept by `store`, on `clock`.
fn view_with(
    store: &FakeCollectionStore,
    clock: &FakeClock,
    snapshot: &Snapshot,
) -> CollectionView {
    CollectionService {
        store,
        dated: &FakeDatedCollectionStore::default(),
        clock,
        known: &Mutex::default(),
        dated_collections: true,
    }
    .view(snapshot)
}

/// The view of the collection of the mode of `snapshot` kept by `store`.
fn view(store: &FakeCollectionStore, snapshot: &Snapshot) -> CollectionView {
    view_with(store, &clock(), snapshot)
}

/// A store holding, for `mode`, the collection started at [`NOW`] with `finds`.
fn holding(mode: GameMode, finds: &[(&str, Find)]) -> FakeCollectionStore {
    let finds: BTreeMap<String, Find> = finds
        .iter()
        .map(|(key, find)| ((*key).to_owned(), *find))
        .collect();
    FakeCollectionStore::default().with_collection(
        mode,
        Collection::restore(Timestamp::from_millis(NOW), finds, None),
    )
}

/// A find of a scan at `millis`, seen.
fn scanned(millis: i64) -> Find {
    Find {
        found_at: Timestamp::from_millis(millis),
        origin: Origin::Scan,
        novelty: false,
    }
}

/// The key, found count and total of each group of `groups`, at every depth, depth first.
fn counts(groups: &[CollectionGroup]) -> Vec<(String, usize, usize)> {
    groups
        .iter()
        .flat_map(|group| {
            std::iter::once((group.key.clone(), group.found, group.total))
                .chain(counts(&group.groups))
        })
        .collect()
}

/// The entry of key `key` in `view`.
fn entry<'a>(view: &'a CollectionView, key: &str) -> &'a CollectionEntry {
    fn search<'a>(groups: &'a [CollectionGroup], key: &str) -> Option<&'a CollectionEntry> {
        groups.iter().find_map(|group| {
            group
                .entries
                .iter()
                .find(|entry| entry.key == key)
                .or_else(|| search(&group.groups, key))
        })
    }
    search(&view.categories, key).expect("an entry of the view")
}

/// Keys and labels of `groups`.
fn labels(groups: &[CollectionGroup]) -> Vec<(&str, &str)> {
    groups
        .iter()
        .map(|group| (group.key.as_str(), group.label.as_str()))
        .collect()
}

/// Keys of the entries of `group`.
fn keys(group: &CollectionGroup) -> Vec<&str> {
    group
        .entries
        .iter()
        .map(|entry| entry.key.as_str())
        .collect()
}

/// Key of each type of `family`, with the key and the total of each of its tiers; a type
/// holding entries directly holds no tier.
fn tiers(family: &CollectionGroup) -> Vec<(&str, Vec<(&str, usize)>)> {
    family
        .groups
        .iter()
        .map(|kind| {
            assert!(kind.entries.is_empty(), "{}", kind.key);
            let tiers = kind
                .groups
                .iter()
                .map(|tier| {
                    assert!(tier.groups.is_empty());
                    (tier.key.as_str(), tier.total)
                })
                .collect();
            (kind.key.as_str(), tiers)
        })
        .collect()
}

fn english_origins() -> OriginLabels {
    OriginLabels {
        chronicle: "Chronicle",
        scan: "Scan",
        found_before: "Found before",
    }
}

#[tag(unit)]
#[test]
fn a_collection_not_started_gives_the_totals_of_its_catalogue_alone() {
    let store = FakeCollectionStore::default();
    let mut shown = view(&store, &snapshot(WARLOCK, Vec::new(), Vec::new()));
    let categories = std::mem::take(&mut shown.categories);
    assert_eq!(
        shown,
        CollectionView {
            game_mode: WARLOCK,
            state: CollectionState::NotStarted,
            started_at: None,
            found: 0,
            total: 676,
            novelties: 0,
            origin_labels: english_origins(),
            categories: Vec::new(),
            last_finds: Vec::new(),
            progress: Vec::new(),
        }
    );
    let totals = |categories: &[CollectionGroup]| -> Vec<(String, String, usize)> {
        categories
            .iter()
            .map(|category| {
                assert_eq!((category.found, category.groups.len()), (0, 0));
                assert!(category.entries.is_empty());
                (category.key.clone(), category.label.clone(), category.total)
            })
            .collect()
    };
    let expected = |uniques, sets, runewords| {
        [
            ("uniques", "Uniques", uniques),
            ("setItems", "Set items", sets),
            ("runes", "Runes", 33),
            ("runewords", "Runewords", runewords),
        ]
        .map(|(key, label, total)| (key.to_owned(), label.to_owned(), total))
    };
    assert_eq!(totals(&categories), expected(409, 135, 99));
    let expansion = view(&store, &snapshot(EXPANSION, Vec::new(), Vec::new()));
    assert_eq!(
        (expansion.game_mode, expansion.total),
        (EXPANSION, 385 + 127 + 33 + 94)
    );
    assert_eq!(totals(&expansion.categories), expected(385, 127, 94));
    assert_eq!(store.writes(), 0);
}

#[tag(unit)]
#[test]
fn an_unreadable_collection_is_a_state_of_its_own_with_nothing_else() {
    let store = FakeCollectionStore::default().unreadable(WARLOCK, "bad json");
    assert_eq!(
        view(&store, &snapshot(WARLOCK, Vec::new(), Vec::new())),
        CollectionView {
            game_mode: WARLOCK,
            state: CollectionState::Unreadable,
            started_at: None,
            found: 0,
            total: 0,
            novelties: 0,
            origin_labels: english_origins(),
            categories: Vec::new(),
            last_finds: Vec::new(),
            progress: Vec::new(),
        }
    );
    assert_eq!(store.writes(), 0);
}

#[tag(unit)]
#[test]
fn the_wall_has_four_categories_and_the_uniques_three_families_split_by_type_then_tier() {
    let shown = view(
        &holding(WARLOCK, &[]),
        &snapshot(WARLOCK, Vec::new(), Vec::new()),
    );
    assert_eq!(
        (shown.state, shown.started_at, shown.found, shown.total),
        (
            CollectionState::Started,
            Some(Timestamp::from_millis(NOW)),
            0,
            676
        )
    );
    assert_eq!(
        labels(&shown.categories),
        [
            ("uniques", "Uniques"),
            ("setItems", "Set items"),
            ("runes", "Runes"),
            ("runewords", "Runewords"),
        ]
    );
    let uniques = &shown.categories[0];
    assert!(uniques.entries.is_empty());
    assert_eq!(
        labels(&uniques.groups),
        [
            ("weapons", "Weapons"),
            ("armour", "Armor"),
            ("jewelleryAndCharms", "Jewelry and charms"),
        ]
    );
    // the weapons by the category of their item type in the interface of the game, the armour
    // by the category of their base, each split by tier
    let weapons = &uniques.groups[0];
    assert!(weapons.entries.is_empty());
    assert_eq!(
        labels(&weapons.groups),
        [
            ("axes", "Axes"),
            ("wands", "Wands"),
            ("maces", "Maces"),
            ("scept", "Scepters"),
            ("sword", "Swords"),
            ("daggs", "Daggers"),
            ("spear", "Spears"),
            ("poles", "Polearms"),
            ("stave", "Staves"),
            ("bows", "Bows"),
            ("xbows", "Crossbows"),
            ("amazo", "Amazon"),
            ("sorce", "Sorceress"),
            ("assas", "Assassin"),
            ("throw", "Throwing"),
            ("javel", "Javelins"),
        ]
    );
    let (n, x, e) = ("normal", "exceptional", "elite");
    assert_eq!(
        tiers(weapons),
        [
            ("axes", vec![(n, 10), (x, 10), (e, 8)]),
            ("wands", vec![(n, 4), (x, 4), (e, 2)]),
            ("maces", vec![(n, 8), (x, 8), (e, 10)]),
            ("scept", vec![(n, 3), (x, 3), (e, 3)]),
            ("sword", vec![(n, 13), (x, 14), (e, 9)]),
            ("daggs", vec![(n, 4), (x, 4), (e, 4)]),
            ("spear", vec![(n, 5), (x, 5), (e, 3)]),
            ("poles", vec![(n, 6), (x, 6), (e, 4)]),
            ("stave", vec![(n, 5), (x, 5), (e, 2)]),
            ("bows", vec![(n, 8), (x, 8), (e, 3)]),
            ("xbows", vec![(n, 4), (x, 4), (e, 2)]),
            ("amazo", vec![(x, 3), (e, 3)]),
            ("sorce", vec![(x, 1), (e, 2)]),
            ("assas", vec![(x, 1), (e, 3)]),
            ("throw", vec![(x, 2), (e, 3)]),
            ("javel", vec![(e, 3)]),
        ]
    );
    assert_eq!(
        labels(&weapons.groups[0].groups),
        [
            ("normal", "Normal"),
            ("exceptional", "Exceptional"),
            ("elite", "Elite"),
        ]
    );
    assert_eq!(
        keys(&weapons.groups[0].groups[0])[..3],
        ["unique:0", "unique:1", "unique:2"]
    );
    let expansion = view(
        &holding(EXPANSION, &[]),
        &snapshot(EXPANSION, Vec::new(), Vec::new()),
    );
    // the Expansion lacks an elite sword and dagger, a helm, boots, a belt and the grimoires
    let mut expansion_weapons = tiers(weapons);
    expansion_weapons[4].1[2].1 = 8;
    expansion_weapons[5].1[2].1 = 3;
    assert_eq!(tiers(&expansion.categories[0].groups[0]), expansion_weapons);
    assert_eq!(
        tiers(&expansion.categories[0].groups[1]),
        [
            ("helms", vec![(n, 8), (x, 8), (e, 7)]),
            ("armor", vec![(n, 15), (x, 15), (e, 7)]),
            ("shlds", vec![(n, 8), (x, 8), (e, 6)]),
            ("glove", vec![(n, 5), (x, 5), (e, 3)]),
            ("boots", vec![(n, 5), (x, 5), (e, 3)]),
            ("belts", vec![(n, 5), (x, 5), (e, 3)]),
            ("barbh", vec![(x, 1), (e, 3)]),
            ("necro", vec![(x, 1), (e, 2)]),
            ("palad", vec![(x, 1), (e, 2)]),
            ("druid", vec![(x, 1), (e, 3)]),
            ("circl", vec![(x, 1), (e, 1)]),
        ]
    );
    // the armour, like the weapons, by the category of their item type in the interface of
    // the game: the class items in their own types
    let armour = &uniques.groups[1];
    assert!(armour.entries.is_empty());
    assert_eq!(
        labels(&armour.groups),
        [
            ("helms", "Helms"),
            ("armor", "Body armor"),
            ("shlds", "Shields"),
            ("glove", "Gloves"),
            ("boots", "Boots"),
            ("belts", "Belts"),
            ("barbh", "Barbarian"),
            ("necro", "Necromancer"),
            ("palad", "Paladin"),
            ("druid", "Druid"),
            ("circl", "Circlets"),
            ("warlo", "Warlock"),
        ]
    );
    assert_eq!(
        tiers(armour),
        [
            ("helms", vec![(n, 8), (x, 9), (e, 7)]),
            ("armor", vec![(n, 15), (x, 15), (e, 7)]),
            ("shlds", vec![(n, 8), (x, 8), (e, 6)]),
            ("glove", vec![(n, 5), (x, 5), (e, 3)]),
            ("boots", vec![(n, 5), (x, 5), (e, 4)]),
            ("belts", vec![(n, 5), (x, 5), (e, 4)]),
            ("barbh", vec![(x, 1), (e, 3)]),
            ("necro", vec![(x, 1), (e, 2)]),
            ("palad", vec![(x, 1), (e, 2)]),
            ("druid", vec![(x, 1), (e, 3)]),
            ("circl", vec![(x, 1), (e, 1)]),
            ("warlo", vec![(x, 1), (e, 3)]),
        ]
    );
    // jewellery and charms by the category of their base, without tier
    let jewellery = &uniques.groups[2];
    assert_eq!(
        labels(&jewellery.groups),
        [
            ("amul", "Amulets"),
            ("ring", "Rings"),
            ("char", "Charms"),
            ("jewl", "Jewels"),
        ]
    );
    assert!(jewellery.groups.iter().all(|group| group.groups.is_empty()));
    let in_family: usize = uniques.groups.iter().map(|family| family.total).sum();
    let in_armour: usize = armour.groups.iter().map(|group| group.total).sum();
    assert_eq!(
        (uniques.total, in_family, armour.total),
        (409, 409, in_armour)
    );
    // the identifiers ascend in each group
    for group in uniques.groups.iter().flat_map(|family| {
        std::iter::once(family).chain(
            family
                .groups
                .iter()
                .flat_map(|kind| std::iter::once(kind).chain(&kind.groups)),
        )
    }) {
        let ids: Vec<i32> = group
            .entries
            .iter()
            .filter_map(|e| e.picture.unique_id)
            .collect();
        assert!(ids.is_sorted(), "{}", group.key);
        assert_eq!(ids.len(), group.entries.len());
    }
    // one sub-group per set, in the order of the table, named after the set
    let sets = &shown.categories[1];
    assert!(sets.entries.is_empty());
    assert_eq!(sets.groups[0].key, "Civerb's Vestments");
    assert_eq!(sets.groups[0].label, "Civerb's Vestments");
    assert_eq!(keys(&sets.groups[0]), ["set:0", "set:1", "set:2"]);
    let in_sets: usize = sets.groups.iter().map(|set| set.total).sum();
    assert_eq!((sets.groups.len(), in_sets), (34, 135));
    // runes and runewords without sub-groups
    let runes = &shown.categories[2];
    assert!(runes.groups.is_empty());
    assert_eq!(keys(runes)[..2], ["rune:r01", "rune:r02"]);
    assert_eq!(keys(runes).len(), 33);
    let runewords = &shown.categories[3];
    assert!(runewords.groups.is_empty());
    assert_eq!(runewords.entries.len(), 99);
}

#[tag(unit)]
#[test]
fn a_missing_entry_gives_its_name_and_its_picture_without_find() {
    let shown = view(
        &holding(WARLOCK, &[]),
        &snapshot(WARLOCK, Vec::new(), Vec::new()),
    );
    let missing =
        |key, name: &str, code: Option<&str>, category, unique_id, set_item_id, runes: &[&str]| {
            CollectionEntry {
                key: String::from(key),
                name: name.to_owned(),
                picture: EntryPicture {
                    code: code.map(str::to_owned),
                    category,
                    unique_id,
                    set_item_id,
                    runes: runes.iter().map(|rune| (*rune).to_owned()).collect(),
                },
                state: EntryState::Missing,
                find: None,
                copies: Vec::new(),
            }
        };
    assert_eq!(
        entry(&shown, "unique:3"),
        &missing(
            "unique:3",
            "Skull Splitter",
            Some("mpi"),
            Some(Category::Weapon),
            Some(3),
            None,
            &[]
        )
    );
    assert_eq!(
        entry(&shown, "set:0"),
        &missing(
            "set:0",
            "Civerb's Ward",
            Some("lrg"),
            Some(Category::Shield),
            None,
            Some(0),
            &[]
        )
    );
    assert_eq!(
        entry(&shown, "rune:r33"),
        &missing(
            "rune:r33",
            "Zod Rune",
            Some("r33"),
            Some(Category::Rune),
            None,
            None,
            &[]
        )
    );
    assert_eq!(
        entry(&shown, "runeword:spirit"),
        &missing(
            "runeword:spirit",
            "Spirit",
            None,
            None,
            None,
            None,
            &["r07", "r10", "r09", "r11"]
        )
    );
}

/// The copy `indexed`, held in a socket of an item named `socketed_in` if any.
fn copy(indexed: &IndexedItem, socketed_in: Option<&str>) -> CollectionCopy {
    let record = &indexed.record;
    CollectionCopy {
        owner: SetOwner {
            item_id: record.id.clone(),
            owner_type: record.owner_type,
            owner_id: record.owner_id.clone(),
            owner_name: record.owner_name.clone(),
            owner_class: record.owner_class.clone(),
            folder: record.folder.clone(),
            archived: record.archived,
            location: record.location,
            location_label: record.location_label.clone(),
        },
        socketed_in: socketed_in.map(str::to_owned),
    }
}

#[tag(unit)]
#[test]
fn a_found_entry_is_owned_while_the_scan_sees_a_copy_and_each_copy_says_where_it_lies() {
    let found = scanned(NOW);
    let store = holding(
        WARLOCK,
        &[
            ("rune:r07", found),
            ("rune:r30", found),
            ("runeword:spirit", found),
            ("unique:3", found),
        ],
    );
    let spirit = held(
        "/Azula",
        0,
        Location::Equipped(4),
        socketed(
            runeword("Spirit", "crs"),
            vec![described("r07"), described("r10")],
        ),
    );
    let lydia = held("Mules/Lydia", 1, Location::Cube, described("r30"));
    let fred = held("/Fred", 2, Location::Inventory, described("r30"));
    let eva = held(
        "/éva",
        3,
        Location::StashTab(1),
        socketed(described("cap"), vec![described("r30")]),
    );
    let mut stash = held("/Shared.d2i", 4, Location::StashTab(2), set_item(0, "lrg"));
    stash.record.owner_type = OwnerKind::Stash;
    stash.record.owner_class = None;
    stash.record.owner_class_id = None;
    let copies = HashMap::from([
        ("runeword:spirit", vec![copy(&spirit, None)]),
        ("rune:r07", vec![copy(&spirit, Some("Spirit"))]),
        (
            "rune:r30",
            vec![
                copy(&eva, Some("Cap")),
                copy(&fred, None),
                copy(&lydia, None),
            ],
        ),
    ]);
    let shown = view(
        &store,
        &snapshot(WARLOCK, vec![spirit, lydia, fred, eva, stash], Vec::new()),
    );
    let state = |key| {
        let entry = entry(&shown, key);
        let expected = copies.get(key).map_or(&[][..], Vec::as_slice);
        assert_eq!(entry.copies, expected, "{key}");
        entry.state
    };
    assert_eq!(
        [
            "runeword:spirit",
            "rune:r07",
            "rune:r30",
            "unique:3",
            "rune:r10",
            "set:0"
        ]
        .map(state),
        [
            EntryState::Owned,
            EntryState::Owned,
            EntryState::Owned,
            // found, but no copy any more
            EntryState::NotOwned,
            // held, but not found yet: the next scan records it
            EntryState::Missing,
            EntryState::Missing,
        ]
    );
}

#[tag(unit)]
#[test]
fn the_copies_of_a_found_entry_are_sorted_by_owner_a_ligature_as_its_two_letters() {
    let store = holding(WARLOCK, &[("rune:r30", scanned(NOW))]);
    let runes = ["/Zed", "/Ofir", "/Œuf", "/Odin"]
        .map(|owner| held(owner, 0, Location::Inventory, described("r30")));
    let shown = view(&store, &snapshot(WARLOCK, runes.into(), Vec::new()));
    let owners: Vec<&str> = entry(&shown, "rune:r30")
        .copies
        .iter()
        .map(|copy| copy.owner.owner_name.as_str())
        .collect();
    assert_eq!(owners, ["Odin", "Œuf", "Ofir", "Zed"]);
}

#[tag(unit)]
#[test]
fn a_find_gives_its_date_its_origin_its_source_and_whether_it_is_a_novelty() {
    let andariel = Find {
        found_at: Timestamp::from_millis(NEW_YEAR),
        origin: Origin::Chronicle {
            source: NonZeroU16::new(3021),
        },
        novelty: true,
    };
    let no_source = Find {
        origin: Origin::Chronicle { source: None },
        novelty: false,
        ..andariel
    };
    let unknown_source = Find {
        origin: Origin::Chronicle {
            source: NonZeroU16::new(u16::MAX),
        },
        ..no_source
    };
    let before = Find {
        origin: Origin::FoundBefore,
        ..no_source
    };
    let store = holding(
        WARLOCK,
        &[
            ("unique:3", andariel),
            ("set:0", no_source),
            ("set:1", unknown_source),
            ("rune:r01", before),
            ("rune:r02", scanned(NOW + 5)),
        ],
    );
    let find = |found_at, origin, source: Option<&str>, novelty| {
        Some(EntryFind {
            found_at: Timestamp::from_millis(found_at),
            origin,
            source: source.map(str::to_owned),
            novelty,
        })
    };
    let mut english = snapshot(WARLOCK, Vec::new(), Vec::new());
    let shown = view(&store, &english);
    let finds = |shown: &CollectionView| {
        ["unique:3", "set:0", "set:1", "rune:r01", "rune:r02"].map(|key| {
            let entry = entry(shown, key);
            assert_eq!(entry.state, EntryState::NotOwned);
            entry.find.as_ref().map(|find| EntryFind {
                source: find.source.clone(),
                ..*find
            })
        })
    };
    assert_eq!(
        finds(&shown),
        [
            find(NEW_YEAR, FindOrigin::Chronicle, Some("Andariel"), true),
            find(NEW_YEAR, FindOrigin::Chronicle, None, false),
            find(NEW_YEAR, FindOrigin::Chronicle, None, false),
            find(NEW_YEAR, FindOrigin::FoundBefore, None, false),
            find(NOW + 5, FindOrigin::Scan, None, false),
        ]
    );
    assert_eq!(shown.novelties, 1);
    // the source in the language of the items
    english.languages.items = Language::Fr;
    assert_eq!(
        finds(&view(&store, &english))[0],
        find(NEW_YEAR, FindOrigin::Chronicle, Some("Andarielle"), true)
    );
}

#[tag(unit)]
#[test]
fn names_are_in_the_language_of_the_items_and_labels_in_that_of_the_interface() {
    let store = holding(WARLOCK, &[("rune:r01", scanned(NOW))]);
    let mut shown = snapshot(WARLOCK, Vec::new(), Vec::new());
    shown.languages.ui = Language::Fr;
    let french_ui = view(&store, &shown);
    assert_eq!(
        labels(&french_ui.categories),
        [
            ("uniques", "Uniques"),
            ("setItems", "Objets de set"),
            ("runes", "Runes"),
            ("runewords", "Mots runiques"),
        ]
    );
    assert_eq!(
        labels(&french_ui.categories[0].groups),
        [
            ("weapons", "Armes"),
            ("armour", "Armure"),
            ("jewelleryAndCharms", "Bijoux et charmes"),
        ]
    );
    assert_eq!(
        labels(&french_ui.categories[0].groups[1].groups),
        [
            ("helms", "Heaumes"),
            ("armor", "Armures de corps"),
            ("shlds", "Boucliers"),
            ("glove", "Gants"),
            ("boots", "Bottes"),
            ("belts", "Ceintures"),
            ("barbh", "Barbare"),
            ("necro", "Nécromancien"),
            ("palad", "Paladin"),
            ("druid", "Druide"),
            ("circl", "Bandeaux"),
            ("warlo", "Démoniste"),
        ]
    );
    assert_eq!(
        labels(&french_ui.categories[0].groups[0].groups)[..3],
        [
            ("axes", "Haches"),
            ("wands", "Baguettes"),
            ("maces", "Masses")
        ]
    );
    assert_eq!(
        labels(&french_ui.categories[0].groups[0].groups[0].groups),
        [
            ("normal", "Normal"),
            ("exceptional", "Exceptionnel"),
            ("elite", "Élite"),
        ]
    );
    assert_eq!(
        french_ui.origin_labels,
        OriginLabels {
            chronicle: "Chronique",
            scan: "Scan",
            found_before: "Trouvé avant",
        }
    );
    assert_eq!(
        french_ui.categories[1].groups[0].label,
        "Civerb's Vestments"
    );
    assert_eq!(entry(&french_ui, "rune:r01").name, "El Rune");
    assert_eq!(french_ui.last_finds[0].name, "El Rune");
    shown.languages = crate::scan::Languages {
        ui: Language::En,
        items: Language::Fr,
    };
    let french_items = view(&store, &shown);
    assert_eq!(french_items.categories[1].label, "Set items");
    assert_eq!(
        french_items.categories[1].groups[0].label,
        "Habits de Civerb"
    );
    assert_eq!(entry(&french_items, "rune:r01").name, "Rune El");
    assert_eq!(french_items.last_finds[0].name, "Rune El");
}

#[tag(unit)]
#[test]
fn the_counts_go_up_from_each_entry_to_its_groups_and_ignore_what_the_catalogue_lost() {
    let found = scanned(NOW);
    let store = holding(
        EXPANSION,
        &[
            ("unique:3", found),
            ("unique:0", found),
            ("set:0", found),
            ("rune:r01", found),
            ("runeword:spirit", found),
            // a unique of Reign of the Warlock, the Horadric Staff, a quest item no catalogue
            // holds any more, and a key no catalogue holds
            ("unique:408", found),
            ("unique:125", found),
            ("unique:99999", found),
        ],
    );
    let shown = view(&store, &snapshot(EXPANSION, Vec::new(), Vec::new()));
    assert_eq!((shown.found, shown.total), (5, 639));
    let counted = counts(&shown.categories);
    let count = |key: &str| {
        counted
            .iter()
            .find(|(group, _, _)| group == key)
            .map(|(_, found, total)| (*found, *total))
            .expect("a group")
    };
    assert_eq!(
        [
            "uniques",
            "weapons",
            "armour",
            "setItems",
            "Civerb's Vestments",
            "runes",
            "runewords"
        ]
        .map(count),
        [
            (2, 385),
            (2, count("weapons").1),
            (0, count("armour").1),
            (1, 127),
            (1, 3),
            (1, 33),
            (1, 94)
        ]
    );
    assert_eq!(shown.last_finds.len(), 5);
    assert_eq!(
        shown.progress,
        [ProgressPoint {
            date: "2027-01-15".to_owned(),
            found: 5,
        }]
    );
}

#[tag(unit)]
#[test]
fn a_novelty_the_catalogue_no_longer_holds_is_not_counted() {
    let new = Find {
        novelty: true,
        ..scanned(NOW)
    };
    // the Horadric Staff, a quest item the catalogue no longer holds
    let store = holding(EXPANSION, &[("rune:r01", new), ("unique:125", new)]);
    let service = CollectionService {
        store: &store,
        dated: &FakeDatedCollectionStore::default(),
        clock: &clock(),
        known: &Mutex::default(),
        dated_collections: true,
    };
    let shown = service.view(&snapshot(EXPANSION, Vec::new(), Vec::new()));
    assert_eq!((shown.found, shown.novelties), (1, 1));
    assert_eq!(service.novelties(EXPANSION), 1);
    assert_eq!(service.mark_seen(EXPANSION), Ok(1));
    assert_eq!(service.novelties(EXPANSION), 0);
}

#[tag(unit)]
#[test]
fn the_last_finds_are_the_twenty_most_recent_ties_by_key() {
    let codes: Vec<String> = (1..=25).map(|n| format!("rune:r{n:02}")).collect();
    let mut finds: Vec<(&str, Find)> = codes
        .iter()
        .zip(0..)
        .map(|(key, n)| (key.as_str(), scanned(NOW + n * HOUR)))
        .collect();
    // found at the same time as rune:r25, from the Chronicle of Andariel
    finds.push((
        "unique:3",
        Find {
            found_at: Timestamp::from_millis(NOW + 24 * HOUR),
            origin: Origin::Chronicle {
                source: NonZeroU16::new(3021),
            },
            novelty: true,
        },
    ));
    let shown = view(
        &holding(WARLOCK, &finds),
        &snapshot(WARLOCK, Vec::new(), Vec::new()),
    );
    let recent = |key: &str, name: &str, hours| RecentFind {
        key: key.to_owned(),
        name: name.to_owned(),
        found_at: Timestamp::from_millis(NOW + hours * HOUR),
        origin: FindOrigin::Scan,
        source: None,
    };
    assert_eq!(shown.last_finds.len(), 20);
    assert_eq!(
        shown.last_finds[..3],
        [
            recent("rune:r25", "Gul Rune", 24),
            RecentFind {
                origin: FindOrigin::Chronicle,
                source: Some("Andariel".to_owned()),
                ..recent("unique:3", "Skull Splitter", 24)
            },
            recent("rune:r24", "Ist Rune", 23),
        ]
    );
    assert_eq!(shown.last_finds[19], recent("rune:r07", "Tal Rune", 6));
}

#[tag(unit)]
#[test]
fn the_last_finds_leave_out_the_finds_found_before() {
    let before = |at| Find {
        found_at: Timestamp::from_millis(at),
        origin: Origin::FoundBefore,
        novelty: false,
    };
    let chronicle = Find {
        found_at: Timestamp::from_millis(NOW),
        origin: Origin::Chronicle { source: None },
        novelty: true,
    };
    let finds = [
        ("rune:r01", before(NOW + 2 * HOUR)),
        ("rune:r02", before(NOW + 2 * HOUR)),
        ("rune:r03", scanned(NOW + HOUR)),
        ("unique:3", chronicle),
    ];
    let mixed = view(
        &holding(WARLOCK, &finds),
        &snapshot(WARLOCK, Vec::new(), Vec::new()),
    );
    assert_eq!(
        mixed
            .last_finds
            .iter()
            .map(|find| (find.key.as_str(), find.origin))
            .collect::<Vec<_>>(),
        [
            ("rune:r03", FindOrigin::Scan),
            ("unique:3", FindOrigin::Chronicle)
        ]
    );
    // the counts and the progress still hold them
    assert_eq!(mixed.found, 4);
    assert_eq!(mixed.progress.last().map(|point| point.found), Some(4));
    let only_before = view(
        &holding(WARLOCK, &finds[..2]),
        &snapshot(WARLOCK, Vec::new(), Vec::new()),
    );
    assert_eq!(only_before.last_finds, []);
    assert_eq!(only_before.found, 2);
}

#[tag(unit)]
#[test]
fn the_progress_counts_the_finds_by_the_end_of_each_local_day_holding_one() {
    let store = holding(
        WARLOCK,
        &[
            // 2025-12-31 23:00 UTC, already 2026-01-01 in the time zone two hours ahead
            ("rune:r01", scanned(NEW_YEAR - HOUR)),
            ("rune:r02", scanned(NEW_YEAR + 5 * HOUR)),
            // no find on 2026-01-02
            ("rune:r03", scanned(NEW_YEAR + 50 * HOUR)),
            ("rune:r04", scanned(NEW_YEAR + 51 * HOUR)),
            ("unique:99999", scanned(NEW_YEAR + 80 * HOUR)),
        ],
    );
    let ahead = FakeClock::new(NOW, 0).in_zone(|_| 7200);
    let point = |date: &str, found| ProgressPoint {
        date: date.to_owned(),
        found,
    };
    let shown = snapshot(WARLOCK, Vec::new(), Vec::new());
    assert_eq!(
        view_with(&store, &ahead, &shown).progress,
        [point("2026-01-01", 2), point("2026-01-03", 4)]
    );
    let behind = FakeClock::new(NOW, 0).in_zone(|_| -7200);
    assert_eq!(
        view_with(&store, &behind, &shown).progress,
        [
            point("2025-12-31", 1),
            point("2026-01-01", 2),
            point("2026-01-03", 4)
        ]
    );
}

#[tag(unit)]
#[test]
fn the_view_reads_the_collection_kept_in_memory_and_records_nothing() {
    let store = FakeCollectionStore::default();
    let known = Mutex::new(KnownCollections::default());
    let clock = clock();
    let service = CollectionService {
        store: &store,
        dated: &FakeDatedCollectionStore::default(),
        clock: &clock,
        known: &known,
        dated_collections: true,
    };
    let held_rune = snapshot(
        WARLOCK,
        vec![held("/Azula", 0, Location::Inventory, described("r01"))],
        Vec::new(),
    );
    assert_eq!(service.view(&held_rune).state, CollectionState::NotStarted);
    service.record_scan(&held_rune);
    let shown = service.view(&held_rune);
    assert_eq!((shown.state, shown.found), (CollectionState::Started, 1));
    assert_eq!(entry(&shown, "rune:r01").state, EntryState::Owned);
    // a rune held but not found yet is not recorded by the view
    let other_rune = snapshot(
        WARLOCK,
        vec![held("/Azula", 0, Location::Inventory, described("r02"))],
        Vec::new(),
    );
    assert_eq!(service.view(&other_rune).found, 1);
    assert_eq!((store.loads(), store.writes()), (1, 1));
}

#[tag(integration)]
#[test]
fn the_view_of_the_reference_saves_after_their_take_over() {
    let saves = reference_saves();
    let reference = reference_snapshot(&saves, WARLOCK, MiscItems::Hidden);
    let store = FakeCollectionStore::default();
    let known = Mutex::new(KnownCollections::default());
    let clock = clock();
    let service = CollectionService {
        store: &store,
        dated: &FakeDatedCollectionStore::default(),
        clock: &clock,
        known: &known,
        dated_collections: true,
    };
    service.record_scan(&reference);
    let shown = service.view(&reference);
    assert_eq!((shown.found, shown.total, shown.novelties), (560, 676, 0));
    let found: Vec<(&str, usize, usize)> = shown
        .categories
        .iter()
        .map(|category| (category.key.as_str(), category.found, category.total))
        .collect();
    assert_eq!(
        found,
        [
            ("uniques", 371, 409),
            ("setItems", 128, 135),
            ("runes", 33, 33),
            ("runewords", 28, 99),
        ]
    );
    let mut states: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for category in &shown.categories {
        let mut tally = (0, 0);
        let mut walk = vec![category];
        while let Some(group) = walk.pop() {
            walk.extend(&group.groups);
            for entry in &group.entries {
                match entry.state {
                    EntryState::Owned => tally.0 += 1,
                    EntryState::NotOwned => tally.1 += 1,
                    EntryState::Missing => {}
                }
            }
        }
        states.insert(category.key.clone(), tally);
    }
    // owned, then no longer owned
    assert_eq!(
        states,
        BTreeMap::from(
            [
                ("runes", (33, 0)),
                ("runewords", (18, 10)),
                ("setItems", (51, 77)),
                ("uniques", (139, 232)),
            ]
            .map(|(key, tally)| (key.to_owned(), tally))
        )
    );
}
