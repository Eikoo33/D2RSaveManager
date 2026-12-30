use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, mpsc};
use std::thread;
use std::time::Duration;

use d2r_core::collection_catalogue::{Catalogue, EntryKind};
use d2r_core::describe::described_item::DescribedItem;
use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::game_mode::GameMode;
use d2r_core::scan_labels::Location;
use d2r_game_data::game_kind::GameKind::{Expansion, Warlock};
use d2r_game_data::language::Language;
use d2r_save::chronicle::{Chronicle, ChronicleFind};
use d2r_save::error::ReadError;
use d2r_save::item::Item;
use d2r_test_tag::tag;
use tracing::Level;

use super::CollectionService;
use crate::collection::collection_store::{CollectionStore, LoadedCollection};
use crate::collection::mode_collection::{Collection, Find, Origin, chronicle_date};
use crate::scan::item_identities::ItemIdentities;
use crate::scan::item_keys::ItemKeys;
use crate::scan::items_dto::{ContentHash, ItemRecord, OwnerKind};
use crate::scan::library::ScanSettings;
use crate::scan::parse_cache::SaveCache;
use crate::scan::search_index::IndexedItem;
use crate::scan::snapshot::{Snapshot, scan_saves};
use crate::scan::stash_scan::StashChronicle;
use crate::scan::{Languages, MiscItems};
use crate::testing::clock::FakeClock;
use crate::testing::collection_store::FakeCollectionStore;
use crate::testing::dated_collection_store::FakeDatedCollectionStore;
use crate::testing::log_capture::captured;
use crate::testing::save_store::{FakeStore, SAVES, WAIT};
use crate::time::timestamp::Timestamp;
use d2r_game_data::game_kind::GameKind;

/// 2026-01-01T00:00:00Z, in minutes since 1970.
pub(super) const NEW_YEAR_MINUTES: u32 = 29_453_760;

/// The instant of the start in the tests.
pub(super) const NOW: i64 = 1_800_000_000_000;

pub(super) const WARLOCK: GameMode = GameMode::new(Warlock, false);
pub(super) const WARLOCK_HC: GameMode = GameMode::new(Warlock, true);
pub(super) const EXPANSION: GameMode = GameMode::new(Expansion, false);
const EXPANSION_HC: GameMode = GameMode::new(Expansion, true);

/// A clock always at [`NOW`].
pub(super) fn clock() -> FakeClock {
    FakeClock::new(NOW, 0)
}

/// Records the scan of `snapshot` in `store`, where the collections it starts are taken
/// over; what it logged.
fn take_over(store: &dyn CollectionStore, snapshot: &Snapshot) -> Vec<(Level, String)> {
    let service = CollectionService {
        store,
        dated: &FakeDatedCollectionStore::default(),
        clock: &clock(),
        known: &Mutex::default(),
        dated_collections: true,
    };
    captured(|| service.record_scan(snapshot)).1
}

/// The log of the take-over of the global collection of `mode`, with its counts.
fn started_with(mode: GameMode, from_chronicle: usize, found_before: usize) -> (Level, String) {
    (
        Level::INFO,
        format!(
            "Global collection of {mode} started by take-over: {from_chronicle} finds from the \
             Chronicle, {found_before} found before"
        ),
    )
}

/// The item of code `code`, described in English.
pub(super) fn described(code: &str) -> DescribedItem {
    ItemDescriber::game(GameKind::Warlock).describe_item(
        &Item {
            code: code.to_owned(),
            ..Item::new(0)
        },
        1,
        Language::En,
    )
}

/// The unique `id`, on the base `code`.
pub(super) fn unique(id: i32, code: &str) -> DescribedItem {
    DescribedItem {
        unique_id: Some(id),
        ..described(code)
    }
}

/// The set item `id`, on the base `code`.
pub(super) fn set_item(id: i32, code: &str) -> DescribedItem {
    DescribedItem {
        set_item_id: Some(id),
        ..described(code)
    }
}

/// The runeword `name` (in English) on the base `code`.
pub(super) fn runeword(name: &str, code: &str) -> DescribedItem {
    DescribedItem {
        runeword: true,
        name: name.to_owned(),
        ..described(code)
    }
}

/// `item` holding `socketed`.
pub(super) fn socketed(item: DescribedItem, socketed: Vec<DescribedItem>) -> DescribedItem {
    DescribedItem { socketed, ..item }
}

/// The item `item`, number `n` of the owner `owner_id` (a character), lying at `location`.
pub(super) fn held(
    owner_id: &str,
    n: usize,
    location: Location,
    item: DescribedItem,
) -> IndexedItem {
    let (folder, owner_name) = owner_id.split_once('/').expect("an owner identifier");
    IndexedItem::new(ItemRecord {
        id: format!("{owner_id}#{n}"),
        item,
        owner_type: OwnerKind::Character,
        owner_id: owner_id.to_owned(),
        owner_name: owner_name.to_owned(),
        owner_class: Some("Warlock".to_owned()),
        owner_class_id: Some(7),
        folder: folder.to_owned(),
        archived: !folder.is_empty(),
        location,
        location_label: String::new(),
        x: 0,
        y: 0,
        content_hash: ContentHash(0),
        compact: false,
        duplicate_id: false,
    })
}

/// A find of the Chronicle.
pub(super) fn find(id: u32, source: u16, minutes: u32) -> ChronicleFind {
    ChronicleFind {
        id,
        source,
        minutes,
    }
}

/// The Chronicle of the stash `stash_id`.
pub(super) fn chronicle_of(
    stash_id: &str,
    chronicle: Result<Chronicle, ReadError>,
) -> StashChronicle {
    StashChronicle {
        stash_id: stash_id.to_owned(),
        chronicle,
    }
}

/// A snapshot of the mode `mode` in English, holding `items` and `chronicles`.
pub(in crate::collection) fn snapshot(
    mode: GameMode,
    items: Vec<IndexedItem>,
    chronicles: Vec<StashChronicle>,
) -> Snapshot {
    Snapshot {
        scanned_at: Timestamp::from_millis(0),
        fingerprint: 0,
        root: PathBuf::from("saves"),
        languages: Languages {
            ui: Language::En,
            items: Language::En,
        },
        misc_items: MiscItems::Hidden,
        game_mode: mode,
        game_modes: vec![mode],
        root_exists: true,
        folders: Vec::new(),
        characters: Vec::new(),
        stashes: Vec::new(),
        chronicles,
        items,
        hidden_cells: HashMap::new(),
        hidden_items: HashMap::new(),
        inventory_carry_conflicts: HashMap::new(),
        experiences: HashMap::new(),
        stats: HashMap::new(),
        mercenary_stats: HashMap::new(),
        mercenaries: HashMap::new(),
        quests: HashMap::new(),
        skills: HashMap::new(),
        auras: HashMap::new(),
        read_characters: HashMap::new(),
        signatures: Vec::new(),
        item_keys: ItemKeys::default(),
        other_modes: Vec::new(),
        identities: ItemIdentities::default(),
    }
}

/// The identifier of the name of the runeword of key `key`, in the catalogue of Reign of the
/// Warlock.
pub(super) fn name_id(key: &str) -> u32 {
    match &Catalogue::game(Warlock)
        .entry(key)
        .expect("a runeword")
        .kind
    {
        EntryKind::Runeword { name_id, .. } => u32::try_from(*name_id).expect("a small id"),
        kind => panic!("not a runeword: {kind:?}"),
    }
}

/// The Chronicle of the tests: Civerb's Ward, Mindrend and the runeword Authority.
pub(super) fn chronicle() -> Chronicle {
    Chronicle {
        set_items: vec![find(0, 0, NEW_YEAR_MINUTES)],
        uniques: vec![find(3, 517, NEW_YEAR_MINUTES + 90)],
        runewords: vec![find(
            name_id("runeword:authority"),
            0,
            NEW_YEAR_MINUTES + 120,
        )],
    }
}

/// A Reign of the Warlock snapshot: the Chronicle of the tests, and Mindrend (in it) and a
/// Zod rune held.
pub(super) fn warlock_snapshot() -> Snapshot {
    snapshot(
        WARLOCK,
        vec![
            held("/Azula", 0, Location::Inventory, unique(3, "mpi")),
            held("/Azula", 1, Location::Inventory, described("r33")),
        ],
        vec![chronicle_of(
            "/ModernSharedStashSoftCoreV2.d2i",
            Ok(chronicle()),
        )],
    )
}

/// The finds of `collection`, by key.
pub(super) fn finds(collection: &Collection) -> Vec<(String, Find)> {
    collection
        .finds()
        .map(|(key, find)| (key.to_owned(), *find))
        .collect()
}

/// A find taken over, never a novelty.
fn taken_over(found_at: Timestamp, origin: Origin) -> Find {
    Find {
        found_at,
        origin,
        novelty: false,
    }
}

/// A find of the Chronicle, dated `minutes`, from `source`.
fn from_chronicle(minutes: u32, source: u16) -> Find {
    taken_over(
        chronicle_date(minutes),
        Origin::Chronicle {
            source: std::num::NonZeroU16::new(source),
        },
    )
}

/// A find seen by the scan of the take-over.
fn seen_by_the_take_over() -> Find {
    taken_over(Timestamp::from_millis(NOW), Origin::FoundBefore)
}

pub(super) fn pair(key: &str, find: Find) -> (String, Find) {
    (key.to_owned(), find)
}

#[tag(unit)]
#[test]
fn the_take_over_records_the_chronicle_with_its_dates_and_sources_then_what_the_scan_sees() {
    let store = FakeCollectionStore::default();
    assert_eq!(
        take_over(&store, &warlock_snapshot()),
        [started_with(WARLOCK, 3, 1)]
    );
    let collection = store.collection(WARLOCK).expect("started");
    assert_eq!(collection.started_at(), Timestamp::from_millis(NOW));
    assert_eq!(
        finds(&collection),
        [
            pair("rune:r33", seen_by_the_take_over()),
            pair(
                "runeword:authority",
                from_chronicle(NEW_YEAR_MINUTES + 120, 0)
            ),
            pair("set:0", from_chronicle(NEW_YEAR_MINUTES, 0)),
            // held too, but the Chronicle comes first and is never replaced
            pair("unique:3", from_chronicle(NEW_YEAR_MINUTES + 90, 517)),
        ]
    );
    assert_eq!(collection.novelties(Catalogue::game(Warlock)), 0);
}

#[tag(unit)]
#[test]
fn every_item_of_the_scan_counts_wherever_it_lies_socketed_ones_included() {
    let store = FakeCollectionStore::default();
    let items = vec![
        held("/Azula", 0, Location::Equipped(4), unique(3, "mpi")),
        held("Mules/MuleRunes", 1, Location::Cube, described("r30")),
        held(
            "/Azula",
            2,
            Location::Mercenary,
            socketed(
                runeword("Spirit", "crs"),
                vec![described("r07"), described("r10")],
            ),
        ),
        held(
            "/ModernShared.d2i",
            3,
            Location::StashRunes,
            described("r31"),
        ),
        held(
            "/Azula",
            4,
            Location::StashTab(2),
            socketed(described("cap"), vec![unique(392, "jew")]),
        ),
        held("/Azula", 5, Location::Belt, set_item(0, "lrg")),
        // seen twice: counted once
        held("/Lydia", 6, Location::Inventory, described("r30")),
    ];
    assert_eq!(
        take_over(&store, &snapshot(WARLOCK, items, Vec::new())),
        [started_with(WARLOCK, 0, 8)]
    );
    let keys: Vec<String> = finds(&store.collection(WARLOCK).expect("started"))
        .into_iter()
        .map(|(key, find)| {
            assert_eq!(find, seen_by_the_take_over(), "{key}");
            key
        })
        .collect();
    assert_eq!(
        keys,
        [
            "rune:r07",
            "rune:r10",
            "rune:r30",
            "rune:r31",
            "runeword:spirit",
            "set:0",
            "unique:3",
            "unique:392",
        ]
    );
}

#[tag(unit)]
#[test]
fn what_the_catalogue_of_the_mode_does_not_hold_is_ignored() {
    let store = FakeCollectionStore::default();
    let items = vec![
        // a normal sword, and a unique of Reign of the Warlock in the Expansion
        held("/Azula", 0, Location::Inventory, described("crs")),
        held("/Azula", 1, Location::Inventory, unique(408, "mpi")),
        held("/Azula", 2, Location::Inventory, described("r01")),
    ];
    assert_eq!(
        take_over(&store, &snapshot(EXPANSION, items, Vec::new())),
        [started_with(EXPANSION, 0, 1)]
    );
    let keys: Vec<String> = finds(&store.collection(EXPANSION).expect("started"))
        .into_iter()
        .map(|(key, _)| key)
        .collect();
    assert_eq!(keys, ["rune:r01"]);
}

#[tag(unit)]
#[test]
fn a_find_of_the_chronicle_outside_the_catalogue_is_ignored_and_counted_in_the_logs() {
    let store = FakeCollectionStore::default();
    let chronicle = Chronicle {
        set_items: vec![find(9999, 0, NEW_YEAR_MINUTES)],
        // an original Cold Rupture, which only the catalogue of the Expansion holds
        uniques: vec![find(401, 3, NEW_YEAR_MINUTES), find(3, 3, NEW_YEAR_MINUTES)],
        runewords: vec![find(1, 0, NEW_YEAR_MINUTES)],
    };
    let snapshot = snapshot(
        WARLOCK,
        Vec::new(),
        vec![chronicle_of("/ModernShared.d2i", Ok(chronicle))],
    );
    assert_eq!(
        take_over(&store, &snapshot),
        [
            (
                Level::DEBUG,
                "3 finds of the Chronicle of /ModernShared.d2i are not in the catalogue of \
                 Reign of the Warlock, softcore, ignored"
                    .to_owned()
            ),
            started_with(WARLOCK, 1, 0),
        ]
    );
    let logged = take_over(&FakeCollectionStore::default(), &warlock_snapshot());
    assert!(
        logged.iter().all(|(level, _)| *level != Level::DEBUG),
        "{logged:?}"
    );
}

#[tag(unit)]
#[test]
fn a_chronicle_found_twice_counts_each_entry_once() {
    let store = FakeCollectionStore::default();
    let snapshot = snapshot(
        WARLOCK,
        Vec::new(),
        vec![
            chronicle_of("/ModernShared.d2i", Ok(chronicle())),
            chronicle_of("/ModernSharedCopy.d2i", Ok(chronicle())),
        ],
    );
    assert_eq!(take_over(&store, &snapshot), [started_with(WARLOCK, 3, 0)]);
}

#[tag(unit)]
#[test]
fn an_unreadable_chronicle_is_logged_and_the_take_over_goes_on_with_the_scan() {
    let store = FakeCollectionStore::default();
    let error = ReadError::EndOfFile { bit: 80 };
    let snapshot = snapshot(
        WARLOCK,
        vec![held("/Azula", 0, Location::Inventory, unique(3, "mpi"))],
        vec![chronicle_of("/ModernShared.d2i", Err(error.clone()))],
    );
    assert_eq!(
        take_over(&store, &snapshot),
        [
            (
                Level::WARN,
                format!(
                    "The Chronicle of /ModernShared.d2i cannot be read, the take-over goes on \
                     with the scan alone: {error}"
                )
            ),
            started_with(WARLOCK, 0, 1),
        ]
    );
}

#[tag(unit)]
#[test]
fn an_unreadable_collection_is_never_taken_over_nor_overwritten() {
    let store = FakeCollectionStore::default().unreadable(WARLOCK, "bad json");
    assert_eq!(take_over(&store, &warlock_snapshot()), []);
    assert_eq!(store.collection(WARLOCK), None);
    assert_eq!(store.writes(), 0);
}

#[tag(unit)]
#[test]
fn each_mode_takes_over_its_own_collection_only() {
    let hardcore = Collection::start(Timestamp::from_millis(5));
    let store = FakeCollectionStore::default().with_collection(WARLOCK_HC, hardcore.clone());
    take_over(&store, &warlock_snapshot());
    assert_eq!(store.collection(WARLOCK_HC), Some(hardcore));
    assert_eq!(store.collection(EXPANSION_HC), None);
    assert_eq!(
        store
            .collection(WARLOCK)
            .map(|collection| collection.finds().count()),
        Some(4)
    );
}

/// A store whose first write waits, once inside, for the test to release it.
struct GatedStore {
    store: FakeCollectionStore,
    gate: Mutex<Option<(mpsc::Sender<()>, mpsc::Receiver<()>)>>,
}

impl CollectionStore for GatedStore {
    fn load(&self, mode: GameMode) -> LoadedCollection {
        self.store.load(mode)
    }

    fn save(&self, mode: GameMode, collection: &Collection) -> io::Result<()> {
        let gate = self.gate.lock().expect("gate").take();
        if let Some((inside, released)) = gate {
            inside.send(()).expect("inside");
            let _ = released.recv_timeout(WAIT);
        }
        self.store.save(mode, collection)
    }
}

#[tag(unit)]
#[test]
fn two_scans_never_take_over_the_same_collection_twice() {
    let (inside, saving) = mpsc::channel();
    let (release, released) = mpsc::channel();
    let store = GatedStore {
        store: FakeCollectionStore::default(),
        gate: Mutex::new(Some((inside, released))),
    };
    let known = Mutex::default();
    let clock = clock();
    let snapshot = warlock_snapshot();
    let scan = || {
        CollectionService {
            store: &store,
            dated: &FakeDatedCollectionStore::default(),
            clock: &clock,
            known: &known,
            dated_collections: true,
        }
        .record_scan(&snapshot);
    };
    thread::scope(|scope| {
        let first = scope.spawn(scan);
        saving.recv_timeout(WAIT).expect("saving");
        let second = scope.spawn(scan);
        // the second scan cannot read the collection while the first may still write it
        thread::sleep(Duration::from_millis(200));
        assert!(!second.is_finished());
        release.send(()).expect("release");
        first.join().expect("first");
        second.join().expect("second");
    });
    // taken over once; the second scan saw nothing new
    assert_eq!(store.store.writes(), 1);
}

/// The reference saves, all in the saves folder.
pub(super) fn reference_saves() -> FakeStore {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/saves");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&folder)
        .expect("reference saves")
        .map(|entry| entry.expect("a reference save").path())
        .collect();
    files.sort();
    files
        .into_iter()
        .fold(FakeStore::new(&[], &[]), |store, file| {
            let name = file
                .file_name()
                .expect("a file name")
                .to_string_lossy()
                .into_owned();
            store.with_file(&name, Ok(std::fs::read(&file).expect("readable")), 1)
        })
}

/// The reference saves scanned in the mode `mode`, their miscellaneous items `misc_items`.
pub(super) fn reference_snapshot(
    store: &FakeStore,
    mode: GameMode,
    misc_items: MiscItems,
) -> Snapshot {
    reference_snapshot_in(store, mode, misc_items, Language::En)
}

/// The same as [`reference_snapshot`], the items described in `language`, the interface in
/// English.
pub(super) fn reference_snapshot_in(
    store: &FakeStore,
    mode: GameMode,
    misc_items: MiscItems,
    language: Language,
) -> Snapshot {
    scan_saves(
        store,
        &FakeClock::new(0, 0),
        &ScanSettings {
            saves_dir: PathBuf::from(SAVES),
            languages: Languages {
                ui: Language::En,
                items: language,
            },
            misc_items,
            game_mode: mode,
        },
        &mut SaveCache::default(),
    )
}

/// The take-over of the reference saves shown in the mode `mode`, their miscellaneous items
/// `misc_items`: what it logged and the collection of each mode it wrote.
fn reference_take_over(
    mode: GameMode,
    misc_items: MiscItems,
) -> (Vec<(Level, String)>, Vec<Option<Collection>>) {
    let saves = reference_saves();
    let snapshot = reference_snapshot(&saves, mode, misc_items);
    assert_eq!(snapshot.game_mode, mode);
    let store = FakeCollectionStore::default();
    let logged = take_over(&store, &snapshot);
    let collections = GameMode::ALL.map(|mode| store.collection(mode)).to_vec();
    (logged, collections)
}

#[tag(integration)]
#[test]
fn the_take_over_of_the_reference_saves_gives_their_chronicle_then_what_their_characters_hold() {
    let (logged, collections) = reference_take_over(WARLOCK, MiscItems::Hidden);
    // the 126 set items, 363 uniques and 20 runewords of the Chronicle all are in the
    // catalogue; the scan sees 241 entries of it, 190 of them already in the Chronicle
    assert!(
        logged.contains(&started_with(WARLOCK, 509, 51)),
        "{logged:?}"
    );
    let collection = store_of(&collections, WARLOCK);
    assert_eq!(collection.finds().count(), 560);
    // found before: every rune (the Chronicle holds none), 8 runewords, 2 set items and
    // 8 uniques
    let mut found_before: HashMap<&str, usize> = HashMap::new();
    for (key, find) in collection.finds() {
        if find.origin == Origin::FoundBefore {
            let category = key.split_once(':').expect("a key").0;
            *found_before.entry(category).or_default() += 1;
        }
    }
    assert_eq!(
        found_before,
        HashMap::from([("rune", 33), ("runeword", 8), ("set", 2), ("unique", 8)])
    );
    assert_eq!(
        collection.find("unique:436"),
        Some(&seen_by_the_take_over())
    );
    // the miscellaneous items shown change nothing
    assert_eq!(
        reference_take_over(WARLOCK, MiscItems::Listed),
        (logged, collections)
    );
}

/// The collection of `mode` among `collections`, in the order of [`GameMode::ALL`].
fn store_of(collections: &[Option<Collection>], mode: GameMode) -> &Collection {
    let index = GameMode::ALL
        .iter()
        .position(|each| *each == mode)
        .expect("a mode");
    collections[index].as_ref().expect("started")
}

#[tag(integration)]
#[test]
fn the_other_reference_modes_have_neither_a_chronicle_find_nor_an_entry_held() {
    // the hardcore stash of Reign of the Warlock has an empty Chronicle, the stashes of the
    // Expansion none, and their characters hold nothing of the catalogue
    let saves = reference_saves();
    let chronicles = |mode| reference_snapshot(&saves, mode, MiscItems::Hidden).chronicles;
    assert_eq!(
        chronicles(WARLOCK_HC),
        [chronicle_of(
            "/ModernSharedStashHardCoreV2.d2i",
            Ok(Chronicle::default())
        )]
    );
    assert_eq!(chronicles(EXPANSION_HC), []);
    // shown or not, each mode of the saves is taken over with nothing
    for shown in [WARLOCK, WARLOCK_HC, EXPANSION, EXPANSION_HC] {
        let (logged, collections) = reference_take_over(shown, MiscItems::Hidden);
        for mode in [WARLOCK_HC, EXPANSION, EXPANSION_HC] {
            assert!(logged.contains(&started_with(mode, 0, 0)), "{shown} {mode}");
            assert_eq!(store_of(&collections, mode).finds().count(), 0, "{mode}");
        }
    }
}
