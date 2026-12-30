//! The backups through the facade: listed, opened, read, deleted, and a character restored.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, mpsc};

use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use d2r_test_tag::tag;
use tracing::Level;

use crate::backup::BackupTrigger;
use crate::backup::restore::RestoreRequest;
use crate::backup::restore_dto::{BackupCopy, RestoreResult};
use crate::backup::restore_error::RestoreError;
use crate::collection::backup_copies::CollectionCopyError;
use crate::inbound::{
    Application, BackupCommands, CollectionCommands, RestoreCommands, SettingsCommands,
};
use crate::save_store::SaveStore;
use crate::saves_write_lock::SavesWriteLock;
use crate::scan::MiscItems;
use crate::scan::library::ScanTrigger;
use crate::scan::read_queries;
use crate::scan::sheet_choice::SheetChoice;
use crate::scan::snapshot::Snapshot;
use crate::settings::SettingsUpdate;
use crate::testing::bounded_wait::received;
use crate::testing::log_capture::captured;

use super::{
    COPIES, SECOND, T0, choose_mode, scan_settings, with_backups, with_collection_copies,
    with_lydia,
};

fn backup_copy(day: &str, date: &str, character_count: usize) -> BackupCopy {
    BackupCopy {
        day: day.to_owned(),
        date: date.to_owned(),
        character_count,
    }
}

#[tag(integration)]
#[test]
fn the_backups_are_the_dated_folders_of_the_folder_of_the_copies_of_the_settings() {
    let facade = with_backups().facade();
    assert_eq!(
        facade.backup_copies(),
        Ok(vec![
            backup_copy("20261216-ROTW", "2026-12-16", 2),
            backup_copy("20261215-ROTW", "2026-12-15", 1)
        ])
    );
}

#[tag(integration)]
#[test]
fn the_folder_of_the_copies_is_opened_in_the_explorer() {
    let fixture = with_backups();
    let facade = fixture.facade();
    let (opened, logged) = captured(|| facade.open_backup_folder());
    assert_eq!(opened, Ok(()));
    assert_eq!(fixture.folders.opened(), [PathBuf::from(COPIES)]);
    assert_eq!(
        logged,
        [(
            Level::INFO,
            "Backup folder opened in the Explorer: C:\\D2R\\copies".to_owned()
        )]
    );
}

#[tag(integration)]
#[test]
fn a_folder_of_the_copies_unset_or_missing_is_neither_opened_nor_created() {
    let mut unset = with_backups();
    unset.configured.backup_dir = " ".to_owned();
    let missing = with_lydia("en").with_copies(false);
    let (refusals, logged) =
        captured(|| [unset.facade(), missing.facade()].map(|facade| facade.open_backup_folder()));
    assert_eq!(
        refusals,
        [
            Err(RestoreError::NoBackupFolder),
            Err(RestoreError::BackupDirNotFound {
                dir: PathBuf::from(COPIES)
            })
        ]
    );
    assert_eq!(unset.folders.opened(), Vec::<PathBuf>::new());
    assert_eq!(missing.folders.opened(), Vec::<PathBuf>::new());
    assert!(!missing.disk.is_directory(Path::new(COPIES)));
    let refused: Vec<_> = logged
        .into_iter()
        .filter(|(_, message)| message.starts_with("Backup folder"))
        .collect();
    assert_eq!(
        refused,
        [
            (
                Level::INFO,
                "Backup folder not opened in the Explorer: no backup folder is set"
                    .to_owned()
            ),
            (
                Level::INFO,
                "Backup folder not opened in the Explorer: backup folder not found: C:\\D2R\\copies"
                    .to_owned()
            )
        ]
    );
}

#[tag(integration)]
#[test]
fn a_backup_of_the_mode_shown_is_opened_in_the_explorer() {
    let fixture = with_backups();
    let facade = fixture.facade();
    // the saves scanned first: their mode is the mode shown
    let _ = facade.snapshot(&scan_settings(&facade));
    let (opened, logged) = captured(|| facade.open_backup_copy_folder("20261216-ROTW"));
    assert_eq!(opened, Ok(()));
    assert_eq!(
        fixture.folders.opened(),
        [PathBuf::from("C:\\D2R\\copies\\20261216-ROTW")]
    );
    assert_eq!(
        logged,
        [(
            Level::INFO,
            "Backup folder opened in the Explorer: C:\\D2R\\copies\\20261216-ROTW".to_owned()
        )]
    );
}

#[tag(integration)]
#[test]
fn only_a_backup_listed_for_the_mode_shown_is_opened() {
    let fixture = with_backups();
    let facade = fixture.facade();
    let _ = facade.snapshot(&scan_settings(&facade));
    let refused = [
        "20261217-EXPANSION-HC",
        "20261216",
        "notes",
        "20261218-ROTW",
        "..\\copies\\20261216-ROTW",
        "C:\\D2R\\copies\\20261216-ROTW",
    ];
    let (refusals, logged) = captured(|| {
        refused
            .iter()
            .map(|day| facade.open_backup_copy_folder(day))
            .collect::<Vec<_>>()
    });
    assert_eq!(
        refusals,
        refused.map(|day| Err(RestoreError::BackupNotFound {
            day: day.to_owned()
        }))
    );
    assert_eq!(fixture.folders.opened(), Vec::<PathBuf>::new());
    assert_eq!(
        logged.first(),
        Some(&(
            Level::INFO,
            "Backup folder not opened in the Explorer: no backup of the day 20261217-EXPANSION-HC"
                .to_owned()
        ))
    );
    assert_eq!(logged.len(), refused.len(), "{logged:?}");
    let mut unset = with_backups();
    unset.configured.backup_dir = String::new();
    assert_eq!(
        unset.facade().open_backup_copy_folder("20261216-ROTW"),
        Err(RestoreError::NoBackupFolder)
    );
    assert_eq!(unset.folders.opened(), Vec::<PathBuf>::new());
}

#[tag(integration)]
#[test]
fn without_a_folder_of_the_copies_the_backups_are_refused() {
    let mut fixture = with_backups();
    fixture.configured.backup_dir = " ".to_owned();
    let facade = fixture.facade();
    assert_eq!(facade.backup_copies(), Err(RestoreError::NoBackupFolder));
    assert_eq!(
        facade.backup_characters("20261216-ROTW"),
        Err(RestoreError::NoBackupFolder)
    );
    assert_eq!(
        facade.backup_character("20261216-ROTW", "", "Lydia", &SheetChoice::default()),
        Err(RestoreError::NoBackupFolder)
    );
    assert_eq!(
        facade.restore_character(lydia_of_the_15th()),
        Err(RestoreError::NoBackupFolder)
    );
    assert_eq!(
        facade.delete_backup("20261216-ROTW"),
        Err(RestoreError::NoBackupFolder)
    );
}

#[tag(integration)]
#[test]
fn a_backup_of_the_mode_shown_is_sent_to_the_recycle_bin() {
    let fixture = with_backups();
    let facade = fixture.facade();
    assert_eq!(facade.delete_backup("20261215-ROTW"), Ok(()));
    assert_eq!(
        fixture.trash.trashed(),
        [PathBuf::from("C:\\D2R\\copies\\20261215-ROTW")]
    );
    for day in ["20261216", "20261217-EXPANSION-HC", "notes", ".."] {
        assert_eq!(
            facade.delete_backup(day),
            Err(RestoreError::BackupNotFound {
                day: day.to_owned()
            })
        );
    }
    assert_eq!(fixture.trash.trashed().len(), 1);
}

#[tag(integration)]
#[test]
fn a_backup_is_not_deleted_while_a_copy_runs() {
    let fixture = with_backups();
    let facade = Arc::new(fixture.facade());
    let (deleted, deleted_rx) = mpsc::channel();
    let during = facade.clone();
    fixture.target.during_next_copy(move || {
        let refused = captured(|| during.delete_backup("20261215-ROTW"));
        deleted.send(refused).expect("test waiting");
    });
    facade.run_backup(BackupTrigger::Manual).expect("copied");
    let (refused, logs) = received(
        &deleted_rx,
        "the answer asked during the copy of the backup",
    );
    assert_eq!(refused, Err(RestoreError::BackupRunning));
    assert_eq!(
        logs,
        [(
            Level::INFO,
            "Deletion of the backup 20261215-ROTW refused: a backup is running".to_owned()
        )]
    );
    assert_eq!(fixture.trash.trashed(), Vec::<PathBuf>::new());
    // once the copy is over
    assert_eq!(facade.delete_backup("20261215-ROTW"), Ok(()));
}

#[tag(integration)]
#[test]
fn a_deletion_of_a_backup_is_named_by_the_refusals_it_causes_and_a_restore_of_a_character_runs() {
    let fixture = with_collection_copies();
    let facade = Arc::new(fixture.facade());
    let (answers, answers_rx) = mpsc::channel();
    let during = facade.clone();
    fixture.trash.during_next_send(move || {
        let answer = captured(|| {
            (
                during.delete_backup("20261215-ROTW"),
                during.restore_collection("20261216-ROTW", None),
                during.restore_character(lydia_of_the_15th()).map(|_| ()),
            )
        });
        answers.send(answer).expect("test waiting");
    });

    assert_eq!(facade.delete_backup("20261216-ROTW"), Ok(()));

    let ((deleted, restored, character), logs) =
        answers_rx.try_recv().expect("asked during the deletion");
    assert_eq!(deleted, Err(RestoreError::BackupDeletionRunning));
    assert_eq!(restored, Err(CollectionCopyError::BackupDeletionRunning));
    // a restore of a character does not touch the backups: it is not refused
    assert_eq!(character, Ok(()));
    assert_eq!(
        logs[..2],
        [
            (
                Level::INFO,
                "Deletion of the backup 20261215-ROTW refused: a backup deletion is running"
                    .to_owned()
            ),
            (
                Level::INFO,
                "Restore of the collection of Reign of the Warlock, softcore from the backup \
                 20261216-ROTW refused: a backup deletion is running"
                    .to_owned()
            )
        ]
    );
    assert_eq!(
        fixture.trash.trashed(),
        [PathBuf::from("C:\\D2R\\copies\\20261216-ROTW")]
    );
    assert_eq!(fixture.collections.set_aside_files(), []);
}

#[tag(integration)]
#[test]
fn the_characters_of_a_backup_are_read_with_their_folders() {
    let facade = with_backups().facade();
    let characters = facade.backup_characters("20261216-ROTW").unwrap();
    assert_eq!(
        characters
            .iter()
            .map(|character| (
                character.name.as_str(),
                character.folder.as_str(),
                character.archived
            ))
            .collect::<Vec<_>>(),
        [("Lydia", "", false), ("Eikar", "Mules", true)]
    );
    assert!(
        facade
            .backup_character("20261216-ROTW", "Mules", "Eikar", &SheetChoice::default())
            .is_ok()
    );
}

#[tag(integration)]
#[test]
fn the_backups_are_those_of_the_mode_chosen_even_without_saves_of_it() {
    // the saves hold Lydia only, of Reign of the Warlock, softcore
    let facade = with_backups().facade();
    choose_mode(&facade, GameKind::Expansion, true);
    assert_eq!(
        facade.backup_copies(),
        Ok(vec![backup_copy("20261217-EXPANSION-HC", "2026-12-17", 1)])
    );
    assert_eq!(
        facade
            .backup_characters("20261217-EXPANSION-HC")
            .map(|characters| characters.len()),
        Ok(1)
    );
    let not_found = |day: &str| RestoreError::BackupNotFound {
        day: day.to_owned(),
    };
    assert_eq!(
        facade.backup_characters("20261216-ROTW"),
        Err(not_found("20261216-ROTW"))
    );
    assert_eq!(
        facade.restore_character(lydia_of_the_15th()),
        Err(not_found("20261215-ROTW"))
    );
}

#[tag(integration)]
#[test]
fn a_character_of_a_backup_is_read_as_in_the_saves_in_the_languages_of_the_settings() {
    let mut fixture = with_backups();
    fixture.configured.language = "fr".to_owned();
    let facade = fixture.facade();
    facade
        .update_settings(&SettingsUpdate {
            show_misc_items: Some(true),
            ..SettingsUpdate::default()
        })
        .unwrap();
    let live = facade.snapshot(&scan_settings(&facade));
    let live_lydia = read_queries::character(&live, "", "Lydia", &SheetChoice::default()).unwrap();
    assert_eq!(
        (live.languages.ui, live.languages.items, live.misc_items),
        (Language::Fr, Language::En, MiscItems::Listed)
    );

    let lydia = facade
        .backup_character("20261215-ROTW", "", "lydia", &SheetChoice::default())
        .unwrap();

    assert_eq!(lydia, live_lydia);
    assert_eq!(
        facade.backup_characters("20261215-ROTW"),
        Ok(vec![live_lydia.character])
    );
}

#[tag(integration)]
#[test]
fn an_unknown_backup_or_character_of_a_backup_is_not_found() {
    let facade = with_backups().facade();
    let not_found = |day: &str| RestoreError::BackupNotFound {
        day: day.to_owned(),
    };
    for day in [
        "20261217-ROTW",
        "notes",
        "..\\20261216-ROTW",
        "20261216",
        "20261217-EXPANSION-HC",
    ] {
        assert_eq!(facade.backup_characters(day), Err(not_found(day)));
        assert_eq!(
            facade.backup_character(day, "", "Lydia", &SheetChoice::default()),
            Err(not_found(day))
        );
    }
    let character_not_found = |name: &str| {
        Err(RestoreError::CharacterNotFound {
            name: name.to_owned(),
            day: "20261216-ROTW".to_owned(),
        })
    };
    assert_eq!(
        facade.backup_character("20261216-ROTW", "", "Eikar", &SheetChoice::default()),
        character_not_found("Eikar")
    );
    assert_eq!(
        facade.backup_character("20261216-ROTW", "Mules", "Ilda", &SheetChoice::default()),
        character_not_found("Ilda")
    );
    assert_eq!(
        facade
            .backup_character("20261216-ROTW", "Mules", "Eikar", &SheetChoice::default())
            .map(|eikar| eikar.character.id),
        Ok("Mules/Eikar".to_owned())
    );
}

/// The characters of `snapshot`: name, folder.
fn characters_of(snapshot: &Snapshot) -> Vec<(String, String)> {
    snapshot
        .characters
        .iter()
        .map(|character| (character.name.clone(), character.folder.clone()))
        .collect()
}

#[tag(integration)]
#[test]
fn a_restored_character_is_seen_by_the_next_snapshot_of_the_saves() {
    let fixture = with_backups();
    let facade = fixture.facade();
    let before = facade.snapshot(&scan_settings(&facade));
    assert_eq!(
        characters_of(&before),
        [("Lydia".to_owned(), String::new())]
    );

    let restored = facade.restore_character(RestoreRequest {
        day: "20261216-ROTW",
        folder: Some("Mules"),
        name: "Eikar",
    });

    assert_eq!(
        restored,
        Ok(RestoreResult {
            name: "Eikar".to_owned(),
            folder: "Mules".to_owned(),
            replaced: false,
            set_aside: None,
            files: vec!["Eikar.d2s".to_owned()],
        })
    );
    let after = facade.snapshot(&scan_settings(&facade));
    assert_eq!(facade.last_scan_trigger(), Some(ScanTrigger::Change));
    assert_eq!(
        characters_of(&after),
        [
            ("Lydia".to_owned(), String::new()),
            ("Eikar".to_owned(), "Mules".to_owned())
        ]
    );
}

/// Lydia, at the top of the backup of the 15th.
fn lydia_of_the_15th() -> RestoreRequest<'static> {
    RestoreRequest {
        day: "20261215-ROTW",
        folder: None,
        name: "Lydia",
    }
}

#[tag(integration)]
#[test]
fn a_restore_sets_the_current_character_aside_under_the_lock_of_the_writes() {
    // the state of the lock, seen when the current Lydia is copied aside
    let lock: Arc<OnceLock<SavesWriteLock>> = Arc::default();
    let seen: Arc<Mutex<Vec<bool>>> = Arc::default();
    let mut fixture = with_backups();
    let (shared, held) = (Arc::clone(&lock), Arc::clone(&seen));
    fixture.disk = fixture.disk.clone().with_before_first_write(move || {
        let is_held = shared.get().expect("lock of the facade").is_held();
        held.lock().expect("seen").push(is_held);
    });
    fixture.clock.set(T0 + 75 * SECOND);
    let facade = fixture.facade();
    lock.set(facade.writes.clone()).expect("lock set once");

    let restored = facade.restore_character(lydia_of_the_15th());

    assert_eq!(
        restored,
        Ok(RestoreResult {
            name: "Lydia".to_owned(),
            folder: String::new(),
            replaced: true,
            set_aside: Some("C:\\data\\set-aside\\20260615\\Lydia-100115".to_owned()),
            files: vec!["Lydia.d2s".to_owned()],
        })
    );
    assert_eq!(*seen.lock().expect("seen"), [true]);
    assert!(!facade.writes.is_held());
    assert_eq!(
        fixture
            .disk
            .names("C:\\data\\set-aside\\20260615\\Lydia-100115"),
        ["Lydia.d2s"]
    );
}

#[tag(integration)]
#[test]
fn a_restore_is_refused_while_the_game_runs_or_without_the_folder_of_the_saves() {
    let fixture = with_backups();
    fixture.game.set_running(true);
    assert_eq!(
        fixture.facade().restore_character(lydia_of_the_15th()),
        Err(RestoreError::GameRunning)
    );
    let mut fixture = with_backups();
    fixture.configured.saves_dir = "C:\\D2R\\gone".to_owned();
    assert_eq!(
        fixture.facade().restore_character(lydia_of_the_15th()),
        Err(RestoreError::SavesDirNotFound {
            dir: PathBuf::from("C:\\D2R\\gone")
        })
    );
}
