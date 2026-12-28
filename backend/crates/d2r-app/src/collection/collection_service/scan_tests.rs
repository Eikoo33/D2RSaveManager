//! The finds recorded after each scan, and the novelties.

use std::num::NonZeroU16;
use std::sync::Mutex;

use d2r_core::game_mode::GameMode;
use d2r_core::scan_labels::Location;
use d2r_save::chronicle::Chronicle;
use d2r_save::error::ReadError;
use d2r_test_tag::tag;
use tracing::Level;

use super::tests::{
    EXPANSION, NEW_YEAR_MINUTES, NOW, WARLOCK, WARLOCK_HC, chronicle_of, clock, described, find,
    finds, held, pair, snapshot, unique, warlock_snapshot,
};
use super::{CollectionError, CollectionService, KnownCollections};
use crate::collection::mode_collection::{Collection, Find, Origin, chronicle_date};
use crate::scan::snapshot::Snapshot;
use crate::testing::clock::FakeClock;
use crate::testing::collection_store::FakeCollectionStore;
use crate::testing::dated_collection_store::FakeDatedCollectionStore;
use crate::testing::log_capture::captured;
use crate::time::timestamp::Timestamp;

/// A minute after the start, then two: the ends of two scans.
pub(super) const FIRST_SCAN: i64 = NOW + 60_000;
pub(super) const SECOND_SCAN: i64 = NOW + 120_000;

/// The store of the collections, and what the services over it share.
pub(super) struct Fixture {
    pub(super) store: FakeCollectionStore,
    pub(super) dated: FakeDatedCollectionStore,
    clock: FakeClock,
    known: Mutex<KnownCollections>,
}

impl Fixture {
    /// The collections of `store`.
    pub(super) fn new(store: FakeCollectionStore) -> Self {
        Fixture {
            store,
            dated: FakeDatedCollectionStore::default(),
            clock: clock(),
            known: Mutex::default(),
        }
    }

    /// The collection of `mode` started at [`NOW`], empty.
    pub(super) fn started(mode: GameMode) -> Self {
        Self::new(FakeCollectionStore::default().with_collection(mode, started_now()))
    }

    fn service(&self) -> CollectionService<'_> {
        CollectionService {
            store: &self.store,
            dated: &self.dated,
            clock: &self.clock,
            known: &self.known,
            dated_collections: true,
        }
    }

    /// Records `snapshot`, what it logged.
    pub(super) fn scan(&self, snapshot: &Snapshot) -> Vec<(Level, String)> {
        captured(|| self.service().record_scan(snapshot)).1
    }

    /// The finds kept by the store for `mode`.
    pub(super) fn kept(&self, mode: GameMode) -> Vec<(String, Find)> {
        finds(&self.store.collection(mode).expect("started"))
    }
}

/// An empty collection started at [`NOW`].
pub(super) fn started_now() -> Collection {
    Collection::start(Timestamp::from_millis(NOW))
}

/// `snapshot`, its scan ended at `millis`.
pub(super) fn scanned_at(millis: i64, snapshot: Snapshot) -> Snapshot {
    Snapshot {
        scanned_at: Timestamp::from_millis(millis),
        ..snapshot
    }
}

/// An Expansion snapshot, softcore, ended at `millis`, holding the runes `codes`.
fn expansion_runes(millis: i64, codes: &[&str]) -> Snapshot {
    let items = codes
        .iter()
        .enumerate()
        .map(|(n, code)| held("/Azula", n, Location::Inventory, described(code)))
        .collect();
    scanned_at(millis, snapshot(EXPANSION, items, Vec::new()))
}

/// A find of a scan ended at `millis`, not seen yet.
pub(super) fn seen_by_a_scan(millis: i64) -> Find {
    Find {
        found_at: Timestamp::from_millis(millis),
        origin: Origin::Scan,
        novelty: true,
    }
}

/// A find of the Chronicle, dated `minutes`, from `source`, not seen yet.
pub(super) fn new_from_chronicle(minutes: u32, source: u16) -> Find {
    Find {
        found_at: chronicle_date(minutes),
        origin: Origin::Chronicle {
            source: NonZeroU16::new(source),
        },
        novelty: true,
    }
}

#[tag(unit)]
#[test]
fn a_scan_records_each_entry_seen_for_the_first_time_as_a_novelty_dated_by_the_scan() {
    let fixture = Fixture::started(EXPANSION);
    let items = vec![
        held("/Azula", 0, Location::Inventory, described("r01")),
        held("/Azula", 1, Location::Cube, unique(3, "mpi")),
    ];
    let logged = fixture.scan(&scanned_at(
        FIRST_SCAN,
        snapshot(EXPANSION, items, Vec::new()),
    ));
    assert_eq!(
        fixture.kept(EXPANSION),
        [
            pair("rune:r01", seen_by_a_scan(FIRST_SCAN)),
            pair("unique:3", seen_by_a_scan(FIRST_SCAN)),
        ]
    );
    assert_eq!(fixture.store.writes(), 1);
    assert_eq!(
        logged,
        [(
            Level::INFO,
            "Collection of Expansion, softcore: 2 new finds, 0 updated from the Chronicle"
                .to_owned()
        )]
    );
}

#[tag(unit)]
#[test]
fn an_item_found_between_two_scans_is_recorded_and_one_gone_stays_found() {
    let fixture = Fixture::started(EXPANSION);
    fixture.scan(&expansion_runes(FIRST_SCAN, &["r01"]));
    fixture.scan(&expansion_runes(SECOND_SCAN, &["r02"]));
    assert_eq!(
        fixture.kept(EXPANSION),
        [
            pair("rune:r01", seen_by_a_scan(FIRST_SCAN)),
            pair("rune:r02", seen_by_a_scan(SECOND_SCAN)),
        ]
    );
    assert_eq!(fixture.store.writes(), 2);
}

#[tag(unit)]
#[test]
fn a_scan_that_finds_nothing_new_writes_nothing_logs_nothing_and_reads_the_store_once() {
    let fixture = Fixture::started(EXPANSION);
    fixture.scan(&expansion_runes(FIRST_SCAN, &["r01"]));
    let logged = fixture.scan(&expansion_runes(SECOND_SCAN, &["r01", "crs"]));
    assert_eq!(logged, []);
    assert_eq!(
        fixture.kept(EXPANSION),
        [pair("rune:r01", seen_by_a_scan(FIRST_SCAN))]
    );
    assert_eq!(fixture.store.writes(), 1);
    assert_eq!(fixture.store.loads(), 1);
}

#[tag(unit)]
#[test]
fn in_reign_of_the_warlock_the_chronicle_comes_first_then_the_items_of_the_scan() {
    let fixture = Fixture::started(WARLOCK);
    let logged = fixture.scan(&scanned_at(FIRST_SCAN, warlock_snapshot()));
    assert_eq!(
        fixture.kept(WARLOCK),
        [
            pair("rune:r33", seen_by_a_scan(FIRST_SCAN)),
            pair(
                "runeword:authority",
                new_from_chronicle(NEW_YEAR_MINUTES + 120, 0)
            ),
            pair("set:0", new_from_chronicle(NEW_YEAR_MINUTES, 0)),
            // held too, but the Chronicle comes first
            pair("unique:3", new_from_chronicle(NEW_YEAR_MINUTES + 90, 517)),
        ]
    );
    assert_eq!(
        logged,
        [(
            Level::INFO,
            "Collection of Reign of the Warlock, softcore: 4 new finds, 0 updated from the \
             Chronicle"
                .to_owned()
        )]
    );
}

#[tag(unit)]
#[test]
fn a_find_of_a_scan_later_given_by_the_chronicle_takes_its_date_and_source() {
    let fixture = Fixture::started(WARLOCK);
    let held_only = snapshot(
        WARLOCK,
        vec![held("/Azula", 0, Location::Inventory, unique(3, "mpi"))],
        Vec::new(),
    );
    fixture.scan(&scanned_at(FIRST_SCAN, held_only));
    assert_eq!(
        fixture.kept(WARLOCK),
        [pair("unique:3", seen_by_a_scan(FIRST_SCAN))]
    );
    let logged = fixture.scan(&scanned_at(SECOND_SCAN, warlock_snapshot()));
    assert_eq!(
        fixture.kept(WARLOCK)[3],
        pair("unique:3", new_from_chronicle(NEW_YEAR_MINUTES + 90, 517))
    );
    assert_eq!(
        logged,
        [(
            Level::INFO,
            "Collection of Reign of the Warlock, softcore: 3 new finds, 1 updated from the \
             Chronicle"
                .to_owned()
        )]
    );
    assert_eq!(fixture.store.writes(), 2);
}

#[tag(unit)]
#[test]
fn a_chronicle_that_only_updates_finds_is_written_and_logged() {
    let fixture = Fixture::started(WARLOCK);
    let held_only = snapshot(
        WARLOCK,
        vec![held("/Azula", 0, Location::Inventory, unique(3, "mpi"))],
        Vec::new(),
    );
    fixture.scan(&scanned_at(FIRST_SCAN, held_only));
    let mindrend = Chronicle {
        uniques: vec![find(3, 517, NEW_YEAR_MINUTES + 90)],
        ..Chronicle::default()
    };
    let chronicle_only = snapshot(
        WARLOCK,
        Vec::new(),
        vec![chronicle_of("/ModernShared.d2i", Ok(mindrend))],
    );
    let logged = fixture.scan(&scanned_at(SECOND_SCAN, chronicle_only));
    assert_eq!(
        fixture.kept(WARLOCK),
        [pair(
            "unique:3",
            new_from_chronicle(NEW_YEAR_MINUTES + 90, 517)
        )]
    );
    assert_eq!(fixture.store.writes(), 2);
    assert_eq!(
        logged,
        [(
            Level::INFO,
            "Collection of Reign of the Warlock, softcore: 0 new finds, 1 updated from the \
             Chronicle"
                .to_owned()
        )]
    );
}

#[tag(unit)]
#[test]
fn an_unreadable_chronicle_leaves_the_items_of_the_scan_recorded() {
    let fixture = Fixture::started(WARLOCK);
    let error = ReadError::EndOfFile { bit: 80 };
    let unreadable = snapshot(
        WARLOCK,
        vec![held("/Azula", 0, Location::Inventory, unique(3, "mpi"))],
        vec![chronicle_of("/ModernShared.d2i", Err(error.clone()))],
    );
    let logged = fixture.scan(&scanned_at(FIRST_SCAN, unreadable));
    assert_eq!(
        fixture.kept(WARLOCK),
        [pair("unique:3", seen_by_a_scan(FIRST_SCAN))]
    );
    assert_eq!(
        logged[0],
        (
            Level::DEBUG,
            format!(
                "The Chronicle of /ModernShared.d2i cannot be read, the scan records the items \
                 alone: {error}"
            )
        )
    );
}

#[tag(unit)]
#[test]
fn the_items_of_the_mode_shown_are_recorded_in_its_collection_only() {
    let hardcore = Collection::start(Timestamp::from_millis(5));
    let fixture = Fixture::new(
        FakeCollectionStore::default()
            .with_collection(WARLOCK, started_now())
            .with_collection(WARLOCK_HC, hardcore.clone()),
    );
    fixture.scan(&scanned_at(FIRST_SCAN, warlock_snapshot()));
    assert_eq!(fixture.kept(WARLOCK).len(), 4);
    assert_eq!(fixture.store.collection(WARLOCK_HC), Some(hardcore));
    assert_eq!(fixture.store.collection(EXPANSION), None);
}

#[tag(unit)]
#[test]
fn a_collection_forgotten_is_read_again_from_its_store_the_others_are_not() {
    let fixture = Fixture::started(EXPANSION);
    let service = fixture.service();
    let _ = (service.novelties(EXPANSION), service.novelties(WARLOCK));
    fixture.known.lock().expect("known").forget(EXPANSION);
    let _ = (service.novelties(EXPANSION), service.novelties(WARLOCK));
    assert_eq!(fixture.store.loads(), 3);
}

#[tag(unit)]
#[test]
fn the_first_scan_that_sees_saves_of_a_mode_starts_its_collection_by_take_over() {
    let fixture = Fixture::new(FakeCollectionStore::default());
    let logged = fixture.scan(&expansion_runes(FIRST_SCAN, &["r01"]));
    assert_eq!(
        logged,
        [(
            Level::INFO,
            "Global collection of Expansion, softcore started by take-over: 0 finds from the \
             Chronicle, 1 found before"
                .to_owned()
        )]
    );
    let started = fixture.store.collection(EXPANSION).expect("started");
    assert_eq!(started.started_at(), Timestamp::from_millis(NOW));
    // found before the start: no novelty
    assert_eq!(
        finds(&started),
        [pair(
            "rune:r01",
            Find {
                found_at: Timestamp::from_millis(NOW),
                origin: Origin::FoundBefore,
                novelty: false,
            }
        )]
    );
    assert_eq!(fixture.service().novelties(EXPANSION), 0);
    // every save was read: the numbers of the runes are kept from the start
    assert_eq!(
        started
            .rune_counts()
            .map(|counts| counts.counts().collect::<Vec<_>>()),
        Some(vec![("r01", 1)])
    );
    assert_eq!(fixture.store.writes(), 1);
    // the next scan records what it sees for the first time
    fixture.scan(&expansion_runes(SECOND_SCAN, &["r01", "r02"]));
    assert_eq!(
        fixture.kept(EXPANSION)[1],
        pair("rune:r02", seen_by_a_scan(SECOND_SCAN))
    );
    assert_eq!(fixture.store.loads(), 1);
}

#[tag(unit)]
#[test]
fn an_unreadable_collection_records_nothing_and_is_read_once() {
    let fixture = Fixture::new(
        FakeCollectionStore::default()
            .with_collection(EXPANSION, started_now())
            .unreadable(EXPANSION, "bad json"),
    );
    let logged = fixture.scan(&expansion_runes(FIRST_SCAN, &["r01"]));
    fixture.scan(&expansion_runes(SECOND_SCAN, &["r02"]));
    assert_eq!(logged, []);
    assert_eq!(fixture.kept(EXPANSION), []);
    assert_eq!(fixture.store.writes(), 0);
    assert_eq!(fixture.store.loads(), 1);
    assert_eq!(fixture.service().novelties(EXPANSION), 0);
    assert_eq!(fixture.service().mark_seen(EXPANSION), Ok(0));
}

#[tag(unit)]
#[test]
fn finds_that_cannot_be_written_are_kept_and_written_at_the_next_scan() {
    let fixture = Fixture::new(
        FakeCollectionStore::default()
            .with_collection(EXPANSION, started_now())
            .unwritable(),
    );
    let logged = fixture.scan(&expansion_runes(FIRST_SCAN, &["r01"]));
    assert_eq!(
        logged,
        [
            (
                Level::INFO,
                "Collection of Expansion, softcore: 1 new finds, 0 updated from the Chronicle"
                    .to_owned()
            ),
            (
                Level::ERROR,
                "The collection of Expansion, softcore cannot be written: disk full".to_owned()
            ),
        ]
    );
    assert_eq!(fixture.kept(EXPANSION), []);
    assert_eq!(fixture.service().novelties(EXPANSION), 1);
    fixture.store.make_writable();
    // the rune is gone, but its find was kept to be written
    let logged = fixture.scan(&expansion_runes(SECOND_SCAN, &[]));
    assert_eq!(logged, []);
    assert_eq!(
        fixture.kept(EXPANSION),
        [pair("rune:r01", seen_by_a_scan(FIRST_SCAN))]
    );
    assert_eq!(fixture.store.writes(), 1);
    // written once: nothing more to write
    fixture.scan(&expansion_runes(SECOND_SCAN, &[]));
    assert_eq!(fixture.store.writes(), 1);
}

#[tag(unit)]
#[test]
fn a_write_that_keeps_failing_is_logged_as_an_error_once_per_streak() {
    let fixture = Fixture::new(
        FakeCollectionStore::default()
            .with_collection(EXPANSION, started_now())
            .unwritable(),
    );
    let failed = (
        Level::ERROR,
        "The collection of Expansion, softcore cannot be written: disk full".to_owned(),
    );
    let still_failing = (
        Level::DEBUG,
        "The collection of Expansion, softcore still cannot be written: disk full".to_owned(),
    );
    let new_finds = (
        Level::INFO,
        "Collection of Expansion, softcore: 1 new finds, 0 updated from the Chronicle".to_owned(),
    );
    let logged = fixture.scan(&expansion_runes(FIRST_SCAN, &["r01"]));
    assert_eq!(logged, [new_finds.clone(), failed.clone()]);
    // the disk still fails: each scan tries again, without a new error
    let logged = fixture.scan(&expansion_runes(SECOND_SCAN, &["r01", "r02"]));
    assert_eq!(logged, [new_finds.clone(), still_failing.clone()]);
    let logged = fixture.scan(&expansion_runes(SECOND_SCAN, &["r01", "r02"]));
    assert_eq!(logged, [still_failing]);
    // written again: the next failure starts a new streak
    fixture.store.make_writable();
    assert_eq!(fixture.scan(&expansion_runes(SECOND_SCAN, &[])), []);
    let _unwritable = fixture.store.clone().unwritable();
    let logged = fixture.scan(&expansion_runes(SECOND_SCAN, &["r03"]));
    assert_eq!(logged, [new_finds, failed]);
}

#[tag(unit)]
#[test]
fn the_novelties_are_counted_and_cleared_once_seen() {
    let fixture = Fixture::started(EXPANSION);
    fixture.scan(&expansion_runes(FIRST_SCAN, &["r01", "r02"]));
    let service = fixture.service();
    assert_eq!(service.novelties(EXPANSION), 2);
    let (cleared, logged) = captured(|| service.mark_seen(EXPANSION));
    assert_eq!(cleared, Ok(2));
    assert_eq!(
        logged,
        [(
            Level::DEBUG,
            "Collection of Expansion, softcore: 2 novelties seen".to_owned()
        )]
    );
    assert_eq!(service.novelties(EXPANSION), 0);
    assert_eq!(
        fixture.kept(EXPANSION),
        [
            pair(
                "rune:r01",
                Find {
                    novelty: false,
                    ..seen_by_a_scan(FIRST_SCAN)
                }
            ),
            pair(
                "rune:r02",
                Find {
                    novelty: false,
                    ..seen_by_a_scan(FIRST_SCAN)
                }
            ),
        ]
    );
    assert_eq!(fixture.store.writes(), 2);
    // nothing left to clear: nothing written
    let (cleared, logged) = captured(|| service.mark_seen(EXPANSION));
    assert_eq!((cleared, logged), (Ok(0), Vec::new()));
    assert_eq!(fixture.store.writes(), 2);
    // a new find after the user has seen the others
    fixture.scan(&expansion_runes(SECOND_SCAN, &["r01", "r03"]));
    assert_eq!(service.novelties(EXPANSION), 1);
}

#[tag(unit)]
#[test]
fn a_collection_not_started_has_no_novelty_to_clear() {
    let fixture = Fixture::new(FakeCollectionStore::default());
    assert_eq!(fixture.service().novelties(WARLOCK), 0);
    assert_eq!(fixture.service().mark_seen(WARLOCK), Ok(0));
    assert_eq!(fixture.store.writes(), 0);
    assert_eq!(fixture.store.loads(), 1);
}

#[tag(unit)]
#[test]
fn novelties_that_cannot_be_cleared_on_the_disk_stay_novelties() {
    let fixture = Fixture::started(EXPANSION);
    fixture.scan(&expansion_runes(FIRST_SCAN, &["r01"]));
    let _unwritable = fixture.store.clone().unwritable();
    let (cleared, logged) = captured(|| fixture.service().mark_seen(EXPANSION));
    assert_eq!(
        cleared,
        Err(CollectionError::Unwritable("disk full".to_owned()))
    );
    assert_eq!(
        logged,
        [(
            Level::ERROR,
            "The collection of Expansion, softcore cannot be written: disk full".to_owned()
        )]
    );
    assert_eq!(fixture.service().novelties(EXPANSION), 1);
    assert_eq!(fixture.store.writes(), 1);
}

#[tag(unit)]
#[test]
fn a_take_over_that_cannot_be_written_is_kept_and_written_at_the_next_scan() {
    let fixture = Fixture::new(FakeCollectionStore::default().unwritable());
    let logged = fixture.scan(&expansion_runes(FIRST_SCAN, &["r01"]));
    assert_eq!(
        logged[1],
        (
            Level::ERROR,
            "The collection of Expansion, softcore cannot be written: disk full".to_owned()
        )
    );
    assert_eq!(fixture.store.collection(EXPANSION), None);
    fixture.store.make_writable();
    // started once, in memory: the next scan records its novelty and writes the whole
    fixture.scan(&expansion_runes(SECOND_SCAN, &["r01", "r02"]));
    assert_eq!(
        fixture.kept(EXPANSION),
        [
            pair(
                "rune:r01",
                Find {
                    found_at: Timestamp::from_millis(NOW),
                    origin: Origin::FoundBefore,
                    novelty: false,
                }
            ),
            pair("rune:r02", seen_by_a_scan(SECOND_SCAN)),
        ]
    );
    assert_eq!(fixture.store.writes(), 1);
}

#[tag(unit)]
#[test]
fn a_find_the_catalogue_of_the_mode_no_longer_holds_stays_in_the_file_and_is_not_counted() {
    // an original Cold Rupture, recorded before the catalogue of Reign of the Warlock left it out
    let before = Find {
        found_at: Timestamp::from_millis(NOW),
        origin: Origin::Scan,
        novelty: false,
    };
    let fixture = Fixture::new(FakeCollectionStore::default().with_collection(
        WARLOCK,
        Collection::restore(
            Timestamp::from_millis(NOW),
            [("unique:401".to_owned(), before)].into(),
            None,
        ),
    ));
    let items = vec![
        held("/Azula", 0, Location::Inventory, unique(401, "cm3")),
        held("/Azula", 1, Location::Inventory, described("r01")),
    ];
    let scan = scanned_at(FIRST_SCAN, snapshot(WARLOCK, items, Vec::new()));
    fixture.scan(&scan);
    assert_eq!(
        fixture.kept(WARLOCK),
        [
            ("rune:r01".to_owned(), seen_by_a_scan(FIRST_SCAN)),
            ("unique:401".to_owned(), before),
        ]
    );
    assert_eq!(fixture.service().view(&scan).found, 1);
}
