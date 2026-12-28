//! The finds recorded after each scan in the started collections of the modes not shown, from
//! the entries their saves hold and their Chronicles.

use d2r_core::game_mode::GameMode;
use d2r_core::scan_labels::Location;
use d2r_test_tag::tag;
use tracing::Level;

use super::scan_tests::{
    FIRST_SCAN, Fixture, SECOND_SCAN, new_from_chronicle, scanned_at, seen_by_a_scan, started_now,
};
use super::tests::{
    EXPANSION, NEW_YEAR_MINUTES, WARLOCK, WARLOCK_HC, chronicle, chronicle_of, described, held,
    pair, snapshot,
};
use crate::collection::mode_collection::Origin;
use crate::scan::mode_entries::ModeEntries;
use crate::scan::snapshot::Snapshot;
use crate::testing::collection_store::FakeCollectionStore;

/// What a scan saw of `mode`, not shown: the entries `held`, every save read.
fn seen(mode: GameMode, held: &[(&'static str, u64)]) -> ModeEntries {
    ModeEntries {
        held: held.to_vec(),
        ..ModeEntries::new(mode)
    }
}

/// A snapshot of Reign of the Warlock, softcore, shown without any save, ended at `millis`,
/// that saw saves of each mode of `other_modes`.
fn showing_warlock(millis: i64, other_modes: Vec<ModeEntries>) -> Snapshot {
    Snapshot {
        game_modes: other_modes.iter().map(|other| other.game_mode).collect(),
        other_modes,
        ..scanned_at(millis, snapshot(WARLOCK, Vec::new(), Vec::new()))
    }
}

#[tag(unit)]
#[test]
fn a_scan_records_in_the_started_collection_of_a_mode_not_shown_what_it_saw_dated_by_the_scan() {
    let fixture = Fixture::started(EXPANSION);
    let logged = fixture.scan(&showing_warlock(
        FIRST_SCAN,
        vec![seen(EXPANSION, &[("rune:r01", 1), ("unique:3", 1)])],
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
fn a_mode_not_shown_whose_saves_are_seen_gets_its_collection_by_take_over() {
    let fixture = Fixture::new(FakeCollectionStore::default());
    let warlock_hc = ModeEntries {
        chronicles: vec![chronicle_of(
            "/ModernSharedStashHardCoreV2.d2i",
            Ok(chronicle()),
        )],
        ..seen(WARLOCK_HC, &[("unique:3", 1), ("rune:r33", 1)])
    };
    let logged = fixture.scan(&showing_warlock(FIRST_SCAN, vec![warlock_hc]));
    assert_eq!(
        logged,
        [(
            Level::INFO,
            "Global collection of Reign of the Warlock, hardcore started by take-over: 3 finds \
             from the Chronicle, 1 found before"
                .to_owned()
        )]
    );
    let started = fixture.store.collection(WARLOCK_HC).expect("started");
    assert_eq!(started.finds().count(), 4);
    assert_eq!(
        started
            .find("rune:r33")
            .map(|find| (find.origin, find.novelty)),
        Some((Origin::FoundBefore, false))
    );
    assert_eq!(
        started
            .rune_counts()
            .map(|counts| counts.counts().collect::<Vec<_>>()),
        Some(vec![("r33", 1)])
    );
    // the mode shown has no save: it gets no collection
    assert_eq!(fixture.store.collection(WARLOCK), None);
    assert_eq!(fixture.store.writes(), 1);
}

#[tag(unit)]
#[test]
fn a_mode_not_shown_without_any_save_gets_no_collection() {
    let fixture = Fixture::started(WARLOCK);
    let logged = fixture.scan(&Snapshot {
        other_modes: vec![seen(EXPANSION, &[])],
        ..scanned_at(FIRST_SCAN, snapshot(WARLOCK, Vec::new(), Vec::new()))
    });
    assert_eq!(fixture.store.collection(EXPANSION), None);
    // the collection shown, empty, keeps the numbers of its runes
    assert_eq!(fixture.kept(WARLOCK), []);
    assert_eq!(fixture.store.writes(), 1);
    assert_eq!(logged, []);
}

#[tag(unit)]
#[test]
fn the_take_over_of_a_mode_not_shown_keeps_no_rune_numbers_while_a_save_cannot_be_read() {
    let fixture = Fixture::new(FakeCollectionStore::default());
    let missing = ModeEntries {
        every_save_read: false,
        ..seen(EXPANSION, &[("rune:r26", 1)])
    };
    fixture.scan(&showing_warlock(FIRST_SCAN, vec![missing]));
    let started = fixture.store.collection(EXPANSION).expect("started");
    assert_eq!(started.finds().count(), 1);
    assert_eq!(started.rune_counts(), None);
}

#[tag(unit)]
#[test]
fn the_collections_of_the_mode_shown_and_of_the_modes_not_shown_record_each_their_own_finds() {
    let fixture = Fixture::new(
        FakeCollectionStore::default()
            .with_collection(WARLOCK, started_now())
            .with_collection(EXPANSION, started_now())
            .with_collection(WARLOCK_HC, started_now()),
    );
    let shown = Snapshot {
        other_modes: vec![
            seen(WARLOCK_HC, &[("rune:r02", 1)]),
            seen(EXPANSION, &[("rune:r03", 2)]),
        ],
        ..scanned_at(
            FIRST_SCAN,
            snapshot(
                WARLOCK,
                vec![held("/Azula", 0, Location::Inventory, described("r01"))],
                Vec::new(),
            ),
        )
    };
    let logged = fixture.scan(&shown);
    assert_eq!(
        fixture.kept(WARLOCK),
        [pair("rune:r01", seen_by_a_scan(FIRST_SCAN))]
    );
    assert_eq!(
        fixture.kept(WARLOCK_HC),
        [pair("rune:r02", seen_by_a_scan(FIRST_SCAN))]
    );
    assert_eq!(
        fixture.kept(EXPANSION),
        [pair("rune:r03", seen_by_a_scan(FIRST_SCAN))]
    );
    assert_eq!(fixture.store.writes(), 3);
    let info = |mode: &str| {
        (
            Level::INFO,
            format!("Collection of {mode}: 1 new finds, 0 updated from the Chronicle"),
        )
    };
    assert_eq!(
        logged,
        [
            info("Reign of the Warlock, softcore"),
            info("Reign of the Warlock, hardcore"),
            info("Expansion, softcore"),
        ]
    );
}

#[tag(unit)]
#[test]
fn the_chronicle_of_a_mode_not_shown_comes_first_then_the_entries_its_saves_hold() {
    let fixture = Fixture::started(WARLOCK_HC);
    let warlock_hc = ModeEntries {
        chronicles: vec![chronicle_of(
            "/ModernSharedStashHardCoreV2.d2i",
            Ok(chronicle()),
        )],
        ..seen(WARLOCK_HC, &[("unique:3", 1), ("rune:r33", 1)])
    };
    fixture.scan(&Snapshot {
        game_mode: EXPANSION,
        ..showing_warlock(FIRST_SCAN, vec![warlock_hc])
    });
    assert_eq!(
        fixture.kept(WARLOCK_HC),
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
}

#[tag(unit)]
#[test]
fn the_runes_of_a_mode_not_shown_follow_the_rules_of_the_horadric_cube() {
    let fixture = Fixture::started(EXPANSION);
    fixture.scan(&showing_warlock(
        FIRST_SCAN,
        vec![seen(EXPANSION, &[("rune:r24", 1), ("rune:r24", 1)])],
    ));
    // 2 Ist make a Gul
    let logged = fixture.scan(&showing_warlock(
        SECOND_SCAN,
        vec![seen(EXPANSION, &[("rune:r25", 1)])],
    ));
    assert_eq!(
        logged,
        [(
            Level::INFO,
            "Collection of Expansion, softcore: Gul Rune (r25) taken as made in the Horadric \
             Cube, not recorded"
                .to_owned()
        )]
    );
    assert_eq!(
        fixture.kept(EXPANSION),
        [pair("rune:r24", seen_by_a_scan(FIRST_SCAN))]
    );
}

#[tag(unit)]
#[test]
fn while_a_save_of_a_mode_not_shown_cannot_be_read_its_runes_wait() {
    let fixture = Fixture::started(EXPANSION);
    fixture.scan(&showing_warlock(
        FIRST_SCAN,
        vec![seen(EXPANSION, &[("rune:r24", 2)])],
    ));
    let missing = ModeEntries {
        every_save_read: false,
        ..seen(EXPANSION, &[("rune:r26", 1)])
    };
    let logged = fixture.scan(&showing_warlock(SECOND_SCAN, vec![missing]));
    assert_eq!(logged, []);
    assert_eq!(
        fixture.kept(EXPANSION),
        [pair("rune:r24", seen_by_a_scan(FIRST_SCAN))]
    );
    assert_eq!(fixture.store.writes(), 1);
}
