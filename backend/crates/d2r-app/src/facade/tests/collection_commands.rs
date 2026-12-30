//! The collection through the facade: the finds recorded by each scan, its commands and the restore of its copies.

use std::path::PathBuf;
use std::sync::{Arc, mpsc};
use std::time::Duration;

use d2r_core::collection_catalogue::Catalogue;
use d2r_core::game_mode::GameMode;
use d2r_game_data::game_kind::GameKind;
use d2r_test_tag::tag;
use tracing::Level;

use crate::backup::BackupTrigger;
use crate::backup::restore_error::RestoreError;
use crate::collection::backup_copies::CollectionCopyError;
use crate::collection::collection_dto::{
    CollectionBackup, CollectionRestored, CollectionState, DatedOutcome, EntryState,
};
use crate::collection::mode_collection::{Collection, Origin};
use crate::collection::rune_counts::RuneCounts;
use crate::inbound::{
    Application, BackupCommands, CollectionCommands, RestoreCommands, SettingsCommands, TrayFacade,
};
use crate::settings::SettingsUpdate;
use crate::testing::bounded_wait::received;
use crate::testing::collection_store::FakeCollectionStore;
use crate::testing::log_capture::captured;
use crate::time::timestamp::Timestamp;

use super::{
    COPIES, EIKAR, MINUTE, STASH, T0, choose_mode, runes_found, scan_settings,
    with_collection_copies, with_lydia,
};

#[tag(integration)]
#[test]
fn each_scan_records_the_new_finds_in_the_collection_of_each_mode() {
    let mut fixture = with_lydia("en");
    fixture.disk = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\ModernSharedStashSoftCoreV2.d2i", STASH);
    let warlock = GameMode::default();
    let hardcore = GameMode::new(GameKind::Warlock, true);
    let started = Collection::start(Timestamp::from_millis(T0 - MINUTE));
    fixture.collections = FakeCollectionStore::default()
        .with_collection(warlock, started.clone())
        .with_collection(hardcore, started.clone());
    let facade = fixture.facade();

    let (snapshot, logged) = captured(|| facade.snapshot(&scan_settings(&facade)));
    let collection = fixture.collections.collection(warlock).expect("started");
    let origins = |origin: fn(&Origin) -> bool| {
        collection
            .finds()
            .filter(|(_, find)| origin(&find.origin))
            .count()
    };
    assert_eq!(
        (
            origins(|origin| matches!(origin, Origin::Chronicle { .. })),
            origins(|origin| *origin == Origin::Scan),
        ),
        (509, 40)
    );
    assert_eq!(
        collection.novelties(Catalogue::game(GameKind::Warlock)),
        collection.finds().count()
    );
    assert!(
        collection
            .finds()
            .filter(|(_, find)| find.origin == Origin::Scan)
            .all(|(_, find)| find.found_at == snapshot.scanned_at)
    );
    assert!(
        logged.contains(&(
            Level::INFO,
            "Collection of Reign of the Warlock, softcore: 549 new finds, 0 updated from the \
             Chronicle"
                .to_owned()
        )),
        "{logged:?}"
    );
    // the collection of a mode not shown without saves finds nothing, and keeps that it holds
    // no rune
    let mut counted = started;
    counted.keep_rune_counts(RuneCounts::default());
    assert_eq!(fixture.collections.collection(hardcore), Some(counted));
    assert_eq!(fixture.collections.writes(), 2);
    // a scan that changes nothing writes nothing
    facade.rescan_now();
    assert_eq!(fixture.collections.writes(), 2);
}

#[tag(integration)]
#[test]
fn each_scan_records_the_finds_of_a_mode_not_shown_as_when_it_is_shown() {
    let mut fixture = with_lydia("en");
    fixture.disk = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\ModernSharedStashSoftCoreV2.d2i", STASH);
    let warlock = GameMode::default();
    fixture.collections = FakeCollectionStore::default().with_collection(
        warlock,
        Collection::start(Timestamp::from_millis(T0 - MINUTE)),
    );
    let facade = fixture.facade();
    // the Expansion, hardcore, shown: Lydia and her shared stash are not
    facade
        .update_settings(&SettingsUpdate {
            game_kind: Some(GameKind::Expansion),
            hardcore: Some(true),
            ..SettingsUpdate::default()
        })
        .unwrap();

    let (snapshot, logged) = captured(|| facade.snapshot(&scan_settings(&facade)));
    assert!(snapshot.characters.is_empty());
    let collection = fixture.collections.collection(warlock).expect("started");
    let origins = |origin: fn(&Origin) -> bool| {
        collection
            .finds()
            .filter(|(_, find)| origin(&find.origin))
            .count()
    };
    // the same finds as when Reign of the Warlock, softcore, is shown
    assert_eq!(
        (
            origins(|origin| matches!(origin, Origin::Chronicle { .. })),
            origins(|origin| *origin == Origin::Scan),
        ),
        (509, 40)
    );
    assert!(
        collection
            .finds()
            .filter(|(_, find)| find.origin == Origin::Scan)
            .all(|(_, find)| find.found_at == snapshot.scanned_at)
    );
    assert!(
        logged.contains(&(
            Level::INFO,
            "Collection of Reign of the Warlock, softcore: 549 new finds, 0 updated from the \
             Chronicle"
                .to_owned()
        )),
        "{logged:?}"
    );
    assert_eq!(facade.collection_novelties(warlock), 549);
}

#[tag(integration)]
#[test]
fn the_catalogue_of_the_mode_shown_is_searched_with_its_copies_and_its_collection() {
    let fixture = with_lydia("fr");
    let facade = fixture.facade();
    let gheed = || {
        let found = facade.search_catalogue("fortune gheed");
        assert_eq!(found.len(), 1);
        (found[0].name.clone(), found[0].state, found[0].copy_count)
    };
    // Lydia holds it: the first scan took over the collection of her mode
    let name = "Fortune de Gheed".to_owned();
    assert_eq!(gheed(), (name.clone(), Some(EntryState::Owned), 1));
    // the Expansion has no save, so no collection either
    choose_mode(&facade, GameKind::Expansion, false);
    assert_eq!(gheed(), (name, None, 0));
}

#[tag(integration)]
#[test]
fn the_commands_of_the_collection_and_the_scans_share_the_collection_of_the_mode_shown() {
    let fixture = with_lydia("en");
    let facade = fixture.facade();
    let mode = GameMode::default();
    // the first scan sees Lydia: the collection of her mode is taken over, without novelties
    let view = facade.collection();
    assert_eq!(
        (view.game_mode, view.state, view.novelties),
        (mode, CollectionState::Started, 0)
    );
    assert!(view.found > 0);
    assert_eq!(facade.mark_collection_seen(), Ok(0));
    assert_eq!(facade.collection_novelties(mode), 0);

    // a save that comes in: the next scan records its new finds in the same collection
    let _eikar = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\Eikar.d2s", EIKAR);
    facade.rescan_now();
    let novelties = facade.collection_novelties(mode);
    assert!(novelties > 0);
    assert_eq!(facade.collection().novelties, novelties);
    assert_eq!(
        facade.collection_novelties(GameMode::new(GameKind::Warlock, true)),
        0
    );
    assert_eq!(facade.mark_collection_seen(), Ok(novelties));
    assert_eq!(facade.collection_novelties(mode), 0);
    // the collection of each mode read once from the store, then kept in memory
    assert_eq!(fixture.collections.loads(), GameMode::ALL.len());
    assert_eq!(fixture.collections.writes(), 3);
}

#[tag(integration)]
#[test]
fn the_copies_of_the_collection_of_the_mode_shown_are_listed_newest_first() {
    let facade = with_collection_copies().facade();
    assert_eq!(
        facade.collection_copies(),
        Ok(vec![
            CollectionBackup {
                day: "20261216-ROTW".to_owned(),
                date: "2026-12-16".to_owned(),
                readable: true,
                started_at: Some(Timestamp::from_millis(2)),
                found: Some(3),
                dated_started_at: None,
                dated_unreadable: false,
                trophies: Some(0),
                current_won_as_trophy: false,
            },
            CollectionBackup {
                day: "20261215-ROTW".to_owned(),
                date: "2026-12-15".to_owned(),
                readable: false,
                started_at: None,
                found: None,
                dated_started_at: None,
                dated_unreadable: false,
                trophies: Some(0),
                current_won_as_trophy: false,
            },
        ])
    );
    // no folder of the copies set, or none on the disk
    for dir in [" ", "C:\\D2R\\elsewhere"] {
        let mut fixture = with_collection_copies();
        fixture.configured.backup_dir = dir.to_owned();
        assert_eq!(fixture.facade().collection_copies(), Ok(Vec::new()));
    }
    // a folder of the copies that cannot be listed
    let mut fixture = with_collection_copies();
    fixture.disk = fixture.disk.clone().with_unlistable(COPIES);
    assert!(matches!(
        fixture.facade().collection_copies(),
        Err(CollectionCopyError::Store(_))
    ));
}

#[tag(integration)]
#[test]
fn a_copy_restored_is_the_collection_of_the_mode_shown_at_once_and_the_scans_go_on_with_it() {
    let fixture = with_collection_copies();
    let facade = fixture.facade();
    let mode = GameMode::default();
    // the first scan recorded the finds of Lydia in the collection kept
    assert!(facade.collection().found > 5);
    let restored = facade
        .restore_collection("20261216-ROTW", None)
        .expect("restored");
    assert_eq!(
        restored,
        CollectionRestored {
            day: "20261216-ROTW".to_owned(),
            started_at: Timestamp::from_millis(2),
            found: 3,
            set_aside: Some(
                "C:\\data\\set-aside\\20260615\\collection-ROTW-100000.json".to_owned()
            ),
            dated: DatedOutcome::None,
            dated_set_aside: None,
            dated_won_as_trophy: false,
            trophies_added: 0,
        }
    );
    assert_eq!(
        fixture.collections.set_aside_files(),
        [(
            mode,
            PathBuf::from("C:\\data\\set-aside\\20260615\\collection-ROTW-100000.json")
        )]
    );
    let view = facade.collection();
    assert_eq!((view.found, view.novelties), (3, 3));
    assert_eq!(facade.collection_novelties(mode), 3);
    assert_eq!(
        fixture.collections.collection(mode),
        Some(runes_found(2, 3))
    );
    // the next scan records the finds of the saves in the collection restored
    facade.rescan_now();
    assert!(facade.collection().found > 3);
}

#[tag(integration)]
#[test]
fn only_a_readable_copy_of_a_backup_of_the_mode_shown_is_restored() {
    let fixture = with_collection_copies();
    let facade = fixture.facade();
    let kept = facade.collection();
    for day in [
        "20261217-EXPANSION-HC",
        "20261216",
        "notes",
        "..",
        "20261214-ROTW",
    ] {
        assert_eq!(
            facade.restore_collection(day, None),
            Err(CollectionCopyError::NotFound {
                day: day.to_owned()
            })
        );
    }
    assert_eq!(
        facade.restore_collection("20261215-ROTW", None),
        Err(CollectionCopyError::Unreadable {
            day: "20261215-ROTW".to_owned(),
            reason: "bad json".to_owned(),
        })
    );
    let mut unset = with_collection_copies();
    unset.configured.backup_dir = " ".to_owned();
    assert_eq!(
        unset.facade().restore_collection("20261216-ROTW", None),
        Err(CollectionCopyError::NotFound {
            day: "20261216-ROTW".to_owned()
        })
    );
    assert_eq!(facade.collection(), kept);
    assert_eq!(fixture.collections.set_aside_files(), []);
}

#[tag(integration)]
#[test]
fn a_collection_is_not_restored_while_a_copy_runs() {
    let fixture = with_collection_copies();
    let facade = Arc::new(fixture.facade());
    let (restored, restored_rx) = mpsc::channel();
    let during = facade.clone();
    fixture.target.during_next_copy(move || {
        restored
            .send(during.restore_collection("20261216-ROTW", None))
            .expect("test waiting");
    });
    facade.run_backup(BackupTrigger::Manual).expect("copied");
    assert_eq!(
        received(
            &restored_rx,
            "the answer asked during the copy of the backup"
        ),
        Err(CollectionCopyError::BackupRunning)
    );
    // once the copy is over
    assert!(facade.restore_collection("20261216-ROTW", None).is_ok());
}

#[tag(integration)]
#[test]
fn a_backup_is_not_deleted_nor_another_copy_restored_while_a_collection_is_restored() {
    let fixture = with_collection_copies();
    let facade = Arc::new(fixture.facade());
    let (answers, answers_rx) = mpsc::channel();
    let during = facade.clone();
    fixture.collections.during_next_set_aside(move || {
        let answer = captured(|| {
            (
                during.delete_backup("20261215-ROTW"),
                during.restore_collection("20261216-ROTW", None),
            )
        });
        answers.send(answer).expect("test waiting");
    });

    assert!(facade.restore_collection("20261216-ROTW", None).is_ok());

    let ((deleted, restored), logs) = answers_rx
        .recv_timeout(Duration::from_secs(10))
        .expect("asked during the restore");
    assert_eq!(deleted, Err(RestoreError::CollectionRestoreRunning));
    assert_eq!(restored, Err(CollectionCopyError::CollectionRestoreRunning));
    assert_eq!(
        logs,
        [
            (
                Level::INFO,
                "Deletion of the backup 20261215-ROTW refused: a restore of the collection is \
                 running"
                    .to_owned()
            ),
            (
                Level::INFO,
                "Restore of the collection of Reign of the Warlock, softcore from the backup \
                 20261216-ROTW refused: a restore of the collection is running"
                    .to_owned()
            )
        ]
    );
    assert_eq!(fixture.trash.trashed(), Vec::<PathBuf>::new());
    assert_eq!(fixture.collections.set_aside_files().len(), 1);
}
