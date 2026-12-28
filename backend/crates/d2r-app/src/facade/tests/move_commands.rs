//! The item move through the facade: its previews, its execution and the lock of the writes.

use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock, mpsc};
use std::thread;
use std::time::Duration;

use d2r_core::move_buffer::content_hash;
use d2r_core::placement::{Cell, Refusal};
use d2r_core::scan_labels::Location;
use d2r_save::character::read_d2s;
use d2r_save::item_position::{Placement, StoragePage};
use d2r_test_tag::tag;

use crate::archive::CharacterRef;
use crate::inbound::{
    Application, ArchiveCommands, BufferCommands, MoveCommands, SettingsCommands,
};
use crate::item_move::buffer::BufferError;
use crate::item_move::move_service::{Destination, ItemMoveError, MovePreview, SeriesMove, Target};
use crate::saves_write_lock::SavesWriteLock;
use crate::scan::item_id::OwnerId;
use crate::scan::item_key::ItemKey;
use crate::scan::items_dto::ContentHash;
use crate::scan::library::ScanTrigger;
use crate::scan::snapshot::Snapshot;
use crate::settings::SettingsUpdate;
use crate::testing::bounded_wait::received;

use super::{
    EIKAR, Fixture, LYDIA, SAVES, STASH, game_key, lydia_tome, save, scan_settings, unknown_item,
    with_lydia,
};

/// The first item of Eikar, a charm.
fn eikar_charm() -> ItemKey {
    game_key(EIKAR, 0)
}

/// The cell (5, 5) of Lydia's personal stash, free.
fn lydia_stash() -> Destination {
    Destination {
        owner: OwnerId {
            folder: String::new(),
            name: "Lydia".to_owned(),
        },
        target: Target::Grid {
            page: StoragePage::Stash,
            cell: Some(Cell { x: 5, y: 5 }),
        },
    }
}

/// Hash of Eikar's charm, as a move sees it.
fn charm_hash() -> u64 {
    let charm = read_d2s(EIKAR).unwrap().items[0].byte_range.clone();
    content_hash(&EIKAR[charm])
}

/// Eikar's charm on the cell (5, 5) of a personal stash.
fn charm_in_the_stash() -> MovePreview {
    MovePreview {
        placement: Placement::Stored {
            page: StoragePage::Stash,
            x: 5,
            y: 5,
        },
        warnings: Vec::new(),
        item_hash: charm_hash(),
    }
}

/// A fixture whose saves folder holds Eikar and Lydia, the items named in English.
fn with_eikar_and_lydia() -> Fixture {
    let mut fixture = with_lydia("en");
    fixture.disk = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\Eikar.d2s", EIKAR);
    fixture
}

/// Owner, location and cell of the items whose content hash is `hash` in `snapshot`.
fn items_of_hash(snapshot: &Snapshot, hash: u64) -> Vec<(String, Location, u16, u16)> {
    snapshot
        .items
        .iter()
        .filter(|item| item.record.content_hash == ContentHash(hash))
        .map(|item| {
            let record = &item.record;
            (
                record.owner_name.clone(),
                record.location,
                record.x,
                record.y,
            )
        })
        .collect()
}

#[tag(integration)]
#[test]
fn a_move_is_previewed_in_the_saves_folder_of_the_settings_without_writing() {
    let fixture = with_eikar_and_lydia();
    let facade = fixture.facade();

    let previewed = facade.preview_move(&eikar_charm(), &lydia_stash());

    assert_eq!(previewed, Ok(charm_in_the_stash()));
    assert_eq!(fixture.disk.names(SAVES), ["Eikar.d2s", "Lydia.d2s"]);
    assert_eq!(save(&fixture.disk, "Eikar.d2s"), EIKAR);
    assert_eq!(save(&fixture.disk, "Lydia.d2s"), LYDIA);
    // the game of the probe refuses it
    fixture.game.set_running(true);
    let refused = fixture
        .facade()
        .preview_move(&eikar_charm(), &lydia_stash());
    assert_eq!(refused, Err(ItemMoveError::GameRunning));
    assert_eq!(
        facade.preview_move(&unknown_item(), &lydia_stash()),
        Err(ItemMoveError::UnknownItem(unknown_item()))
    );
}

#[tag(integration)]
#[test]
fn a_series_is_previewed_in_the_saves_folder_of_the_settings_without_writing() {
    let fixture = with_eikar_and_lydia();
    let facade = fixture.facade();
    let lydia_stash = lydia_stash();
    let charm = SeriesMove {
        item: eikar_charm(),
        target: lydia_stash.target,
    };
    let unknown = SeriesMove {
        item: unknown_item(),
        target: lydia_stash.target,
    };
    // the same charm twice on the same cell: the second finds the cell taken by the first; an
    // unknown item between them is refused alone
    let previewed =
        facade.preview_move_series(&lydia_stash.owner, &[charm.clone(), unknown.clone(), charm]);

    assert_eq!(
        previewed,
        Ok(vec![
            Ok(charm_in_the_stash()),
            Err(ItemMoveError::UnknownItem(unknown_item())),
            Err(ItemMoveError::Cell(Refusal::Occupied))
        ])
    );
    // a series of unknown items only
    assert_eq!(
        facade.preview_move_series(&lydia_stash.owner, &[unknown]),
        Ok(vec![Err(ItemMoveError::UnknownItem(unknown_item()))])
    );
    assert_eq!(fixture.disk.names(SAVES), ["Eikar.d2s", "Lydia.d2s"]);
    assert_eq!(save(&fixture.disk, "Eikar.d2s"), EIKAR);
    assert_eq!(save(&fixture.disk, "Lydia.d2s"), LYDIA);
}

#[tag(integration)]
#[test]
fn an_executed_move_rewrites_the_saves_and_the_next_snapshot_sees_the_item_moved() {
    let fixture = with_eikar_and_lydia();
    let facade = fixture.facade();
    let before = facade.snapshot(&scan_settings(&facade));
    let charm = items_of_hash(&before, charm_hash());
    assert_eq!(charm.len(), 1);
    assert_eq!(charm[0].0, "Eikar");

    assert_eq!(
        facade.execute_move(&unknown_item(), charm_hash(), &lydia_stash()),
        Err(ItemMoveError::UnknownItem(unknown_item()))
    );
    let executed = facade.execute_move(&eikar_charm(), charm_hash(), &lydia_stash());

    assert_eq!(executed, Ok(charm_in_the_stash()));
    assert_eq!(
        fixture.disk.names(SAVES),
        ["Eikar.d2s", "Eikar.d2s.bak", "Lydia.d2s", "Lydia.d2s.bak"]
    );
    assert_eq!(save(&fixture.disk, "Eikar.d2s.bak"), EIKAR);
    assert_eq!(save(&fixture.disk, "Lydia.d2s.bak"), LYDIA);
    let after = facade.snapshot(&scan_settings(&facade));
    assert_eq!(facade.last_scan_trigger(), Some(ScanTrigger::Change));
    assert_eq!(
        items_of_hash(&after, charm_hash()),
        [("Lydia".to_owned(), Location::Stash, 5, 5)]
    );
}

#[tag(integration)]
#[test]
fn a_move_waits_for_the_end_of_a_write_of_the_saves() {
    // an archiving holds the lock of the writes while it moves Hero; the move of the charm
    // waits for its end
    let (archiving, archiving_rx) = mpsc::channel();
    let (end_archiving, end_archiving_rx) = mpsc::channel::<()>();
    let mut fixture = with_eikar_and_lydia();
    fixture.disk = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\Hero.d2s", "save")
        .with_before_first_write(move || {
            archiving.send(()).expect("test waiting");
            received(
                &end_archiving_rx,
                "the release of the archiving by the test",
            );
        });
    let facade = fixture.facade();
    let saves = Path::new(SAVES);
    let hero = [CharacterRef {
        folder: None,
        name: "Hero".to_owned(),
    }];
    thread::scope(|scope| {
        let facade = &facade;
        let archive = scope.spawn(move || facade.move_characters(saves, &hero, "Old", true, false));
        assert_eq!(archiving_rx.recv_timeout(Duration::from_secs(10)), Ok(()));
        let (done, done_rx) = mpsc::channel();
        let moving = scope.spawn(move || {
            let executed = facade.execute_move(&eikar_charm(), charm_hash(), &lydia_stash());
            let _ = done.send(());
            executed
        });
        // a move that does not wait for the archiving ends now, during it
        let during_the_archiving = done_rx.recv_timeout(Duration::from_millis(200)).is_ok();
        let saves_during = save(&fixture.disk, "Eikar.d2s");
        end_archiving.send(()).expect("archiving waiting");
        assert!(archive.join().expect("archive").is_ok());
        assert_eq!(moving.join().expect("move"), Ok(charm_in_the_stash()));
        assert!(!during_the_archiving, "the move ran during the archiving");
        assert_eq!(saves_during, EIKAR);
    });
    assert_eq!(fixture.disk.names("C:\\D2R\\saves\\Old"), ["Hero.d2s"]);
    assert_ne!(save(&fixture.disk, "Eikar.d2s"), EIKAR);
}

#[tag(integration)]
#[test]
fn the_lock_of_the_writes_is_held_during_each_rewrite_of_a_move() {
    // the state of the lock, seen at each safety copy and each temporary write of the move
    let lock: Arc<OnceLock<SavesWriteLock>> = Arc::default();
    let seen: Arc<Mutex<Vec<bool>>> = Arc::default();
    let mut fixture = with_eikar_and_lydia();
    let (shared, held) = (Arc::clone(&lock), Arc::clone(&seen));
    fixture.disk = fixture.disk.clone().with_on_rewrite(move || {
        let is_held = shared.get().expect("lock of the facade").is_held();
        held.lock().expect("seen").push(is_held);
    });
    let facade = fixture.facade();
    lock.set(facade.writes.clone()).expect("lock set once");

    let executed = facade.execute_move(&eikar_charm(), charm_hash(), &lydia_stash());

    assert_eq!(executed, Ok(charm_in_the_stash()));
    // two safety copies, then two temporary writes
    assert_eq!(*seen.lock().expect("seen"), [true; 4]);
    assert!(!facade.writes.is_held());
}

/// The top left cell of the empty fourth tab of the shared stash `ModernShared.d2i`.
fn shared_stash() -> Destination {
    Destination {
        owner: OwnerId {
            folder: String::new(),
            name: "ModernShared.d2i".to_owned(),
        },
        target: Target::StashTab {
            tab: 4,
            cell: Some(Cell { x: 0, y: 0 }),
        },
    }
}

#[tag(integration)]
#[test]
fn the_move_and_the_buffer_take_a_misc_item_to_a_shared_stash_only_once_the_settings_list_them() {
    let mut fixture = with_lydia("en");
    fixture.disk = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\ModernShared.d2i", STASH);
    let facade = fixture.facade();
    let tome_hash = {
        let tome = read_d2s(LYDIA).unwrap().items[33].byte_range.clone();
        content_hash(&LYDIA[tome])
    };
    let series = [SeriesMove {
        item: lydia_tome(),
        target: shared_stash().target,
    }];
    let hidden = || Err(ItemMoveError::HiddenItemToSharedStash);
    assert_eq!(
        facade.preview_move(&lydia_tome(), &shared_stash()),
        hidden()
    );
    assert_eq!(
        facade.preview_move_series(&shared_stash().owner, &series),
        Ok(vec![hidden()])
    );
    assert_eq!(
        facade.execute_move(&lydia_tome(), tome_hash, &shared_stash()),
        hidden()
    );
    assert_eq!(
        facade.add_to_buffer(&lydia_tome()),
        Err(BufferError::HiddenItemNotBufferable)
    );

    facade
        .update_settings(&SettingsUpdate {
            show_misc_items: Some(true),
            ..SettingsUpdate::default()
        })
        .unwrap();

    let in_the_tab = MovePreview {
        placement: Placement::Stored {
            page: StoragePage::Stash,
            x: 0,
            y: 0,
        },
        warnings: Vec::new(),
        item_hash: tome_hash,
    };
    assert_eq!(
        facade.preview_move(&lydia_tome(), &shared_stash()),
        Ok(in_the_tab.clone())
    );
    assert_eq!(
        facade.preview_move_series(&shared_stash().owner, &series),
        Ok(vec![Ok(in_the_tab.clone())])
    );
    assert!(facade.add_to_buffer(&lydia_tome()).is_ok());
    assert_eq!(
        facade.execute_move(&lydia_tome(), tome_hash, &shared_stash()),
        Ok(in_the_tab)
    );
}
