//! The search of the catalogue by name, with the copies and the collection of the mode shown.

use std::collections::BTreeMap;
use std::sync::Mutex;

use d2r_core::collection_catalogue::Catalogue;
use d2r_core::describe::described_item::DescribedItem;
use d2r_core::scan_labels::Location;
use d2r_game_data::codec_tables::{Category, CodecTables};
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use d2r_test_tag::tag;

use super::CollectionService;
use super::tests::{
    NOW, WARLOCK, clock, described, held, reference_saves, reference_snapshot,
    reference_snapshot_in, runeword, set_item, snapshot, socketed, unique,
};
use crate::collection::catalogue_dto::{CatalogueKind, CatalogueMatch};
use crate::collection::collection_dto::{EntryPicture, EntryState};
use crate::collection::mode_collection::{Collection, Find, Origin};
use crate::scan::item_search::search_items;
use crate::scan::items_dto::ItemGroup;
use crate::scan::search_index::{ItemPageSize, ItemQuery};
use crate::scan::snapshot::Snapshot;
use crate::scan::{Languages, MiscItems};
use crate::testing::collection_store::FakeCollectionStore;
use crate::testing::dated_collection_store::FakeDatedCollectionStore;
use crate::time::timestamp::Timestamp;

/// The entries that `text` finds, with the items of `snapshot` and the collections of `store`.
fn search(store: &FakeCollectionStore, snapshot: &Snapshot, text: &str) -> Vec<CatalogueMatch> {
    CollectionService {
        store,
        dated: &FakeDatedCollectionStore::default(),
        clock: &clock(),
        known: &Mutex::default(),
        dated_collections: true,
    }
    .search_catalogue(snapshot, text)
}

/// A store holding the started collection of [`WARLOCK`], where `keys` are found.
fn found(keys: &[&str]) -> FakeCollectionStore {
    let found_at = Timestamp::from_millis(NOW);
    let find = Find {
        found_at,
        origin: Origin::Scan,
        novelty: false,
    };
    let finds: BTreeMap<String, Find> = keys.iter().map(|key| ((*key).to_owned(), find)).collect();
    FakeCollectionStore::default()
        .with_collection(WARLOCK, Collection::restore(found_at, finds, None))
}

#[tag(unit)]
#[test]
fn a_unique_is_found_with_what_shows_it_its_copies_and_its_state() {
    let items = vec![
        held("/Azula", 0, Location::Inventory, unique(248, "uap")),
        held("Mules/Azula", 0, Location::Stash, unique(248, "uap")),
        held("/Azula", 1, Location::Inventory, unique(3, "mpi")),
    ];
    assert_eq!(
        search(
            &found(&["unique:248"]),
            &snapshot(WARLOCK, items, Vec::new()),
            "harlequin"
        ),
        [CatalogueMatch {
            key: "unique:248".to_owned(),
            kind: CatalogueKind::Unique,
            name: "Harlequin Crest".to_owned(),
            base_name: Some("Shako".to_owned()),
            picture: EntryPicture {
                code: Some("uap".to_owned()),
                category: Some(Category::Helm),
                unique_id: Some(248),
                set_item_id: None,
                runes: Vec::new(),
            },
            state: Some(EntryState::Owned),
            copy_count: 2,
            socketed_count: 0,
        }]
    );
}

#[tag(unit)]
#[test]
fn a_set_item_is_found_by_the_identifier_of_its_own_picture() {
    let items = vec![held("/Azula", 0, Location::Inventory, set_item(0, "lrg"))];
    assert_eq!(
        search(
            &found(&["set:0"]),
            &snapshot(WARLOCK, items, Vec::new()),
            "civerb's ward"
        ),
        [CatalogueMatch {
            key: "set:0".to_owned(),
            kind: CatalogueKind::SetItem,
            name: "Civerb's Ward".to_owned(),
            base_name: Some("Large Shield".to_owned()),
            picture: EntryPicture {
                code: Some("lrg".to_owned()),
                category: Some(Category::Shield),
                unique_id: None,
                set_item_id: Some(0),
                runes: Vec::new(),
            },
            state: Some(EntryState::Owned),
            copy_count: 1,
            socketed_count: 0,
        }]
    );
}

#[tag(unit)]
#[test]
fn a_runeword_counts_its_copies_in_every_base_by_its_name_in_the_language_of_the_items() {
    // Spirit in a Crystal Sword, twice, and in a shield: two groups of the item search
    let items = vec![
        held("/Azula", 0, Location::Inventory, runeword("Esprit", "crs")),
        held("/Azula", 1, Location::Inventory, runeword("Esprit", "crs")),
        held("/Azula", 2, Location::Inventory, runeword("Esprit", "uit")),
        held("/Azula", 3, Location::Inventory, runeword("Chagrin", "crs")),
    ];
    let snapshot = Snapshot {
        languages: Languages {
            ui: Language::En,
            items: Language::Fr,
        },
        ..snapshot(WARLOCK, items, Vec::new())
    };
    assert_eq!(
        search(&found(&["runeword:spirit"]), &snapshot, "esprit")[0],
        CatalogueMatch {
            key: "runeword:spirit".to_owned(),
            kind: CatalogueKind::Runeword,
            name: "Esprit".to_owned(),
            base_name: None,
            picture: EntryPicture {
                code: None,
                category: None,
                unique_id: None,
                set_item_id: None,
                runes: ["r07", "r10", "r09", "r11"].map(str::to_owned).to_vec(),
            },
            state: Some(EntryState::Owned),
            copy_count: 3,
            socketed_count: 0,
        }
    );
}

#[tag(unit)]
#[test]
fn a_rune_counts_each_rune_of_a_stack_and_those_in_a_socket() {
    let stack = DescribedItem {
        quantity: Some(5),
        ..described("r30")
    };
    let items = vec![
        held("/Azula", 0, Location::StashRunes, stack),
        held("/Azula", 1, Location::Inventory, described("r30")),
        held(
            "/Azula",
            2,
            Location::Inventory,
            socketed(described("uap"), vec![described("r30")]),
        ),
    ];
    let runes = search(
        &found(&["rune:r30"]),
        &snapshot(WARLOCK, items, Vec::new()),
        "ber rune",
    );
    let shown: Vec<_> = runes
        .iter()
        .map(|rune| {
            let counts = (rune.copy_count, rune.socketed_count);
            (rune.key.as_str(), rune.kind, counts)
        })
        .collect();
    assert_eq!(shown, [("rune:r30", CatalogueKind::Rune, (7, 1))]);
}

#[tag(unit)]
#[test]
fn an_entry_never_found_is_missing_and_one_no_scan_sees_any_more_is_not_owned() {
    let shown = |keys: &[&str], items| {
        let found = search(
            &found(keys),
            &snapshot(WARLOCK, items, Vec::new()),
            "tyrael",
        );
        (found[0].state, found[0].copy_count)
    };
    assert_eq!(shown(&[], Vec::new()), (Some(EntryState::Missing), 0));
    assert_eq!(
        shown(&["unique:311"], Vec::new()),
        (Some(EntryState::NotOwned), 0)
    );
    // held without a find, as a rune made in the cube
    let items = vec![held("/Azula", 0, Location::Inventory, unique(311, "uar"))];
    assert_eq!(shown(&[], items), (Some(EntryState::Missing), 1));
}

#[tag(unit)]
#[test]
fn a_copy_in_a_socket_is_counted_and_said_to_be_in_a_socket() {
    let alone = || held("/Azula", 0, Location::Inventory, unique(311, "uar"));
    let in_a_socket = || {
        let shako = socketed(described("uap"), vec![unique(311, "uar")]);
        held("/Azula", 1, Location::Inventory, shako)
    };
    let shown = |items| {
        let store = found(&["unique:311"]);
        let found = search(&store, &snapshot(WARLOCK, items, Vec::new()), "tyrael").remove(0);
        (found.state, found.copy_count, found.socketed_count)
    };
    let owned = Some(EntryState::Owned);
    assert_eq!(shown(vec![in_a_socket()]), (owned, 1, 1));
    assert_eq!(shown(vec![alone(), in_a_socket()]), (owned, 2, 1));
}

#[tag(unit)]
#[test]
fn a_collection_not_started_or_unreadable_gives_no_state_and_the_copies_all_the_same() {
    let items = || vec![held("/Azula", 0, Location::Inventory, unique(311, "uar"))];
    for store in [
        FakeCollectionStore::default(),
        FakeCollectionStore::default().unreadable(WARLOCK, "bad json"),
    ] {
        let found = search(&store, &snapshot(WARLOCK, items(), Vec::new()), "tyrael");
        assert_eq!((found[0].state, found[0].copy_count), (None, 1));
        assert_eq!(store.writes(), 0);
    }
}

/// Every group of the item search of `snapshot`.
fn every_group(snapshot: &Snapshot) -> Vec<ItemGroup> {
    let everything = ItemQuery {
        size: ItemPageSize::new(1000).expect("a size from 1 to 1000"),
        ..ItemQuery::default()
    };
    search_items(snapshot, &everything).entries
}

#[tag(integration)]
#[test]
fn the_catalogue_key_of_the_reference_items_is_the_same_in_every_language_of_the_items() {
    // the interface stays in English: the names of the runewords are those of the items
    let saves = reference_saves();
    let keys = |language: Language| -> BTreeMap<String, Option<&'static str>> {
        every_group(&reference_snapshot_in(
            &saves,
            WARLOCK,
            MiscItems::Hidden,
            language,
        ))
        .into_iter()
        .flat_map(|group| {
            let key = group.catalogue_key;
            group.items.into_iter().map(move |item| (item.id, key))
        })
        .collect()
    };
    let english = keys(Language::En);
    assert_eq!(keys(Language::Fr), english);
    let runewords = english.values().flatten();
    assert!(runewords.filter(|key| key.starts_with("runeword:")).count() > 0);
}

#[tag(integration)]
#[test]
fn the_copies_of_the_reference_saves_are_those_the_item_search_groups() {
    let snapshot = reference_snapshot(&reference_saves(), WARLOCK, MiscItems::Hidden);
    let mut grouped: BTreeMap<String, u64> = BTreeMap::new();
    let mut left_out: Vec<String> = Vec::new();
    for group in every_group(&snapshot) {
        match group.catalogue_key {
            // a stack of runes is one item of the search and several copies
            Some(key) if key.starts_with("rune:") => {}
            Some(key) => *grouped.entry(key.to_owned()).or_default() += group.items.len() as u64,
            None if group.key.starts_with("item:") => {}
            None => left_out.push(group.key),
        }
    }
    // four sunder charms of the Expansion, which the catalogue of the mode leaves out
    left_out.sort();
    assert_eq!(
        left_out,
        ["unique:401", "unique:402", "unique:403", "unique:406"]
    );
    // an exclusion alone keeps every entry
    let counted: Vec<CatalogueMatch> = search(&found(&[]), &snapshot, "-nosuchname")
        .into_iter()
        .filter(|found| found.kind != CatalogueKind::Rune && found.copy_count > 0)
        .collect();
    // the item search lists no socketed item: Protector's Stone is in a socket alone
    let socketed: Vec<(&str, u64)> = counted
        .iter()
        .filter(|found| found.socketed_count > 0)
        .map(|found| (found.key.as_str(), found.socketed_count))
        .collect();
    assert_eq!(socketed, [("unique:424", 1)]);
    assert_eq!(grouped.insert("unique:424".to_owned(), 1), None);
    let counted: BTreeMap<String, u64> = counted
        .into_iter()
        .map(|found| (found.key, found.copy_count))
        .collect();
    assert_eq!(counted, grouped);
}

#[tag(unit)]
#[test]
fn no_entry_of_the_catalogue_is_a_miscellaneous_item_so_the_setting_hides_no_copy() {
    for kind in [GameKind::Expansion, GameKind::Warlock] {
        let codec = CodecTables::game(kind);
        for code in Catalogue::game(kind)
            .entries()
            .iter()
            .filter_map(|entry| entry.code.as_deref())
        {
            assert!(!codec.item(code).expect("a base").misc_item, "{code}");
        }
    }
}
