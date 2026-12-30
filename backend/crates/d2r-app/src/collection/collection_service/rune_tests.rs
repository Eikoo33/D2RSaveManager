//! The runes a scan records: a rune picked up is a find, a rune made in the Horadric Cube from
//! the runes just below is not; told apart by the number of each rune of the last recorded scan.

use std::collections::BTreeMap;

use d2r_core::scan_labels::Location;
use d2r_game_data::game_kind::GameKind;
use d2r_save::error::ReadError;
use d2r_test_tag::tag;
use tracing::Level;

use super::scan_tests::{FIRST_SCAN, Fixture, SECOND_SCAN, scanned_at, seen_by_a_scan};
use super::tests::{EXPANSION, described, held, pair, snapshot, socketed};
use crate::collection::rune_counts::RuneCounts;
use crate::save_store::SaveError;
use crate::scan::saves_dto::{CharacterInfo, StashInfo};
use crate::scan::search_index::IndexedItem;
use crate::scan::snapshot::Snapshot;
use crate::time::timestamp::Timestamp;

/// Three minutes, then four, after the start: the ends of two more scans.
const THIRD_SCAN: i64 = SECOND_SCAN + 60_000;
const FOURTH_SCAN: i64 = SECOND_SCAN + 120_000;

/// The rune `code` held by the character `owner` (of the saves folder), number `n`.
fn rune(owner: &str, n: usize, code: &str) -> IndexedItem {
    held(
        &format!("/{owner}"),
        n,
        Location::Inventory,
        described(code),
    )
}

/// A stack of `quantity` runes `code` in the Runes tab of the materials of a shared stash.
fn stack(n: usize, code: &str, quantity: u16) -> IndexedItem {
    let mut stack = held("/Shared", n, Location::StashRunes, described(code));
    stack.record.item.quantity = Some(quantity);
    stack
}

/// An Expansion snapshot, softcore, ended at `millis`, holding `items`.
fn holding(millis: i64, items: Vec<IndexedItem>) -> Snapshot {
    scanned_at(millis, snapshot(EXPANSION, items, Vec::new()))
}

/// An Expansion snapshot ended at `millis` where Azula holds the runes `codes`.
fn azula(millis: i64, codes: &[&str]) -> Snapshot {
    holding(
        millis,
        codes
            .iter()
            .enumerate()
            .map(|(n, code)| rune("Azula", n, code))
            .collect(),
    )
}

/// The numbers `held`, by code.
fn counts(held: &[(&str, u64)]) -> RuneCounts {
    RuneCounts::restore(
        held.iter()
            .map(|(code, count)| ((*code).to_owned(), *count))
            .collect::<BTreeMap<_, _>>(),
    )
}

/// The numbers of the runes the store keeps for Expansion, softcore.
fn kept_counts(fixture: &Fixture) -> Option<RuneCounts> {
    fixture
        .store
        .collection(EXPANSION)
        .expect("started")
        .rune_counts()
        .cloned()
}

/// The keys of the finds the store keeps for Expansion, softcore.
fn kept_keys(fixture: &Fixture) -> Vec<String> {
    fixture
        .kept(EXPANSION)
        .into_iter()
        .map(|(key, _)| key)
        .collect()
}

/// The line logged for the rune `name` (`code`) taken as made in the cube.
fn made_in_cube(name: &str, code: &str) -> (Level, String) {
    (
        Level::INFO,
        format!(
            "Collection of Expansion, softcore: {name} ({code}) taken as made in the Horadric \
             Cube, not recorded"
        ),
    )
}

/// The character Azula of the saves folder, its save read with `error`.
pub(super) fn character(error: Option<SaveError>) -> CharacterInfo {
    CharacterInfo {
        id: "/Azula".to_owned(),
        name: "Azula".to_owned(),
        folder: String::new(),
        archived: false,
        class_id: 7,
        class_name: "Warlock".to_owned(),
        level: 1,
        hardcore: false,
        dead: false,
        ladder: false,
        game_version: 2,
        game_version_label: String::new(),
        game_kind: Some(GameKind::Expansion),
        save_version: 105,
        last_modified: Timestamp::from_millis(0),
        gold: 0,
        stash_gold: 0,
        item_count: 0,
        files: vec!["Azula.d2s".to_owned()],
        error,
        has_cube: false,
        has_mercenary: false,
        homonym_folders: Vec::new(),
    }
}

/// The shared stash of the saves folder, its file read with `error`.
pub(super) fn shared_stash(error: Option<SaveError>) -> StashInfo {
    StashInfo {
        id: "/SharedStashSoftCoreV2.d2i".to_owned(),
        name: String::new(),
        file: "SharedStashSoftCoreV2.d2i".to_owned(),
        game_kind: GameKind::Expansion,
        hardcore: false,
        last_modified: Timestamp::from_millis(0),
        tab_count: 3,
        item_count: 0,
        error,
        normal_tabs: 3,
        materials_tab: false,
        gold: 0,
        runes: 0,
        gems: 0,
        materials: 0,
        uniques: 0,
        sets: 0,
        runewords: 0,
    }
}

/// An unreadable save: its end is missing.
pub(super) fn unreadable() -> Option<SaveError> {
    Some(SaveError::Format(ReadError::EndOfFile { bit: 80 }))
}

/// `snapshot`, its characters and shared stash read, all of them.
fn read_whole(snapshot: Snapshot) -> Snapshot {
    Snapshot {
        characters: vec![character(None)],
        stashes: vec![shared_stash(None)],
        ..snapshot
    }
}

/// An Expansion snapshot ended at `millis` where Azula holds the runes `codes`, in each of the
/// ways a scan can miss saves: a character, a shared stash, or the whole saves folder that
/// cannot be read.
fn missing_saves(millis: i64, codes: &[&str]) -> [Snapshot; 3] {
    let whole = || read_whole(azula(millis, codes));
    [
        Snapshot {
            characters: vec![character(unreadable())],
            ..whole()
        },
        Snapshot {
            stashes: vec![shared_stash(unreadable())],
            ..whole()
        },
        Snapshot {
            root_exists: false,
            ..whole()
        },
    ]
}

#[tag(unit)]
#[test]
fn the_first_scan_records_every_rune_held_and_keeps_their_numbers() {
    let fixture = Fixture::started(EXPANSION);
    let items = vec![
        rune("Azula", 0, "r24"),
        held(
            "/Azula",
            1,
            Location::Inventory,
            socketed(described("crs"), vec![described("r24"), described("r01")]),
        ),
        stack(2, "r01", 4),
    ];
    fixture.scan(&holding(FIRST_SCAN, items));
    assert_eq!(
        fixture.kept(EXPANSION),
        [
            pair("rune:r01", seen_by_a_scan(FIRST_SCAN)),
            pair("rune:r24", seen_by_a_scan(FIRST_SCAN)),
        ]
    );
    // the stack counts its quantity, each socketed rune one
    assert_eq!(
        kept_counts(&fixture),
        Some(counts(&[("r01", 5), ("r24", 2)]))
    );
    assert_eq!(fixture.store.writes(), 1);
}

#[tag(unit)]
#[test]
fn a_rune_made_in_the_cube_from_the_runes_just_below_is_not_recorded() {
    let fixture = Fixture::started(EXPANSION);
    fixture.scan(&azula(FIRST_SCAN, &["r24", "r24"]));
    // 2 Ist make a Gul
    let logged = fixture.scan(&azula(SECOND_SCAN, &["r25"]));
    assert_eq!(logged, [made_in_cube("Gul Rune", "r25")]);
    assert_eq!(kept_keys(&fixture), ["rune:r24"]);
    // the numbers changed: written
    assert_eq!(kept_counts(&fixture), Some(counts(&[("r25", 1)])));
    assert_eq!(fixture.store.writes(), 2);
}

#[tag(unit)]
#[test]
fn a_rune_picked_up_is_recorded() {
    let fixture = Fixture::started(EXPANSION);
    fixture.scan(&azula(FIRST_SCAN, &["r24", "r24"]));
    fixture.scan(&azula(SECOND_SCAN, &["r24", "r24", "r25"]));
    assert_eq!(
        fixture.kept(EXPANSION)[1],
        pair("rune:r25", seen_by_a_scan(SECOND_SCAN))
    );
}

#[tag(unit)]
#[test]
fn more_new_runes_than_the_cube_can_make_from_those_lost_means_one_picked_up() {
    let fixture = Fixture::started(EXPANSION);
    fixture.scan(&azula(FIRST_SCAN, &["r24", "r24", "r24"]));
    // 3 Ist lost make one Gul: the other one was picked up
    let logged = fixture.scan(&azula(SECOND_SCAN, &["r25", "r25"]));
    assert_eq!(kept_keys(&fixture), ["rune:r24", "rune:r25"]);
    assert_eq!(
        logged,
        [(
            Level::INFO,
            "Collection of Expansion, softcore: 1 new finds, 0 updated from the Chronicle"
                .to_owned()
        )]
    );
}

#[tag(unit)]
#[test]
fn a_rune_made_in_the_cube_stays_missing_until_one_is_picked_up() {
    let fixture = Fixture::started(EXPANSION);
    fixture.scan(&azula(FIRST_SCAN, &["r24", "r24"]));
    fixture.scan(&azula(SECOND_SCAN, &["r25"]));
    // held again, not more of them: nothing recorded, nothing written
    let logged = fixture.scan(&azula(THIRD_SCAN, &["r25"]));
    assert_eq!(logged, []);
    assert_eq!(kept_keys(&fixture), ["rune:r24"]);
    assert_eq!(fixture.store.writes(), 2);
    fixture.scan(&azula(FOURTH_SCAN, &["r25", "r25"]));
    assert_eq!(
        fixture.kept(EXPANSION)[1],
        pair("rune:r25", seen_by_a_scan(FOURTH_SCAN))
    );
}

#[tag(unit)]
#[test]
fn a_rune_found_and_made_again_in_the_cube_logs_nothing() {
    let fixture = Fixture::started(EXPANSION);
    fixture.scan(&azula(FIRST_SCAN, &["r25", "r24", "r24"]));
    let logged = fixture.scan(&azula(SECOND_SCAN, &["r25", "r25"]));
    assert_eq!(logged, []);
    assert_eq!(kept_keys(&fixture), ["rune:r24", "rune:r25"]);
    assert_eq!(kept_counts(&fixture), Some(counts(&[("r25", 2)])));
    assert_eq!(fixture.store.writes(), 2);
}

#[tag(unit)]
#[test]
fn the_runes_taken_from_a_stack_of_the_materials_tab_can_make_a_rune_in_the_cube() {
    let fixture = Fixture::started(EXPANSION);
    fixture.scan(&holding(FIRST_SCAN, vec![stack(0, "r24", 5)]));
    let logged = fixture.scan(&holding(
        SECOND_SCAN,
        vec![stack(0, "r24", 3), rune("Azula", 0, "r25")],
    ));
    assert_eq!(logged, [made_in_cube("Gul Rune", "r25")]);
    assert_eq!(kept_keys(&fixture), ["rune:r24"]);
}

#[tag(unit)]
#[test]
fn while_a_save_cannot_be_read_the_runes_wait_for_a_scan_that_reads_them_all() {
    for incomplete in missing_saves(SECOND_SCAN, &["r26"]) {
        let fixture = Fixture::started(EXPANSION);
        fixture.scan(&read_whole(azula(FIRST_SCAN, &["r24", "r24"])));
        // the Ist of a save that cannot be read are not lost, the Vex not recorded yet
        let logged = fixture.scan(&incomplete);
        assert_eq!(logged, []);
        assert_eq!(kept_keys(&fixture), ["rune:r24"]);
        assert_eq!(kept_counts(&fixture), Some(counts(&[("r24", 2)])));
        assert_eq!(fixture.store.writes(), 1);
        // every save read again: the Vex was picked up
        fixture.scan(&read_whole(azula(THIRD_SCAN, &["r24", "r24", "r26"])));
        assert_eq!(
            fixture.kept(EXPANSION)[1],
            pair("rune:r26", seen_by_a_scan(THIRD_SCAN))
        );
    }
}

#[tag(unit)]
#[test]
fn a_rune_made_in_the_cube_is_not_recorded_when_its_save_is_read_again() {
    for incomplete in missing_saves(THIRD_SCAN, &[]) {
        let fixture = Fixture::started(EXPANSION);
        fixture.scan(&read_whole(azula(FIRST_SCAN, &["r24", "r24"])));
        fixture.scan(&read_whole(azula(SECOND_SCAN, &["r25"])));
        fixture.scan(&incomplete);
        let logged = fixture.scan(&read_whole(azula(FOURTH_SCAN, &["r25"])));
        assert_eq!(logged, []);
        assert_eq!(kept_keys(&fixture), ["rune:r24"]);
    }
}

#[tag(unit)]
#[test]
fn without_numbers_a_scan_missing_saves_records_every_rune_and_keeps_no_numbers() {
    for incomplete in missing_saves(FIRST_SCAN, &["r24"]) {
        let fixture = Fixture::started(EXPANSION);
        fixture.scan(&incomplete);
        assert_eq!(kept_keys(&fixture), ["rune:r24"]);
        assert_eq!(kept_counts(&fixture), None);
    }
}
