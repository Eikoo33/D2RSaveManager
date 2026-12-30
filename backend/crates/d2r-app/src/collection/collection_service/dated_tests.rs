//! The dated collections: started for the mode shown, recorded at each scan, kept as trophies
//! once complete, deleted, and what the Collection tab reads of them.

use std::collections::BTreeMap;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use d2r_core::game_mode::GameMode;
use d2r_core::scan_labels::Location;
use d2r_test_tag::tag;
use tracing::Level;

use d2r_core::collection_catalogue::Catalogue;
use d2r_game_data::game_kind::GameKind;
use d2r_save::chronicle::Chronicle;
use d2r_save::error::ReadError;

use super::rune_tests::{character, shared_stash, unreadable};
use super::scan_tests::{FIRST_SCAN, SECOND_SCAN, scanned_at, seen_by_a_scan};
use super::tests::{
    EXPANSION, NOW, WARLOCK, chronicle_of, clock, described, find, held, snapshot, unique,
};
use super::{CollectionError, CollectionService, KnownCollections};
use crate::collection::collection_dto::CollectionState;
use crate::collection::dated_collection::{DatedCollection, Pause, SeenInMode};
use crate::collection::dated_collections_dto::{
    DatedCollectionDeleted, DatedCollectionState, DatedCollectionSummary, DatedCollections,
    TrophyEntry,
};
use crate::collection::dated_service::{
    DatedCollectionError, DatedDeleted, DatedOverview, DatedState, TrophySummary,
};
use crate::collection::dated_store::{DatedCollectionStore, LoadedDatedCollection};
use crate::collection::mode_collection::{
    Collection, Find, Origin, Recording, Sighting, chronicle_date,
};
use crate::collection::rune_counts::RuneCounts;
use crate::collection::start_snapshot::StartSnapshot;
use crate::collection::trophy::Trophy;
use crate::scan::item_identities::ItemIdentities;
use crate::scan::item_identities::SeenItem;
use crate::scan::item_identity::ItemIdentity;
use crate::scan::mode_entries::ModeEntries;
use crate::scan::snapshot::Snapshot;
use crate::testing::clock::FakeClock;
use crate::testing::collection_store::FakeCollectionStore;
use crate::testing::dated_collection_store::FakeDatedCollectionStore;
use crate::testing::log_capture::captured;
use crate::time::timestamp::Timestamp;

/// The stores of the collections, and what the services over them share.
struct Fixture {
    store: FakeCollectionStore,
    dated: FakeDatedCollectionStore,
    clock: FakeClock,
    known: Mutex<KnownCollections>,
}

impl Fixture {
    /// The dated collections of `dated`, no global collection.
    fn new(dated: FakeDatedCollectionStore) -> Self {
        Fixture {
            store: FakeCollectionStore::default(),
            dated,
            clock: clock(),
            known: Mutex::default(),
        }
    }

    /// The use cases, the dated collections on when `on`.
    fn service(&self, on: bool) -> CollectionService<'_> {
        CollectionService {
            store: &self.store,
            dated: &self.dated,
            clock: &self.clock,
            known: &self.known,
            dated_collections: on,
        }
    }
}

fn id(identifier: u32) -> ItemIdentity {
    ItemIdentity::Id(NonZeroU32::new(identifier).expect("not zero"))
}

/// The numbers `held`, by code.
fn counts(held: &[(&str, u64)]) -> RuneCounts {
    RuneCounts::restore(
        held.iter()
            .map(|(code, count)| ((*code).to_owned(), *count))
            .collect::<BTreeMap<_, _>>(),
    )
}

/// An Expansion snapshot, softcore, every save read: Azula holds Mindrend (identifier 1) and
/// two El runes; the identities of the mode are those of Mindrend and of a base (2).
fn expansion() -> Snapshot {
    Snapshot {
        characters: vec![character(None)],
        stashes: vec![shared_stash(None)],
        identities: ItemIdentities {
            all: vec![id(1), id(2)],
            held: vec![SeenItem {
                key: "unique:3",
                identity: id(1),
            }],
        },
        ..snapshot(
            EXPANSION,
            vec![
                held("/Azula", 0, Location::Inventory, unique(3, "mpi")),
                held("/Azula", 1, Location::Inventory, described("r01")),
                held("/Azula", 2, Location::Inventory, described("r01")),
            ],
            Vec::new(),
        )
    }
}

/// The dated collection of Expansion, softcore, started at [`NOW`] over [`expansion`].
fn started() -> DatedCollection {
    DatedCollection::start(
        Timestamp::from_millis(NOW),
        StartSnapshot::new([id(1), id(2)], counts(&[("r01", 2)])),
    )
}

fn info(text: &str) -> Vec<(Level, String)> {
    vec![(Level::INFO, text.to_owned())]
}

#[tag(unit)]
#[test]
fn a_dated_collection_starts_now_with_every_item_and_rune_of_the_mode_in_its_snapshot() {
    let fixture = Fixture::new(FakeDatedCollectionStore::default());
    let (started_at, logged) = captured(|| fixture.service(true).start_dated(&expansion()));
    assert_eq!(started_at, Ok(Timestamp::from_millis(NOW)));
    assert_eq!(
        fixture.dated.load_dated(EXPANSION),
        LoadedDatedCollection::Kept(started())
    );
    assert_eq!(
        logged,
        info("Dated collection of Expansion, softcore started: 2 items in its snapshot")
    );
    // the other modes have none
    assert_eq!(
        fixture.dated.load_dated(GameMode::default()),
        LoadedDatedCollection::Absent
    );
}

/// The refusal of the start of the dated collection of Expansion, softcore, as logged.
fn start_refused(reason: &str) -> Vec<(Level, String)> {
    info(&format!(
        "Start of a dated collection of Expansion, softcore refused: {reason}"
    ))
}

#[tag(unit)]
#[test]
fn no_dated_collection_starts_while_the_dated_collections_are_turned_off() {
    let fixture = Fixture::new(FakeDatedCollectionStore::default());
    let (refused, logged) = captured(|| fixture.service(false).start_dated(&expansion()));
    assert_eq!(refused, Err(DatedCollectionError::TurnedOff));
    assert_eq!(
        logged,
        start_refused("the dated collections are turned off")
    );
    assert_eq!(
        fixture.dated.load_dated(EXPANSION),
        LoadedDatedCollection::Absent
    );
}

#[tag(unit)]
#[test]
fn no_dated_collection_starts_while_one_is_in_progress_readable_or_not() {
    for dated in [
        FakeDatedCollectionStore::default().with_dated(EXPANSION, started()),
        FakeDatedCollectionStore::default().unreadable_dated(EXPANSION, "bad json"),
    ] {
        let fixture = Fixture::new(dated);
        let kept = fixture.dated.load_dated(EXPANSION);
        let (refused, logged) = captured(|| fixture.service(true).start_dated(&expansion()));
        assert_eq!(refused, Err(DatedCollectionError::InProgress));
        assert_eq!(logged, start_refused("a dated collection is in progress"));
        assert_eq!(fixture.dated.load_dated(EXPANSION), kept);
    }
}

#[tag(unit)]
#[test]
fn no_dated_collection_starts_while_a_complete_one_is_not_a_trophy_yet() {
    let fixture = Fixture::new(
        FakeDatedCollectionStore::default().with_dated(EXPANSION, complete(SECOND_SCAN)),
    );
    let kept = fixture.dated.load_dated(EXPANSION);
    let (refused, logged) = captured(|| fixture.service(true).start_dated(&expansion()));
    assert_eq!(refused, Err(DatedCollectionError::NotTrophyYet));
    assert_eq!(
        logged,
        start_refused("the dated collection is complete but not a trophy yet")
    );
    assert_eq!(fixture.dated.load_dated(EXPANSION), kept);
}

#[tag(unit)]
#[test]
fn no_dated_collection_starts_while_a_save_of_the_mode_cannot_be_read() {
    for (snapshot, save) in [
        (
            Snapshot {
                characters: vec![character(unreadable())],
                stashes: vec![shared_stash(unreadable())],
                ..expansion()
            },
            "Azula",
        ),
        (
            Snapshot {
                stashes: vec![shared_stash(unreadable())],
                ..expansion()
            },
            "SharedStashSoftCoreV2.d2i",
        ),
    ] {
        let fixture = Fixture::new(FakeDatedCollectionStore::default());
        let (refused, logged) = captured(|| fixture.service(true).start_dated(&snapshot));
        assert_eq!(
            refused,
            Err(DatedCollectionError::UnreadableSave {
                save: save.to_owned()
            })
        );
        assert_eq!(
            logged,
            start_refused(&format!("the save {save} cannot be read"))
        );
        assert_eq!(
            fixture.dated.load_dated(EXPANSION),
            LoadedDatedCollection::Absent
        );
    }
}

#[tag(unit)]
#[test]
fn an_unreadable_save_of_an_archive_folder_is_named_with_its_folder() {
    let mut archived = character(unreadable());
    archived.id = "Archive/Azula".to_owned();
    let snapshot = Snapshot {
        characters: vec![archived],
        ..expansion()
    };
    let fixture = Fixture::new(FakeDatedCollectionStore::default());
    assert_eq!(
        fixture.service(true).start_dated(&snapshot),
        Err(DatedCollectionError::UnreadableSave {
            save: "Archive/Azula".to_owned()
        })
    );
}

#[tag(unit)]
#[test]
fn no_dated_collection_starts_for_a_mode_without_saves() {
    let fixture = Fixture::new(FakeDatedCollectionStore::default());
    let snapshot = Snapshot {
        game_modes: vec![GameMode::default()],
        ..expansion()
    };
    let (refused, logged) = captured(|| fixture.service(true).start_dated(&snapshot));
    assert_eq!(refused, Err(DatedCollectionError::NoSaves));
    assert_eq!(logged, start_refused("the game mode has no save"));
    assert_eq!(
        fixture.dated.load_dated(EXPANSION),
        LoadedDatedCollection::Absent
    );
}

#[tag(unit)]
#[test]
fn a_dated_collection_that_cannot_be_written_is_not_started() {
    let fixture = Fixture::new(FakeDatedCollectionStore::default().unwritable());
    let (refused, logged) = captured(|| fixture.service(true).start_dated(&expansion()));
    let unwritable = Err(DatedCollectionError::Unwritable("disk full".to_owned()));
    assert_eq!(refused, unwritable);
    assert_eq!(
        logged,
        [(
            Level::ERROR,
            "The dated collection of Expansion, softcore cannot be written: disk full".to_owned()
        )]
    );
    // not kept in memory either: started again, it is written again
    assert_eq!(fixture.service(true).start_dated(&expansion()), unwritable);
}

impl Fixture {
    /// Records the scan of `snapshot`, the dated collections on when `on`; the lines it logged
    /// about the dated collections.
    fn scan(&self, snapshot: &Snapshot, on: bool) -> Vec<(Level, String)> {
        let (_, logged) = captured(|| self.service(on).record_scan(snapshot));
        logged
            .into_iter()
            .filter(|(_, line)| line.contains("dated collection") || line.starts_with("Dated"))
            .collect()
    }

    /// The dated collection the store keeps for `mode`.
    fn kept(&self, mode: GameMode) -> DatedCollection {
        match self.dated.load_dated(mode) {
            LoadedDatedCollection::Kept(dated) => dated,
            other => panic!("no dated collection: {other:?}"),
        }
    }
}

/// [`expansion`], its scan ended at `millis`, its complete items holding the entries `held`
/// with their identities.
fn expansion_holding(millis: i64, held: Vec<SeenItem<'static>>) -> Snapshot {
    let shown = expansion();
    Snapshot {
        identities: ItemIdentities {
            held,
            ..shown.identities.clone()
        },
        ..scanned_at(millis, shown)
    }
}

fn seen(key: &'static str, identifier: u32) -> SeenItem<'static> {
    SeenItem {
        key,
        identity: id(identifier),
    }
}

/// The finds of `dated`, by key.
fn finds(dated: &DatedCollection) -> Vec<(String, Find)> {
    super::tests::finds(dated.collection())
}

fn new_finds(count: usize) -> Vec<(Level, String)> {
    info(&format!(
        "Dated collection of Expansion, softcore: {count} new finds, 0 updated from the Chronicle"
    ))
}

#[tag(unit)]
#[test]
fn a_scan_records_in_the_dated_collection_only_the_items_not_held_at_its_start() {
    let fixture =
        Fixture::new(FakeDatedCollectionStore::default().with_dated(EXPANSION, started()));
    // Mindrend (1) was held at the start; the Stone of Jordan (5) is new
    let logged = fixture.scan(
        &expansion_holding(FIRST_SCAN, vec![seen("unique:3", 1), seen("unique:122", 5)]),
        true,
    );
    assert_eq!(
        finds(&fixture.kept(EXPANSION)),
        [("unique:122".to_owned(), seen_by_a_scan(FIRST_SCAN))]
    );
    assert_eq!(logged, new_finds(1));
    assert_eq!(fixture.dated.writes(), 1);
}

#[tag(unit)]
#[test]
fn a_scan_that_sees_nothing_new_writes_nothing() {
    let fixture =
        Fixture::new(FakeDatedCollectionStore::default().with_dated(EXPANSION, started()));
    let logged = fixture.scan(&scanned_at(FIRST_SCAN, expansion()), true);
    assert_eq!(logged, []);
    assert_eq!(fixture.dated.writes(), 0);
    assert_eq!(fixture.kept(EXPANSION), started());
}

/// The pause of the dated collection of Expansion, softcore, as logged.
fn paused_line() -> Vec<(Level, String)> {
    info(
        "Dated collection of Expansion, softcore paused: nothing found counts until the dated \
         collections are turned on again",
    )
}

#[tag(unit)]
#[test]
fn the_first_scan_with_the_setting_off_pauses_the_dated_collection() {
    let fixture =
        Fixture::new(FakeDatedCollectionStore::default().with_dated(EXPANSION, started()));
    let scan = expansion_holding(FIRST_SCAN, vec![seen("unique:122", 5)]);
    assert_eq!(fixture.scan(&scan, false), paused_line());
    let mut paused = started();
    paused.pause(Timestamp::from_millis(FIRST_SCAN));
    assert_eq!(fixture.kept(EXPANSION), paused);
    assert_eq!(fixture.dated.writes(), 1);
    // the global collection still records: it was taken over by this scan
    assert!(fixture.store.collection(EXPANSION).is_some());
    // the next scans with the setting off change nothing more
    let again = expansion_holding(SECOND_SCAN, vec![seen("unique:122", 5)]);
    assert_eq!(fixture.scan(&again, false), []);
    assert_eq!(fixture.dated.writes(), 1);
    assert_eq!(fixture.kept(EXPANSION), paused);
}

/// [`started`], paused by the scan ended at [`FIRST_SCAN`].
fn paused() -> DatedCollection {
    let mut paused = started();
    paused.pause(Timestamp::from_millis(FIRST_SCAN));
    paused
}

/// [`expansion`], its scan ended at `millis`, holding the Stone of Jordan (5) found while the
/// dated collection was paused.
fn found_in_the_pause(millis: i64) -> Snapshot {
    Snapshot {
        identities: ItemIdentities {
            all: vec![id(1), id(2), id(5)],
            held: vec![seen("unique:3", 1), seen("unique:122", 5)],
        },
        ..scanned_at(millis, expansion())
    }
}

#[tag(unit)]
#[test]
fn the_first_scan_with_the_setting_on_resumes_with_what_the_saves_hold() {
    let fixture = Fixture::new(FakeDatedCollectionStore::default().with_dated(EXPANSION, paused()));
    assert_eq!(
        fixture.scan(&found_in_the_pause(SECOND_SCAN), true),
        info("Dated collection of Expansion, softcore resumed: 1 items added to its snapshot")
    );
    let kept = fixture.kept(EXPANSION);
    assert!(!kept.paused());
    assert_eq!(
        kept.pauses(),
        [Pause {
            from: Timestamp::from_millis(FIRST_SCAN),
            to: Some(Timestamp::from_millis(SECOND_SCAN)),
        }]
    );
    assert!(kept.snapshot().holds(id(5)));
    assert_eq!(finds(&kept), []);
    assert_eq!(fixture.dated.writes(), 1);
    // found during the pause: never a find, though still held
    assert_eq!(
        fixture.scan(&found_in_the_pause(SECOND_SCAN + 60_000), true),
        []
    );
    assert_eq!(finds(&fixture.kept(EXPANSION)), []);
}

#[tag(unit)]
#[test]
fn the_runes_held_at_the_resume_are_the_numbers_kept() {
    let mut paused = two_ist();
    paused.pause(Timestamp::from_millis(FIRST_SCAN));
    let fixture = Fixture::new(FakeDatedCollectionStore::default().with_dated(EXPANSION, paused));
    // a Zod picked up during the pause
    let scan = runes_held(SECOND_SCAN, &["r24", "r24", "r33"]);
    fixture.scan(&scan, true);
    assert_eq!(
        fixture.kept(EXPANSION).collection().rune_counts(),
        Some(&counts(&[("r24", 2), ("r33", 1)]))
    );
    assert_eq!(
        fixture.scan(&scanned_at(SECOND_SCAN + 60_000, scan), true),
        []
    );
    assert_eq!(finds(&fixture.kept(EXPANSION)), []);
}

#[tag(unit)]
#[test]
fn the_resume_waits_for_a_scan_that_reads_every_save() {
    let fixture = Fixture::new(FakeDatedCollectionStore::default().with_dated(EXPANSION, paused()));
    let missed = Snapshot {
        stashes: vec![shared_stash(unreadable())],
        ..found_in_the_pause(SECOND_SCAN)
    };
    assert_eq!(
        fixture.scan(&missed, true),
        info(
            "Resume of the dated collection of Expansion, softcore postponed: a save of the \
             mode cannot be read"
        )
    );
    assert_eq!(fixture.kept(EXPANSION), paused());
    assert_eq!(fixture.dated.writes(), 0);
    // still missed: a debug line
    assert_eq!(
        fixture.scan(&missed, true),
        [(
            Level::DEBUG,
            "Resume of the dated collection of Expansion, softcore still postponed: a save of \
             the mode cannot be read"
                .to_owned()
        )]
    );
    // every save read: resumed, the Stone of Jordan joins the snapshot
    assert_eq!(
        fixture.scan(&found_in_the_pause(SECOND_SCAN + 60_000), true),
        info("Dated collection of Expansion, softcore resumed: 1 items added to its snapshot")
    );
    assert!(fixture.kept(EXPANSION).snapshot().holds(id(5)));
    // paused and missed again: postponed is logged as information again
    let fixture = Fixture::new(FakeDatedCollectionStore::default().with_dated(EXPANSION, paused()));
    fixture.scan(&missed, true);
    fixture.scan(&found_in_the_pause(SECOND_SCAN + 60_000), true);
    fixture.scan(&scanned_at(SECOND_SCAN + 120_000, expansion()), false);
    assert_eq!(
        fixture.scan(&scanned_at(SECOND_SCAN + 180_000, missed), true),
        info(
            "Resume of the dated collection of Expansion, softcore postponed: a save of the \
             mode cannot be read"
        )
    );
}

#[tag(unit)]
#[test]
fn a_mode_without_a_readable_dated_collection_records_nothing() {
    for dated in [
        FakeDatedCollectionStore::default(),
        FakeDatedCollectionStore::default().unreadable_dated(EXPANSION, "bad json"),
    ] {
        let fixture = Fixture::new(dated);
        let scan = expansion_holding(FIRST_SCAN, vec![seen("unique:122", 5)]);
        assert_eq!(fixture.scan(&scan, true), []);
        assert_eq!(fixture.dated.writes(), 0);
    }
}

#[tag(unit)]
#[test]
fn a_scan_records_in_the_dated_collection_of_a_mode_it_does_not_show() {
    let fixture =
        Fixture::new(FakeDatedCollectionStore::default().with_dated(EXPANSION, started()));
    let other = ModeEntries {
        identities: ItemIdentities {
            all: vec![id(1), id(5)],
            held: vec![seen("unique:3", 1), seen("unique:122", 5)],
        },
        ..ModeEntries::new(EXPANSION)
    };
    let scan = Snapshot {
        game_modes: vec![EXPANSION],
        other_modes: vec![other],
        ..scanned_at(FIRST_SCAN, snapshot(WARLOCK, Vec::new(), Vec::new()))
    };
    assert_eq!(fixture.scan(&scan, true), new_finds(1));
    assert_eq!(
        finds(&fixture.kept(EXPANSION)),
        [("unique:122".to_owned(), seen_by_a_scan(FIRST_SCAN))]
    );
}

/// The minutes of the Chronicle of [`NOW`], the start.
const START_MINUTES: u32 = 30_000_000;

#[tag(unit)]
#[test]
fn the_chronicle_finds_dated_from_the_start_enter_the_dated_collection() {
    let warlock = DatedCollection::start(
        Timestamp::from_millis(NOW),
        StartSnapshot::new([], RuneCounts::default()),
    );
    let fixture = Fixture::new(FakeDatedCollectionStore::default().with_dated(WARLOCK, warlock));
    let chronicle = Chronicle {
        set_items: vec![find(0, 0, START_MINUTES - 1)],
        uniques: vec![find(3, 517, START_MINUTES + 1)],
        // a find no entry holds
        runewords: vec![find(9999, 0, START_MINUTES + 1)],
    };
    let scan = scanned_at(
        FIRST_SCAN,
        snapshot(
            WARLOCK,
            Vec::new(),
            vec![
                chronicle_of("/ModernSharedStashSoftCoreV2.d2i", Ok(chronicle)),
                chronicle_of("/Other.d2i", Err(ReadError::EndOfFile { bit: 80 })),
            ],
        ),
    );
    let logged = fixture.scan(&scan, true);
    assert_eq!(
        finds(&fixture.kept(WARLOCK)),
        [(
            "unique:3".to_owned(),
            Find {
                found_at: chronicle_date(START_MINUTES + 1),
                origin: Origin::Chronicle {
                    source: std::num::NonZeroU16::new(517)
                },
                novelty: true,
            }
        )]
    );
    assert_eq!(
        logged,
        info(
            "Dated collection of Reign of the Warlock, softcore: 1 new finds, 0 updated from \
             the Chronicle"
        )
    );
}

#[tag(unit)]
#[test]
fn a_chronicle_find_that_dates_a_find_of_a_scan_is_logged_as_updated() {
    let mut warlock = DatedCollection::start(
        Timestamp::from_millis(NOW),
        StartSnapshot::new([], RuneCounts::default()),
    );
    warlock.record(
        &SeenInMode {
            at: Timestamp::from_millis(SECOND_SCAN),
            chronicle: &[],
            items: &[seen("unique:3", 7)],
            runes: None,
        },
        Catalogue::game(GameKind::Warlock),
    );
    let fixture = Fixture::new(FakeDatedCollectionStore::default().with_dated(WARLOCK, warlock));
    let chronicle = Chronicle {
        set_items: Vec::new(),
        uniques: vec![find(3, 517, START_MINUTES + 1)],
        runewords: Vec::new(),
    };
    let scan = scanned_at(
        SECOND_SCAN + 60_000,
        snapshot(
            WARLOCK,
            Vec::new(),
            vec![chronicle_of(
                "/ModernSharedStashSoftCoreV2.d2i",
                Ok(chronicle),
            )],
        ),
    );
    assert_eq!(
        fixture.scan(&scan, true),
        info(
            "Dated collection of Reign of the Warlock, softcore: 0 new finds, 1 updated from \
             the Chronicle"
        )
    );
}

/// The dated collection of Expansion, softcore, started at [`NOW`] holding two Ist.
fn two_ist() -> DatedCollection {
    DatedCollection::start(
        Timestamp::from_millis(NOW),
        StartSnapshot::new([id(1), id(2)], counts(&[("r24", 2)])),
    )
}

/// An Expansion snapshot ended at `millis`, every save read, where Azula holds the runes
/// `codes`.
fn runes_held(millis: i64, codes: &[&str]) -> Snapshot {
    let items = codes
        .iter()
        .enumerate()
        .map(|(n, code)| held("/Azula", n, Location::Inventory, described(code)))
        .collect();
    Snapshot {
        characters: vec![character(None)],
        stashes: vec![shared_stash(None)],
        ..scanned_at(millis, snapshot(EXPANSION, items, Vec::new()))
    }
}

#[tag(unit)]
#[test]
fn a_rune_picked_up_is_recorded_and_a_rune_made_in_the_cube_is_logged_and_not() {
    let fixture =
        Fixture::new(FakeDatedCollectionStore::default().with_dated(EXPANSION, two_ist()));
    // the two Ist became a Gul in the cube
    let logged = fixture.scan(&runes_held(FIRST_SCAN, &["r25"]), true);
    assert_eq!(
        logged,
        info(
            "Dated collection of Expansion, softcore: Gul Rune (r25) taken as made in the \
             Horadric Cube, not recorded"
        )
    );
    let kept = fixture.kept(EXPANSION);
    assert_eq!(finds(&kept), []);
    assert_eq!(
        kept.collection().rune_counts(),
        Some(&counts(&[("r25", 1)]))
    );
    // a second Gul picked up
    let logged = fixture.scan(&runes_held(SECOND_SCAN, &["r25", "r25"]), true);
    assert_eq!(logged, new_finds(1));
    assert_eq!(
        finds(&fixture.kept(EXPANSION)),
        [("rune:r25".to_owned(), seen_by_a_scan(SECOND_SCAN))]
    );
}

#[tag(unit)]
#[test]
fn a_scan_that_missed_a_save_records_no_rune_and_keeps_the_numbers() {
    let fixture =
        Fixture::new(FakeDatedCollectionStore::default().with_dated(EXPANSION, two_ist()));
    let missed = Snapshot {
        stashes: vec![shared_stash(unreadable())],
        ..runes_held(FIRST_SCAN, &["r24", "r24", "r30"])
    };
    assert_eq!(fixture.scan(&missed, true), []);
    assert_eq!(fixture.kept(EXPANSION), two_ist());
    assert_eq!(fixture.dated.writes(), 0);
}

#[tag(unit)]
#[test]
fn a_dated_collection_that_cannot_be_written_is_written_again_at_the_next_scan() {
    let fixture = Fixture::new(
        FakeDatedCollectionStore::default()
            .with_dated(EXPANSION, started())
            .unwritable(),
    );
    let scan = expansion_holding(FIRST_SCAN, vec![seen("unique:122", 5)]);
    let unwritable = "The dated collection of Expansion, softcore cannot be written: disk full";
    let mut expected = new_finds(1);
    expected.push((Level::ERROR, unwritable.to_owned()));
    assert_eq!(fixture.scan(&scan, true), expected);
    // still failing: a debug line
    let again = expansion_holding(SECOND_SCAN, vec![seen("unique:122", 5)]);
    assert_eq!(
        fixture.scan(&again, true),
        [(
            Level::DEBUG,
            "The dated collection of Expansion, softcore still cannot be written: disk full"
                .to_owned()
        )]
    );
    assert_eq!(fixture.kept(EXPANSION), started());
    // written at the next scan, though it sees nothing new
    fixture.dated.make_writable();
    assert_eq!(fixture.scan(&again, true), []);
    assert_eq!(
        finds(&fixture.kept(EXPANSION)),
        [("unique:122".to_owned(), seen_by_a_scan(FIRST_SCAN))]
    );
    assert_eq!(fixture.dated.writes(), 1);
}

/// One item of its own for each entry of the catalogue of the Expansion, none held at the
/// start of [`started`].
fn every_entry() -> Vec<SeenItem<'static>> {
    (10..)
        .zip(Catalogue::game(GameKind::Expansion).entries())
        .map(|(identifier, entry)| SeenItem {
            key: &entry.key,
            identity: id(identifier),
        })
        .collect()
}

/// [`started`] complete at `millis`.
fn complete(millis: i64) -> DatedCollection {
    let mut dated = started();
    let items = every_entry();
    dated.record(
        &SeenInMode {
            at: Timestamp::from_millis(millis),
            chronicle: &[],
            items: &items,
            runes: Some(&counts(&[("r01", 2)])),
        },
        Catalogue::game(GameKind::Expansion),
    );
    dated
}

fn kept_as_trophy(finds: usize) -> Vec<(Level, String)> {
    info(&format!(
        "Dated collection of Expansion, softcore complete: kept as a trophy with {finds} finds"
    ))
}

#[tag(unit)]
#[test]
fn a_dated_collection_complete_at_100_percent_becomes_a_trophy() {
    let fixture =
        Fixture::new(FakeDatedCollectionStore::default().with_dated(EXPANSION, started()));
    let total = every_entry().len();
    let logged = fixture.scan(&expansion_holding(FIRST_SCAN, every_entry()), true);
    let mut expected = new_finds(total);
    expected.extend(kept_as_trophy(total));
    assert_eq!(logged, expected);
    // written complete first, then kept as a trophy and deleted
    assert_eq!(fixture.dated.writes(), 1);
    assert_eq!(
        fixture.dated.load_dated(EXPANSION),
        LoadedDatedCollection::Absent
    );
    let trophy = Trophy::of(&complete(FIRST_SCAN)).expect("complete");
    assert_eq!(fixture.dated.trophies(EXPANSION), Ok(vec![trophy]));
    // the next scan has no dated collection to record into
    assert_eq!(
        fixture.scan(&expansion_holding(SECOND_SCAN, every_entry()), true),
        []
    );
}

#[tag(unit)]
#[test]
fn a_complete_dated_collection_not_written_becomes_a_trophy_only_once_written() {
    let fixture = Fixture::new(
        FakeDatedCollectionStore::default()
            .with_dated(EXPANSION, started())
            .unwritable(),
    );
    let total = every_entry().len();
    let mut expected = new_finds(total);
    expected.push((
        Level::ERROR,
        "The dated collection of Expansion, softcore cannot be written: disk full".to_owned(),
    ));
    assert_eq!(
        fixture.scan(&expansion_holding(FIRST_SCAN, every_entry()), true),
        expected
    );
    assert_eq!(fixture.dated.trophies(EXPANSION), Ok(Vec::new()));
    fixture.dated.make_writable();
    assert_eq!(
        fixture.scan(&expansion_holding(SECOND_SCAN, every_entry()), true),
        kept_as_trophy(total)
    );
    let trophy = Trophy::of(&complete(FIRST_SCAN)).expect("complete");
    assert_eq!(fixture.dated.trophies(EXPANSION), Ok(vec![trophy]));
}

#[tag(unit)]
#[test]
fn a_complete_dated_collection_kept_by_the_store_becomes_a_trophy_at_the_next_scan() {
    let fixture = Fixture::new(
        FakeDatedCollectionStore::default()
            .with_dated(EXPANSION, complete(FIRST_SCAN))
            .unreadable_trophies(EXPANSION, "bad json"),
    );
    let scan = scanned_at(SECOND_SCAN, expansion());
    // nothing while the setting is off
    assert_eq!(fixture.scan(&scan, false), []);
    // the trophies cannot be read: it stays as it is
    assert_eq!(
        fixture.scan(&scan, true),
        [(
            Level::ERROR,
            "The dated collection of Expansion, softcore cannot be kept as a trophy, it is kept \
             as it is: the trophies cannot be read: bad json"
                .to_owned()
        )]
    );
    assert_eq!(fixture.kept(EXPANSION), complete(FIRST_SCAN));
    // while they still cannot, a line for debugging only
    assert_eq!(
        fixture.scan(&scan, true),
        [(
            Level::DEBUG,
            "The dated collection of Expansion, softcore still cannot be kept as a trophy: the \
             trophies cannot be read: bad json"
                .to_owned()
        )]
    );
    // once they can, it becomes a trophy, without being written again
    let fixture = Fixture::new(
        FakeDatedCollectionStore::default().with_dated(EXPANSION, complete(FIRST_SCAN)),
    );
    let total = every_entry().len();
    assert_eq!(fixture.scan(&scan, true), kept_as_trophy(total));
    assert_eq!(fixture.dated.writes(), 0);
    assert_eq!(
        fixture.dated.load_dated(EXPANSION),
        LoadedDatedCollection::Absent
    );
}

/// Where the dated collection of Expansion, softcore, deleted at [`NOW`], is set aside.
const DATED_SET_ASIDE: &str = "data\\set-aside\\20270115\\dated-collection-EXPANSION-080000.json";

/// Deletes the dated collection of Expansion, softcore, the dated collections on when `on`;
/// what it answered and logged.
fn delete(
    fixture: &Fixture,
    on: bool,
) -> (
    Result<DatedDeleted, DatedCollectionError>,
    Vec<(Level, String)>,
) {
    captured(|| {
        fixture
            .service(on)
            .delete_dated(EXPANSION, Path::new("data"))
    })
}

#[tag(unit)]
#[test]
fn the_dated_collection_of_a_mode_is_set_aside_then_deleted_alone() {
    let fixture = Fixture::new(
        FakeDatedCollectionStore::default()
            .with_dated(EXPANSION, started())
            .with_dated(WARLOCK, started()),
    );
    // one find recorded, known in memory
    fixture.scan(
        &expansion_holding(FIRST_SCAN, vec![seen("unique:122", 5)]),
        true,
    );
    let (deleted, logged) = delete(&fixture, true);
    assert_eq!(
        deleted,
        Ok(DatedDeleted {
            found: Some(1),
            set_aside: Some(DATED_SET_ASIDE.to_owned()),
        })
    );
    assert_eq!(
        logged,
        info(&format!(
            "Dated collection of Expansion, softcore deleted: 1 finds lost; set aside in \
             {DATED_SET_ASIDE}"
        ))
    );
    assert_eq!(
        fixture.dated.set_aside_files(),
        [(EXPANSION, PathBuf::from(DATED_SET_ASIDE))]
    );
    assert_eq!(
        fixture.dated.load_dated(EXPANSION),
        LoadedDatedCollection::Absent
    );
    // the other modes keep theirs; a new one can start
    assert_eq!(fixture.kept(WARLOCK), started());
    assert!(fixture.service(true).start_dated(&expansion()).is_ok());
}

#[tag(unit)]
#[test]
fn dated_collections_deleted_in_the_same_second_are_set_aside_under_numbered_names() {
    let fixture =
        Fixture::new(FakeDatedCollectionStore::default().with_dated(EXPANSION, started()));
    delete(&fixture, true).0.expect("the first deleted");
    let numbered = |number: u32| DATED_SET_ASIDE.replace(".json", &format!("-{number}.json"));
    for number in [2, 3] {
        fixture
            .service(true)
            .start_dated(&expansion())
            .expect("started again");
        let (deleted, logged) = delete(&fixture, true);
        assert_eq!(
            deleted,
            Ok(DatedDeleted {
                found: Some(0),
                set_aside: Some(numbered(number)),
            })
        );
        assert_eq!(
            logged,
            info(&format!(
                "Dated collection of Expansion, softcore deleted: 0 finds lost; set aside in {}",
                numbered(number)
            ))
        );
    }
    assert_eq!(
        fixture.dated.set_aside_files(),
        [DATED_SET_ASIDE.to_owned(), numbered(2), numbered(3)].map(|file| (EXPANSION, file.into()))
    );
}

#[tag(unit)]
#[test]
fn an_unreadable_dated_collection_is_deleted_too() {
    let fixture =
        Fixture::new(FakeDatedCollectionStore::default().unreadable_dated(EXPANSION, "bad json"));
    let (deleted, logged) = delete(&fixture, true);
    assert_eq!(
        deleted,
        Ok(DatedDeleted {
            found: None,
            set_aside: Some(DATED_SET_ASIDE.to_owned()),
        })
    );
    assert_eq!(
        logged,
        info(&format!(
            "Dated collection of Expansion, softcore deleted: unreadable; set aside in \
             {DATED_SET_ASIDE}"
        ))
    );
    assert_eq!(
        fixture.dated.load_dated(EXPANSION),
        LoadedDatedCollection::Absent
    );
}

#[tag(unit)]
#[test]
fn a_dated_collection_never_written_is_deleted_without_a_file_set_aside() {
    let fixture =
        Fixture::new(FakeDatedCollectionStore::default().with_dated(EXPANSION, started()));
    // known in memory, then gone from the store
    fixture.scan(&scanned_at(FIRST_SCAN, expansion()), true);
    fixture.dated.delete_dated(EXPANSION).expect("deleted");
    let (deleted, logged) = delete(&fixture, true);
    assert_eq!(
        deleted,
        Ok(DatedDeleted {
            found: Some(0),
            set_aside: None,
        })
    );
    assert_eq!(
        logged,
        info("Dated collection of Expansion, softcore deleted: 0 finds lost; nothing set aside")
    );
}

/// The refusal of the deletion of the dated collection of Expansion, softcore, as logged.
fn deletion_refused(reason: &str) -> Vec<(Level, String)> {
    info(&format!(
        "Deletion of the dated collection of Expansion, softcore refused: {reason}"
    ))
}

#[tag(unit)]
#[test]
fn deleting_a_dated_collection_that_does_not_exist_is_refused() {
    let fixture = Fixture::new(FakeDatedCollectionStore::default().with_dated(WARLOCK, started()));
    let (refused, logged) = delete(&fixture, true);
    assert_eq!(refused, Err(DatedCollectionError::NotFound));
    assert_eq!(logged, deletion_refused("there is no dated collection"));
    assert_eq!(fixture.dated.set_aside_files(), []);
}

#[tag(unit)]
#[test]
fn no_readable_dated_collection_is_deleted_while_the_dated_collections_are_turned_off() {
    let fixture =
        Fixture::new(FakeDatedCollectionStore::default().with_dated(EXPANSION, started()));
    let (refused, logged) = delete(&fixture, false);
    assert_eq!(refused, Err(DatedCollectionError::TurnedOff));
    assert_eq!(
        logged,
        deletion_refused("the dated collections are turned off")
    );
    assert_eq!(fixture.kept(EXPANSION), started());
    assert_eq!(fixture.dated.set_aside_files(), []);

    // none at all: the setting is named, as before
    let fixture = Fixture::new(FakeDatedCollectionStore::default());
    let (refused, _) = delete(&fixture, false);
    assert_eq!(refused, Err(DatedCollectionError::TurnedOff));
}

#[tag(unit)]
#[test]
fn an_unreadable_dated_collection_is_deleted_while_the_dated_collections_are_turned_off() {
    let fixture =
        Fixture::new(FakeDatedCollectionStore::default().unreadable_dated(EXPANSION, "bad json"));
    let (deleted, logged) = delete(&fixture, false);
    assert_eq!(
        deleted,
        Ok(DatedDeleted {
            found: None,
            set_aside: Some(DATED_SET_ASIDE.to_owned()),
        })
    );
    assert_eq!(
        logged,
        info(&format!(
            "Dated collection of Expansion, softcore deleted: unreadable; set aside in \
             {DATED_SET_ASIDE}"
        ))
    );
    assert_eq!(
        fixture.dated.set_aside_files(),
        [(EXPANSION, PathBuf::from(DATED_SET_ASIDE))]
    );
    assert_eq!(
        fixture.dated.load_dated(EXPANSION),
        LoadedDatedCollection::Absent
    );
}

#[tag(unit)]
#[test]
fn a_dated_collection_that_cannot_be_set_aside_is_not_deleted() {
    let fixture = Fixture::new(
        FakeDatedCollectionStore::default()
            .with_dated(EXPANSION, started())
            .refusing_set_aside(),
    );
    let (refused, logged) = delete(&fixture, true);
    assert_eq!(
        refused,
        Err(DatedCollectionError::NotSetAside(
            "access denied".to_owned()
        ))
    );
    assert_eq!(
        logged,
        [(
            Level::ERROR,
            format!(
                "Deletion of the dated collection of Expansion, softcore failed: it cannot be \
                 set aside in {DATED_SET_ASIDE}: access denied"
            )
        )]
    );
    assert_eq!(fixture.kept(EXPANSION), started());
}

#[tag(unit)]
#[test]
fn a_dated_collection_that_cannot_be_deleted_stays() {
    let fixture = Fixture::new(
        FakeDatedCollectionStore::default()
            .with_dated(EXPANSION, started())
            .undeletable(),
    );
    let (refused, logged) = delete(&fixture, true);
    assert_eq!(
        refused,
        Err(DatedCollectionError::NotDeleted("file in use".to_owned()))
    );
    assert_eq!(
        logged,
        [(
            Level::ERROR,
            "Deletion of the dated collection of Expansion, softcore failed: it cannot be \
             deleted: file in use"
                .to_owned()
        )]
    );
    assert_eq!(fixture.kept(EXPANSION), started());
    // still known: a start is refused
    assert_eq!(
        fixture.service(true).start_dated(&expansion()),
        Err(DatedCollectionError::InProgress)
    );
}

/// A Fixture whose global collection of Expansion, softcore, holds five novelties, and whose
/// dated collection `dated` saw the Stone of Jordan (5) and two more uniques (6, 7).
fn with_novelties(dated: FakeDatedCollectionStore) -> Fixture {
    let fixture = Fixture::new(dated);
    let mut global = Collection::start(Timestamp::from_millis(NOW));
    for key in ["set:1", "set:2", "set:3"] {
        global.record(
            Sighting::scan(key, Timestamp::from_millis(FIRST_SCAN)),
            Recording::AfterStart,
        );
    }
    let _ = fixture.store.clone().with_collection(EXPANSION, global);
    fixture.scan(
        &expansion_holding(
            SECOND_SCAN,
            vec![seen("set:4", 5), seen("set:5", 6), seen("set:6", 7)],
        ),
        true,
    );
    fixture
}

#[tag(unit)]
#[test]
fn the_novelties_are_those_of_the_dated_collection_in_progress_while_the_setting_is_on() {
    // the dated collection holds one, the global one five
    let fixture = with_novelties(FakeDatedCollectionStore::default().with_dated(
        EXPANSION,
        DatedCollection::start(
            Timestamp::from_millis(NOW),
            StartSnapshot::new([id(1), id(2), id(5), id(6)], counts(&[("r01", 2)])),
        ),
    ));
    assert_eq!(fixture.service(true).novelties(EXPANSION), 1);
    assert_eq!(fixture.service(false).novelties(EXPANSION), 5);
    for dated in [
        FakeDatedCollectionStore::default(),
        FakeDatedCollectionStore::default().unreadable_dated(EXPANSION, "bad json"),
    ] {
        assert_eq!(with_novelties(dated).service(true).novelties(EXPANSION), 5);
    }
}

#[tag(unit)]
#[test]
fn seeing_the_collection_clears_the_novelties_of_the_global_and_the_dated_collections() {
    let snapshot = StartSnapshot::new([id(1), id(2), id(5), id(6)], counts(&[("r01", 2)]));
    let dated = DatedCollection::start(Timestamp::from_millis(NOW), snapshot);
    let fixture = with_novelties(FakeDatedCollectionStore::default().with_dated(EXPANSION, dated));
    // off, only the global collection is seen
    assert_eq!(fixture.service(false).mark_seen(EXPANSION), Ok(5));
    assert_eq!(fixture.service(true).novelties(EXPANSION), 1);
    let (seen, logged) = captured(|| fixture.service(true).mark_seen(EXPANSION));
    assert_eq!(seen, Ok(1));
    assert_eq!(
        logged,
        [(
            Level::DEBUG,
            "Dated collection of Expansion, softcore: 1 novelties seen".to_owned()
        )]
    );
    assert_eq!(
        fixture.kept(EXPANSION).collection().novelties(catalogue()),
        0
    );
    assert_eq!(fixture.service(true).novelties(EXPANSION), 0);
    // nothing more to clear, nothing written
    let writes = fixture.dated.writes();
    assert_eq!(fixture.service(true).mark_seen(EXPANSION), Ok(0));
    assert_eq!(fixture.dated.writes(), writes);
}

fn catalogue() -> &'static Catalogue {
    Catalogue::game(GameKind::Expansion)
}

#[tag(unit)]
#[test]
fn novelties_of_a_dated_collection_that_cannot_be_written_stay() {
    let fixture =
        with_novelties(FakeDatedCollectionStore::default().with_dated(EXPANSION, started()));
    fixture
        .service(false)
        .mark_seen(EXPANSION)
        .expect("global seen");
    // its clones share the store
    let _ = fixture.dated.clone().unwritable();
    let (seen, logged) = captured(|| fixture.service(true).mark_seen(EXPANSION));
    assert_eq!(
        seen,
        Err(CollectionError::Unwritable("disk full".to_owned()))
    );
    assert_eq!(
        logged,
        [(
            Level::ERROR,
            "The dated collection of Expansion, softcore cannot be written: disk full".to_owned()
        )]
    );
    assert_eq!(fixture.service(true).novelties(EXPANSION), 3);
}

/// [`started`] once the Stone of Jordan (5) was seen at [`FIRST_SCAN`].
fn one_find() -> DatedCollection {
    let mut dated = started();
    dated.record(
        &SeenInMode {
            at: Timestamp::from_millis(FIRST_SCAN),
            chronicle: &[],
            items: &[seen("set:4", 5)],
            runes: None,
        },
        catalogue(),
    );
    dated
}

fn trophy(start: i64) -> Trophy {
    let finds = BTreeMap::from([("set:4".to_owned(), seen_by_a_scan(start + 1))]);
    Trophy::restore(
        Timestamp::from_millis(start),
        Timestamp::from_millis(start + 2),
        finds,
    )
}

#[tag(unit)]
#[test]
fn the_overview_gives_the_dated_collection_in_progress_and_the_trophies_of_a_mode() {
    let fixture = Fixture::new(
        FakeDatedCollectionStore::default()
            .with_dated(EXPANSION, one_find())
            .with_trophy(EXPANSION, trophy(NOW - 10))
            .with_trophy(EXPANSION, trophy(NOW - 20)),
    );
    assert_eq!(
        fixture.service(true).dated_overview(EXPANSION),
        DatedOverview {
            enabled: true,
            total: catalogue().entries().len(),
            dated: DatedState::InProgress {
                started_at: Timestamp::from_millis(NOW),
                found: 1,
                paused: false,
                ended_at: None,
            },
            trophies: Ok(vec![
                TrophySummary {
                    started_at: Timestamp::from_millis(NOW - 20),
                    ended_at: Timestamp::from_millis(NOW - 18),
                    found: 1,
                },
                TrophySummary {
                    started_at: Timestamp::from_millis(NOW - 10),
                    ended_at: Timestamp::from_millis(NOW - 8),
                    found: 1,
                },
            ]),
        }
    );
}

#[tag(unit)]
#[test]
fn the_overview_tells_a_mode_without_a_dated_collection_or_with_unreadable_files() {
    let fixture = Fixture::new(
        FakeDatedCollectionStore::default()
            .unreadable_dated(EXPANSION, "bad json")
            .unreadable_trophies(EXPANSION, "bad trophies"),
    );
    assert_eq!(
        fixture.service(true).dated_overview(EXPANSION),
        DatedOverview {
            enabled: true,
            total: catalogue().entries().len(),
            dated: DatedState::Unreadable,
            trophies: Err("bad trophies".to_owned()),
        }
    );
    assert_eq!(
        fixture.service(true).dated_overview(WARLOCK),
        DatedOverview {
            enabled: true,
            total: Catalogue::game(GameKind::Warlock).entries().len(),
            dated: DatedState::Absent,
            trophies: Ok(Vec::new()),
        }
    );
}

#[tag(unit)]
#[test]
fn the_overview_tells_a_dated_collection_paused_or_complete() {
    let fixture = Fixture::new(FakeDatedCollectionStore::default().with_dated(EXPANSION, paused()));
    assert_eq!(
        fixture.service(true).dated_overview(EXPANSION).dated,
        DatedState::InProgress {
            started_at: Timestamp::from_millis(NOW),
            found: 0,
            paused: true,
            ended_at: None,
        }
    );
    let fixture = Fixture::new(
        FakeDatedCollectionStore::default().with_dated(EXPANSION, complete(SECOND_SCAN)),
    );
    assert_eq!(
        fixture.service(true).dated_overview(EXPANSION).dated,
        DatedState::InProgress {
            started_at: Timestamp::from_millis(NOW),
            found: catalogue().entries().len(),
            paused: false,
            ended_at: Some(Timestamp::from_millis(SECOND_SCAN)),
        }
    );
}

#[tag(unit)]
#[test]
fn the_dated_collections_turned_off_show_nothing() {
    let fixture = Fixture::new(
        FakeDatedCollectionStore::default()
            .with_dated(EXPANSION, one_find())
            .unreadable_trophies(EXPANSION, "bad trophies"),
    );
    assert_eq!(
        fixture.service(false).dated_overview(EXPANSION),
        DatedOverview {
            enabled: false,
            total: catalogue().entries().len(),
            dated: DatedState::Absent,
            trophies: Ok(Vec::new()),
        }
    );
    assert_eq!(
        fixture.service(false).dated_view(&expansion()),
        Err(DatedCollectionError::TurnedOff)
    );
    let fixture =
        Fixture::new(FakeDatedCollectionStore::default().with_trophy(EXPANSION, trophy(NOW - 10)));
    assert_eq!(
        fixture
            .service(false)
            .trophy_view(&expansion(), Timestamp::from_millis(NOW - 10)),
        Err(DatedCollectionError::TurnedOff)
    );
}

#[tag(unit)]
#[test]
fn the_dated_collection_is_viewed_like_the_global_one() {
    let fixture =
        Fixture::new(FakeDatedCollectionStore::default().with_dated(EXPANSION, one_find()));
    let shown = fixture
        .service(true)
        .dated_view(&expansion())
        .expect("a dated collection");
    assert_eq!(shown.state, CollectionState::Started);
    assert_eq!(shown.started_at, Some(Timestamp::from_millis(NOW)));
    assert_eq!((shown.found, shown.novelties), (1, 1));
    // an unreadable one is shown unreadable; none is refused
    let fixture =
        Fixture::new(FakeDatedCollectionStore::default().unreadable_dated(EXPANSION, "bad"));
    let shown = fixture
        .service(true)
        .dated_view(&expansion())
        .expect("kept");
    assert_eq!(shown.state, CollectionState::Unreadable);
    let fixture = Fixture::new(FakeDatedCollectionStore::default());
    assert_eq!(
        fixture.service(true).dated_view(&expansion()),
        Err(DatedCollectionError::NotFound)
    );
}

#[tag(unit)]
#[test]
fn a_trophy_is_viewed_like_the_global_collection_by_its_start_date() {
    let fixture =
        Fixture::new(FakeDatedCollectionStore::default().with_trophy(EXPANSION, trophy(NOW - 10)));
    let shown = fixture
        .service(true)
        .trophy_view(&expansion(), Timestamp::from_millis(NOW - 10))
        .expect("a trophy");
    assert_eq!(shown.state, CollectionState::Started);
    assert_eq!(shown.started_at, Some(Timestamp::from_millis(NOW - 10)));
    assert_eq!(shown.found, 1);
    assert_eq!(
        fixture
            .service(true)
            .trophy_view(&expansion(), Timestamp::from_millis(NOW)),
        Err(DatedCollectionError::TrophyNotFound)
    );
    let fixture = Fixture::new(
        FakeDatedCollectionStore::default().unreadable_trophies(EXPANSION, "bad trophies"),
    );
    assert_eq!(
        fixture
            .service(true)
            .trophy_view(&expansion(), Timestamp::from_millis(NOW)),
        Err(DatedCollectionError::TrophiesUnreadable(
            "bad trophies".to_owned()
        ))
    );
}

#[tag(unit)]
#[test]
fn a_dated_collection_forgotten_is_read_again_from_the_store() {
    let fixture =
        Fixture::new(FakeDatedCollectionStore::default().with_dated(EXPANSION, started()));
    let in_progress = DatedState::InProgress {
        started_at: Timestamp::from_millis(NOW),
        found: 0,
        paused: false,
        ended_at: None,
    };
    assert_eq!(
        fixture.service(true).dated_overview(EXPANSION).dated,
        in_progress
    );
    // replaced in the store, by an import for instance
    let _ = fixture.dated.clone().with_dated(EXPANSION, one_find());
    assert_eq!(
        fixture.service(true).dated_overview(EXPANSION).dated,
        in_progress
    );
    fixture.known.lock().expect("known").forget_dated(EXPANSION);
    assert_eq!(
        fixture.service(true).dated_overview(EXPANSION).dated,
        DatedState::InProgress {
            started_at: Timestamp::from_millis(NOW),
            found: 1,
            paused: false,
            ended_at: None,
        }
    );
}

/// An overview of 676 entries holding `dated`, without trophy.
fn overview(dated: DatedState) -> DatedOverview {
    DatedOverview {
        enabled: true,
        total: 676,
        dated,
        trophies: Ok(Vec::new()),
    }
}

/// A dated collection listed as `state`, started at 5 and ended at `ended_at`, with 3 finds.
fn summary(state: DatedCollectionState, ended_at: Option<i64>) -> DatedCollectionSummary {
    DatedCollectionSummary {
        state,
        started_at: Some(Timestamp::from_millis(5)),
        ended_at: ended_at.map(Timestamp::from_millis),
        found: 3,
    }
}

#[tag(unit)]
#[test]
fn the_overview_is_listed_for_the_selector_of_the_collection_tab() {
    let in_progress = |paused, ended_at: Option<i64>| DatedState::InProgress {
        started_at: Timestamp::from_millis(5),
        found: 3,
        paused,
        ended_at: ended_at.map(Timestamp::from_millis),
    };
    let none = DatedCollectionSummary {
        state: DatedCollectionState::None,
        started_at: None,
        ended_at: None,
        found: 0,
    };
    for (dated, expected) in [
        (DatedState::Absent, none),
        (
            in_progress(false, None),
            summary(DatedCollectionState::InProgress, None),
        ),
        (
            in_progress(true, None),
            summary(DatedCollectionState::Paused, None),
        ),
        (
            in_progress(false, Some(9)),
            summary(DatedCollectionState::Complete, Some(9)),
        ),
        (
            DatedState::Unreadable,
            DatedCollectionSummary {
                state: DatedCollectionState::Unreadable,
                started_at: None,
                ended_at: None,
                found: 0,
            },
        ),
    ] {
        assert_eq!(overview(dated).listing().dated, expected);
    }
    let trophies = DatedOverview {
        trophies: Ok(vec![TrophySummary {
            started_at: Timestamp::from_millis(1),
            ended_at: Timestamp::from_millis(2),
            found: 676,
        }]),
        ..overview(DatedState::Absent)
    };
    let listed = trophies.listing();
    assert_eq!(
        (listed.enabled, listed.total, listed.trophies_readable),
        (true, 676, true)
    );
    assert_eq!(
        listed.trophies,
        [TrophyEntry {
            started_at: Timestamp::from_millis(1),
            ended_at: Timestamp::from_millis(2),
            found: 676,
        }]
    );
    let unreadable = DatedOverview {
        enabled: false,
        trophies: Err("bad trophies".to_owned()),
        ..overview(DatedState::Absent)
    };
    let listed: DatedCollections = unreadable.listing();
    assert_eq!(
        (listed.enabled, listed.trophies, listed.trophies_readable),
        (false, Vec::new(), false)
    );
}

#[tag(unit)]
#[test]
fn a_deletion_is_listed_with_its_finds_lost_and_where_it_was_set_aside() {
    let deleted = DatedDeleted {
        found: Some(3),
        set_aside: Some(r"C:\data\set-aside\x.json".to_owned()),
    };
    assert_eq!(
        DatedCollectionDeleted::from(deleted),
        DatedCollectionDeleted {
            found: Some(3),
            set_aside: Some(r"C:\data\set-aside\x.json".to_owned()),
        }
    );
}

#[tag(unit)]
#[test]
fn a_start_or_a_deletion_refused_while_a_work_runs_is_logged_with_what_runs() {
    use crate::collection::dated_service::{DatedAction, DatedBlocked, refused_while_running};
    use crate::exclusive_work::ExclusiveWork;

    let mode = GameMode::new(GameKind::Expansion, true);
    let (refused, logs) = captured(|| {
        refused_while_running(
            mode,
            DatedAction::Deletion,
            Some(ExclusiveWork::BackupDeletion),
        )
    });
    assert_eq!(
        refused,
        DatedCollectionError::Blocked(DatedBlocked {
            action: DatedAction::Deletion,
            running: Some(ExclusiveWork::BackupDeletion),
        })
    );
    assert_eq!(
        logs,
        [(
            Level::INFO,
            "Deletion of the dated collection of Expansion, hardcore refused: a backup deletion \
             is running"
                .to_owned()
        )]
    );
}
