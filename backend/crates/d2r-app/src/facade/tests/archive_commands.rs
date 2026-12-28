//! The archiving through the facade: the folders of the saves and the characters moved, and the writes that wait for a reading of the saves.

use std::path::Path;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use d2r_test_tag::tag;

use crate::archive::{ArchiveError, CharacterRef};
use crate::backup::BackupTrigger;
use crate::inbound::{Application, ArchiveCommands, BackupCommands};
use crate::scan::library::ScanTrigger;
use crate::testing::bounded_wait::received;

use super::{FakeGit, Fixture, LYDIA, SAVES, scan_settings, with_lydia};

#[tag(unit)]
#[test]
fn a_folder_created_renamed_then_deleted_changes_the_disk_and_the_snapshot() {
    let fixture = Fixture::new();
    let facade = fixture.facade();
    let saves = Path::new(SAVES);
    facade.snapshot(&scan_settings(&facade));

    facade.create_folder(saves, Some("Old")).unwrap();
    assert_eq!(fixture.disk.names(SAVES), ["Old"]);
    let snapshot = facade.snapshot(&scan_settings(&facade));
    assert_eq!(facade.last_scan_trigger(), Some(ScanTrigger::Change));
    let names: Vec<&str> = snapshot.folders.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["", "Old"]);

    facade
        .rename_folder(saves, "Old", Some("New"), false)
        .unwrap();
    assert_eq!(fixture.disk.names(SAVES), ["New"]);

    facade.delete_folder(saves, "New").unwrap();
    assert!(fixture.disk.names(SAVES).is_empty());
    let snapshot = facade.snapshot(&scan_settings(&facade));
    assert_eq!(snapshot.folders.len(), 1);
}

#[tag(integration)]
#[test]
fn a_folder_holding_only_saves_of_other_modes_is_not_deleted_and_the_refusal_says_so() {
    let mut fixture = with_lydia("en");
    fixture.disk = fixture
        .disk
        .clone()
        .with_folder("C:\\D2R\\saves\\Hardcore")
        .with_folder("C:\\D2R\\saves\\Notes")
        .with_file(
            "C:\\D2R\\saves\\Hardcore\\TestHardcore.d2s",
            include_bytes!("../../../../../testdata/saves/TestHardcore.d2s"),
        )
        .with_file("C:\\D2R\\saves\\Notes\\notes.txt", "notes")
        .with_folder("C:\\D2R\\saves\\Stash")
        .with_file(
            "C:\\D2R\\saves\\Stash\\SharedStashHardCoreV2.d2i",
            include_bytes!("../../../../../testdata/saves/SharedStashHardCoreV2.d2i"),
        );
    let facade = fixture.facade();
    let saves = Path::new(SAVES);

    assert_eq!(
        facade.delete_folder(saves, "Hardcore"),
        Err(ArchiveError::FolderHoldsOtherModes {
            name: "Hardcore".to_owned()
        })
    );
    // a folder holding no save at all, or only a shared stash, ignored there, is merely not
    // empty
    for name in ["Notes", "Stash"] {
        assert_eq!(
            facade.delete_folder(saves, name),
            Err(ArchiveError::FolderNotEmpty {
                name: name.to_owned()
            })
        );
    }
    assert_eq!(
        fixture.disk.names("C:\\D2R\\saves\\Hardcore"),
        ["TestHardcore.d2s"]
    );
}

#[tag(unit)]
#[test]
fn a_character_moves_to_an_archive_folder_unless_the_game_runs() {
    let mut fixture = Fixture::new();
    fixture.disk = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\Hero.d2s", "save");
    fixture.game.set_running(true);
    let facade = fixture.facade();
    let saves = Path::new(SAVES);
    let hero = [CharacterRef {
        folder: None,
        name: "Hero".to_owned(),
    }];

    assert_eq!(
        facade.move_characters(saves, &hero, "Old", true, false),
        Err(ArchiveError::GameRunning)
    );
    assert_eq!(fixture.disk.names(SAVES), ["Hero.d2s"]);

    let moved = facade
        .move_characters(saves, &hero, "Old", true, true)
        .unwrap();

    assert_eq!(moved[0].files, ["Hero.d2s"]);
    assert_eq!(fixture.disk.names("C:\\D2R\\saves\\Old"), ["Hero.d2s"]);
}

#[tag(integration)]
#[test]
fn a_write_of_the_saves_waits_while_the_copy_then_git_read_them() {
    // the copy, then `git add`, read the saves; meanwhile, a folder created by the archiving
    // (a write of the saves, like a move of items) waits for the end of each reading
    let mut fixture = Fixture::new().with_copies(false);
    fixture.configured.backup_git = true;
    // a save, so that a dated folder is filled
    let _ = fixture
        .disk
        .clone()
        .with_file(&format!("{SAVES}\\Lydia.d2s"), LYDIA);
    let (reading, reading_rx) = mpsc::channel();
    let (end_copy, end_copy_rx) = mpsc::channel::<()>();
    let (end_add, end_add_rx) = mpsc::channel::<()>();
    let copying = reading.clone();
    fixture.target.during_next_copy(move || {
        copying.send("copy").expect("test waiting");
        received(&end_copy_rx, "the release of the copy by the test");
    });
    fixture.git = FakeGit::repository(move || {
        reading.send("add").expect("test waiting");
        received(&end_add_rx, "the release of `git add` by the test");
    });
    let facade = fixture.facade();
    let saves = Path::new(SAVES);
    thread::scope(|scope| {
        let backup = scope.spawn(|| facade.run_backup(BackupTrigger::Manual));
        let mut writes = Vec::new();
        let mut ended = Vec::new();
        for (step, end, folder) in [("copy", end_copy, "A"), ("add", end_add, "B")] {
            let read = reading_rx.recv_timeout(Duration::from_secs(10));
            assert_eq!(read, Ok(step));
            let (done, done_rx) = mpsc::channel();
            let facade = &facade;
            writes.push(scope.spawn(move || {
                let created = facade.create_folder(saves, Some(folder));
                let _ = done.send(());
                created
            }));
            // a write that does not wait for the reading ends now, during it
            ended.push(done_rx.recv_timeout(Duration::from_millis(200)).is_ok());
            end.send(()).expect("reading waiting");
        }
        assert_eq!(backup.join().expect("backup"), Ok(()));
        for write in writes {
            assert_eq!(write.join().expect("write"), Ok(()));
        }
        assert_eq!(
            ended,
            [false, false],
            "a write ran during a reading of the saves"
        );
    });
    assert_eq!(fixture.disk.names(SAVES), ["A", "B", "Lydia.d2s"]);
}
