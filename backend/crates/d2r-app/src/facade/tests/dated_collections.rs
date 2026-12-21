//! The dated collections through the facade: copied by each backup, kept in memory as the data
//! folder holds them after an import or a restore, put back by a restore of a backup of the
//! collection, and their start and deletion refused while a backup or a work runs.

use std::collections::BTreeMap;
use std::path::PathBuf;

use d2r_core::game_mode::GameMode;

use super::{COPIES, T0, with_backups};
use crate::backup::BackupTrigger;
use crate::collection::trophy::Trophy;
use crate::inbound::BackupCommands;
use crate::time::timestamp::Timestamp;

/// The dated folder of the backups of the mode shown on the day of [`T0`].
fn day_of_t0() -> PathBuf {
    PathBuf::from(COPIES).join("20260615-ROTW")
}

/// A trophy started at `millis`, without finds.
fn trophy(millis: i64) -> Trophy {
    Trophy::restore(
        Timestamp::from_millis(millis),
        Timestamp::from_millis(millis + 1),
        BTreeMap::new(),
    )
}

#[test]
fn a_backup_copies_the_collection_the_dated_collection_and_the_trophies_of_the_mode() {
    let mut fixture = with_backups();
    fixture.dated_collections = fixture
        .dated_collections
        .clone()
        .with_trophy(GameMode::default(), trophy(1));
    let facade = fixture.facade();
    facade.start_dated_collection().expect("started");

    facade.run_backup(BackupTrigger::Manual).expect("copied");

    let day = day_of_t0();
    let file = |name: &str| day.join(name).display().to_string();
    assert!(fixture.collections.copy(&file("collection.json")).is_some());
    assert_eq!(
        fixture
            .collections
            .dated_copy(&file("collection-dated.json"))
            .map(|dated| dated.started_at()),
        Some(Timestamp::from_millis(T0))
    );
    assert_eq!(
        fixture
            .collections
            .trophies_copy(&file("collection-trophies.json")),
        Some(vec![trophy(1)])
    );
}
