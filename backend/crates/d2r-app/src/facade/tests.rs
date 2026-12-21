use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, mpsc};
use std::time::Duration;
use std::{slice, thread};

use d2r_core::collection_catalogue::Catalogue;
use d2r_core::game_mode::{GameKind, GameMode};
use d2r_core::language::Language;
use d2r_core::move_buffer::content_hash;
use d2r_core::placement::{Cell, Refusal};
use d2r_core::scan_labels::Location;
use d2r_save::character::read_d2s;
use d2r_save::graft::{ListKind, remove_item};
use d2r_save::item_position::{Placement, StoragePage};
use d2r_save::stash::read_d2i;
use tracing::Level;

use super::{Adapters, AppFacade, Ports, Setup};
use crate::archive::{ArchiveError, CharacterRef};
use crate::backup::game_process::GameProbe;
use crate::backup::git_sync::{GitCall, GitCallError, GitClient, GitOutput};
use crate::backup::restore::RestoreRequest;
use crate::backup::restore_error::RestoreError;
use crate::backup::{BackupError, BackupTrigger};
use crate::collection::backup_copies::CollectionCopyError;
use crate::collection::dated_service::{DatedCollectionError, DatedOverview, DatedState};
use crate::collection::dated_store::{DatedCollectionStore, LoadedDatedCollection};
use crate::collection::mode_collection::{Collection, Origin, Recording, Sighting};
use crate::collection::rune_counts::RuneCounts;
use crate::collection::trophy::Trophy;
use crate::data::data_folder::DataFile;
use crate::export::format::ExportFormat;
use crate::export::inventory::ExportContent;
use crate::favourites::favourite_list::{FavouriteList, LastSeen, StoredFavourite};
use crate::favourites::favourites_service::FavouritesError;
use crate::history::history_store::HistoryPageSize;
use crate::inbound::{
    Application, ArchiveCommands, BackupCommands, BufferCommands, CollectionCommands, DataCommands,
    FavouritesCommands, Job, Jobs, LastCopy, LogCommands, MoveCommands, RestoreCommands,
    SettingsCommands, TrayFacade,
};
use crate::item_move::buffer::{BufferEntry, BufferError, ListedItem};
use crate::item_move::item_id::{ItemId, OwnerId};
use crate::item_move::item_key::ItemKey;
use crate::item_move::move_service::{Destination, ItemMoveError, MovePreview, SeriesMove, Target};
use crate::logs::recent_logs::LogQuery;
use crate::models::buffer::BufferView;
use crate::models::collection::{
    CollectionBackup, CollectionRestored, CollectionState, DatedOutcome,
};
use crate::models::dated_collections::{DatedCollectionStarted, DatedCollectionState, TrophyEntry};
use crate::models::favourites::{BufferedFavourites, FavouritesView};
use crate::models::items::{ContentHash, OwnerKind};
use crate::models::restore::{BackupCopy, RestoreResult};
use crate::save_store::SaveStore;
use crate::saves_write_lock::SavesWriteLock;
use crate::scan::library::{ScanSettings, ScanTrigger};
use crate::scan::read_queries;
use crate::scan::snapshot::Snapshot;
use crate::scan::{Languages, MiscItems};
use crate::settings::log_level::LogLevel;
use crate::settings::{BackupUpdate, ConfiguredSettings, SettingsError, SettingsUpdate};
use crate::testing::backup_target::FakeBackupTarget;
use crate::testing::clock::FakeClock;
use crate::testing::collection_store::FakeCollectionStore;
use crate::testing::data_folder::FakeDataFolder;
use crate::testing::dated_collection_store::FakeDatedCollectionStore;
use crate::testing::disk::FakeDisk;
use crate::testing::favourites_store::FakeFavouritesStore;
use crate::testing::folder_opener::FakeFolderOpener;
use crate::testing::history_store::FakeHistoryStore;
use crate::testing::log_capture::captured;
use crate::testing::log_files::FakeLogFiles;
use crate::testing::log_levels::FakeLogLevels;
use crate::testing::move_buffer_store::FakeMoveBufferStore;
use crate::testing::settings_store::FakeSettingsStore;
use crate::testing::table_writer::FakeTableWriter;
use crate::testing::trash::FakeTrash;
use crate::time::clock::Clock;
use crate::time::timestamp::Timestamp;

mod data_commands;
mod dated_collections;

/// 2026-06-15 10:00 UTC.
const T0: i64 = 1_781_517_600_000;
const SECOND: i64 = 1000;
const MINUTE: i64 = 60 * SECOND;
const SAVES: &str = "C:\\D2R\\saves";
const COPIES: &str = "C:\\D2R\\copies";
const LYDIA: &[u8] = include_bytes!("../../../../testdata/saves/Lydia.d2s");
const EIKAR: &[u8] = include_bytes!("../../../../testdata/saves/Eikar.d2s");
const STASH: &[u8] = include_bytes!("../../../../testdata/saves/ModernSharedStashSoftCoreV2.d2i");
const EXPANSION_HC: &[u8] = include_bytes!("../../../../testdata/saves/TestExpensionHC.d2s");
const SHARED_EXPANSION_HC: &[u8] =
    include_bytes!("../../../../testdata/saves/SharedStashHardCoreV2.d2i");

/// The game, running or not as the test says; its clones share it.
#[derive(Clone, Default)]
struct FakeGame(Arc<AtomicBool>);

impl FakeGame {
    fn set_running(&self, running: bool) {
        self.0.store(running, Ordering::SeqCst);
    }
}

impl GameProbe for FakeGame {
    fn is_running(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// What a fake git repository does during its next `git add`.
type DuringAdd = Arc<Mutex<Option<Box<dyn FnOnce() + Send>>>>;

/// git, missing, unless [`FakeGit::repository`] makes it a repository; its clones share it.
#[derive(Clone, Default)]
struct FakeGit(Option<DuringAdd>);

impl FakeGit {
    /// A repository where every command succeeds without output (nothing to commit, a
    /// push), that runs `action` during its next `git add`.
    fn repository(action: impl FnOnce() + Send + 'static) -> Self {
        let action: Box<dyn FnOnce() + Send> = Box::new(action);
        FakeGit(Some(Arc::new(Mutex::new(Some(action)))))
    }
}

impl GitClient for FakeGit {
    fn run(&self, call: &GitCall) -> Result<GitOutput, GitCallError> {
        let Some(during_add) = &self.0 else {
            return Err(GitCallError::NotStarted {
                reason: "not found".to_owned(),
            });
        };
        if call.args.first().is_some_and(|command| command == "add") {
            let action = during_add.lock().expect("git").take();
            if let Some(action) = action {
                action();
            }
        }
        Ok(GitOutput {
            code: 0,
            output: String::new(),
        })
    }
}

/// The fakes of the ports.
struct FakePorts;

impl Ports for FakePorts {
    type Saves = FakeDisk;
    type Clock = FakeClock;
    type Histories = FakeHistoryStore;
    type Settings = FakeSettingsStore;
    type Game = FakeGame;
    type Target = FakeBackupTarget;
    type Git = FakeGit;
    type Csv = FakeTableWriter;
    type Xlsx = FakeTableWriter;
    type MoveBuffer = FakeMoveBufferStore;
    type Favourites = FakeFavouritesStore;
    type Collections = FakeCollectionStore;
    type DatedCollections = FakeDatedCollectionStore;
    type Data = FakeDataFolder;
    type LogLevels = FakeLogLevels;
    type LogFiles = FakeLogFiles;
    type Folders = Arc<FakeFolderOpener>;
    type Trash = Arc<FakeTrash>;
}

type Facade = AppFacade<FakePorts>;

/// The saves in an empty folder [`SAVES`], a scan every 10
/// minutes, no live check, no copy; the clock stays at [`T0`] until the test sets it.
struct Fixture {
    configured: ConfiguredSettings,
    user_profile: Option<PathBuf>,
    disk: FakeDisk,
    clock: FakeClock,
    histories: FakeHistoryStore,
    game: FakeGame,
    target: FakeBackupTarget,
    buffer: FakeMoveBufferStore,
    favourites: FakeFavouritesStore,
    collections: FakeCollectionStore,
    dated_collections: FakeDatedCollectionStore,
    data: FakeDataFolder,
    settings: FakeSettingsStore,
    git: FakeGit,
    log_levels: FakeLogLevels,
    log_files: FakeLogFiles,
    folders: Arc<FakeFolderOpener>,
    trash: Arc<FakeTrash>,
}

impl Fixture {
    fn new() -> Self {
        Fixture {
            configured: ConfiguredSettings {
                saves_dir: SAVES.to_owned(),
                scan_interval_minutes: 10,
                live_scan_seconds: 0,
                ..ConfiguredSettings::default()
            },
            user_profile: None,
            disk: FakeDisk::default().with_folder(SAVES),
            clock: FakeClock::new(T0, 0),
            histories: FakeHistoryStore::default(),
            game: FakeGame::default(),
            target: FakeBackupTarget::default(),
            buffer: FakeMoveBufferStore::default(),
            favourites: FakeFavouritesStore::default(),
            collections: FakeCollectionStore::default(),
            dated_collections: FakeDatedCollectionStore::default(),
            data: FakeDataFolder::default(),
            settings: FakeSettingsStore::empty(),
            git: FakeGit::default(),
            log_levels: FakeLogLevels::default(),
            log_files: FakeLogFiles::default(),
            folders: Arc::default(),
            trash: Arc::default(),
        }
    }

    /// Copies enabled into [`COPIES`], at startup if `on_startup`.
    fn with_copies(mut self, on_startup: bool) -> Self {
        self.configured.backup_enabled = true;
        self.configured.backup_dir = COPIES.to_owned();
        self.configured.backup_on_startup = on_startup;
        self
    }

    fn facade(&self) -> Facade {
        AppFacade::new(
            Adapters {
                saves: self.disk.clone(),
                clock: self.clock.clone(),
                histories: self.histories.clone(),
                settings: self.settings.clone(),
                game: self.game.clone(),
                backup_target: self.target.clone(),
                git: self.git.clone(),
                csv: FakeTableWriter::returning(b"csv"),
                xlsx: FakeTableWriter::returning(b"xlsx"),
                move_buffer: self.buffer.clone(),
                favourites: self.favourites.clone(),
                collections: self.collections.clone(),
                dated_collections: self.dated_collections.clone(),
                data: self.data.clone(),
                log_levels: self.log_levels.clone(),
                log_files: self.log_files.clone(),
                folders: self.folders.clone(),
                trash: self.trash.clone(),
            },
            &Setup {
                configured: &self.configured,
                user_profile: self.user_profile.as_deref(),
                user_home: Path::new("C:\\Users\\Home"),
                data_dir: PathBuf::from("C:\\data"),
                git_ssh_command: false,
            },
        )
    }

    /// Triggers of the scans written to the store of the histories, the oldest first.
    fn written_scans(&self) -> Vec<ScanTrigger> {
        self.histories
            .scans()
            .map_or_else(Vec::new, |h| h.runs.iter().map(|r| r.trigger).collect())
    }

    /// Triggers of the copies written to the store of the histories, the oldest first.
    fn written_copies(&self) -> Vec<BackupTrigger> {
        self.histories
            .backups()
            .map_or_else(Vec::new, |h| h.runs.iter().map(|r| r.run.trigger).collect())
    }
}

/// The scan settings of `facade`.
fn scan_settings(facade: &Facade) -> ScanSettings {
    ScanSettings::of(&facade.settings())
}

fn at(millis: i64) -> Option<Timestamp> {
    Some(Timestamp::from_millis(millis))
}

#[test]
fn without_a_folder_of_the_saves_it_is_looked_for_in_the_windows_profile() {
    let mut fixture = Fixture::new();
    let saves = "C:\\Users\\Hero\\Saved Games\\Diablo II Resurrected";
    fixture.disk = fixture.disk.clone().with_folder(saves);
    fixture.configured.saves_dir = String::new();
    fixture.user_profile = Some(PathBuf::from("C:\\Users\\Hero"));
    assert_eq!(fixture.facade().settings().saves_dir, PathBuf::from(saves));
}

#[test]
fn the_last_entries_of_the_logs_are_read_from_the_log_files() {
    let mut fixture = Fixture::new();
    fixture.log_files = FakeLogFiles::of(&[
        &["2026-12-18 13:20:56.508 INFO  [scan]       Current"],
        &["2026-12-18 13:20:55.000 WARN  [git]        Rolled"],
    ]);
    let logs = fixture.facade().recent_logs(&LogQuery::default());
    let messages: Vec<&str> = logs
        .entries
        .iter()
        .map(|entry| entry.message.as_str())
        .collect();
    assert_eq!(messages, ["Rolled", "Current"]);
    assert!(logs.categories.contains(&"scan"), "{:?}", logs.categories);
}

#[test]
fn the_folder_of_the_logs_of_the_data_folder_is_opened_from_the_routes_and_from_the_icon() {
    let fixture = Fixture::new();
    let facade = fixture.facade();
    LogCommands::open_logs_folder(&facade);
    TrayFacade::open_logs_folder(&facade);
    let logs = PathBuf::from("C:\\data\\logs");
    assert_eq!(fixture.folders.opened(), [logs.clone(), logs]);
}

#[test]
fn the_data_are_exported_from_the_data_folder_dated_by_the_clock() {
    let mut fixture = Fixture::new();
    fixture.data = FakeDataFolder::default().with_file(DataFile::Settings, b"{}");

    let exported = fixture.facade().export_data().expect("exported");

    assert_eq!(exported.name, "d2r-save-manager-data-20260615-100000.zip");
    assert_eq!(
        String::from_utf8(exported.bytes).expect("text"),
        format!("manifest {} {T0}\nsettings.json", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn the_level_of_the_logs_is_applied_once_the_settings_are_read_then_after_each_change() {
    let fixture = Fixture::new();
    let facade = fixture.facade();
    assert_eq!(fixture.log_levels.applied(), [LogLevel::Info]);

    let update = SettingsUpdate {
        log_level: Some(LogLevel::Debug),
        ..SettingsUpdate::default()
    };
    assert_eq!(
        facade
            .update_settings(&update)
            .map(|s| s.settings.log_level),
        Ok(LogLevel::Debug)
    );

    assert_eq!(
        fixture.log_levels.applied(),
        [LogLevel::Info, LogLevel::Debug]
    );
}

#[test]
fn the_first_snapshot_scans_and_is_recorded_in_the_history_of_the_scans() {
    let fixture = Fixture::new();
    let facade = fixture.facade();
    assert_eq!(facade.last_scan_trigger(), None);
    assert_eq!(
        facade
            .scan_page(0, HistoryPageSize::new(10).expect("a page size"))
            .total,
        0
    );

    let snapshot = facade.snapshot(&scan_settings(&facade));

    assert!(snapshot.root_exists);
    assert_eq!(snapshot.root, PathBuf::from(SAVES));
    assert_eq!(facade.last_scan_trigger(), Some(ScanTrigger::Startup));
    let page = facade.scan_page(0, HistoryPageSize::new(10).expect("a page size"));
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].trigger, ScanTrigger::Startup);
    assert_eq!(fixture.written_scans(), [ScanTrigger::Startup]);
}

#[test]
fn each_scan_is_written_to_the_history_before_its_call_returns() {
    let fixture = Fixture::new();
    let facade = fixture.facade();
    facade.snapshot(&scan_settings(&facade));
    assert_eq!(fixture.written_scans(), [ScanTrigger::Startup]);
    facade.rescan(&scan_settings(&facade));
    facade.rescan_now();
    assert_eq!(fixture.written_scans().len(), 3);
    // a snapshot taken after a change
    facade.create_folder(Path::new(SAVES), Some("New")).unwrap();
    facade.snapshot(&scan_settings(&facade));
    assert_eq!(
        fixture.written_scans(),
        [
            ScanTrigger::Startup,
            ScanTrigger::Manual,
            ScanTrigger::Manual,
            ScanTrigger::Change
        ]
    );

    let fixture = Fixture::new();
    fixture.facade().start_scans();
    assert_eq!(fixture.written_scans(), [ScanTrigger::Startup]);
}

#[test]
fn each_copy_is_written_to_the_history_before_its_call_returns() {
    let fixture = Fixture::new().with_copies(true);
    let facade = fixture.facade();
    facade.start_backups();
    assert_eq!(fixture.written_copies(), [BackupTrigger::Startup]);
    facade.run_backup(BackupTrigger::Manual).unwrap();
    facade.backup_now().unwrap();
    assert_eq!(
        fixture.written_copies(),
        [
            BackupTrigger::Startup,
            BackupTrigger::Manual,
            BackupTrigger::Manual
        ]
    );
}

#[test]
fn nothing_is_scheduled_before_the_start() {
    let facade = Fixture::new().with_copies(false).facade();
    assert_eq!(facade.next_scan_at(), None);
    assert!(!facade.is_live_scan());
    assert_eq!(facade.next_daily_backup_at(), None);
    assert_eq!(facade.next_game_backup_at(), None);
    for job in Job::ALL {
        assert_eq!(facade.next_at(job), None);
    }
}

#[test]
fn a_copy_is_seen_running_until_it_is_in_the_history() {
    let fixture = Fixture::new().with_copies(false);
    // a save, so that a dated folder is filled
    let _ = fixture
        .disk
        .clone()
        .with_file(&format!("{SAVES}\\Lydia.d2s"), LYDIA);
    let facade = Arc::new(fixture.facade());
    assert!(!facade.is_backup_running());
    assert_eq!(facade.last_backup(), None);
    // seen during the copy, then while its record is written
    let seen: Arc<Mutex<Vec<bool>>> = Arc::default();
    let (during, running) = (Arc::clone(&facade), Arc::clone(&seen));
    fixture.target.during_next_copy(move || {
        running
            .lock()
            .expect("seen")
            .push(during.is_backup_running());
    });
    let (recording, running) = (Arc::clone(&facade), Arc::clone(&seen));
    fixture.histories.before_next_backup_save(move || {
        running
            .lock()
            .expect("seen")
            .push(recording.is_backup_running());
    });

    facade.run_backup(BackupTrigger::Manual).unwrap();

    assert_eq!(*seen.lock().expect("seen"), [true, true]);
    assert!(!facade.is_backup_running());
    let last = facade.last_backup().unwrap();
    assert_eq!(last.run.trigger, BackupTrigger::Manual);
    assert_eq!(
        facade
            .backup_page(0, HistoryPageSize::new(10).expect("a page size"))
            .total,
        1
    );
    assert_eq!(fixture.written_copies(), [BackupTrigger::Manual]);
}

#[test]
fn a_copy_while_the_game_runs_gives_the_next_one() {
    let fixture = Fixture::new().with_copies(false);
    fixture.game.set_running(true);
    let facade = fixture.facade();
    facade.start_backups();
    assert_eq!(facade.next_at(Job::GameBackup), at(T0 + 15 * SECOND));
    fixture.clock.set(T0 + 15 * SECOND);

    facade.run_if_due(Job::GameBackup);

    assert_eq!(fixture.written_copies(), [BackupTrigger::GameStart]);
    assert_eq!(
        facade.next_game_backup_at(),
        at(T0 + 15 * SECOND + 30 * MINUTE)
    );
    assert_eq!(facade.next_at(Job::GameBackup), at(T0 + 30 * SECOND));
}

#[test]
fn the_game_is_the_one_of_the_probe() {
    let fixture = Fixture::new();
    fixture.game.set_running(true);
    let facade = fixture.facade();
    assert!(facade.is_game_running());
    assert!(facade.game_running());
    let facade = Fixture::new().facade();
    assert!(!facade.is_game_running());
    assert!(!facade.game_running());
}

#[test]
fn git_is_the_client_of_the_ports() {
    let repo = Fixture::new().facade().git_repo(Path::new(SAVES));
    assert!(!repo.git_found);
}

#[test]
fn the_time_is_the_one_of_the_clock() {
    let fixture = Fixture::new();
    let facade = fixture.facade();
    fixture.clock.set(T0 + 5);
    assert_eq!(Application::now(&facade), Timestamp::from_millis(T0 + 5));
    assert_eq!(Jobs::now(&facade), Timestamp::from_millis(T0 + 5));
}

#[test]
fn the_start_of_the_scans_scans_and_schedules_the_next_one() {
    let facade = Fixture::new().facade();

    facade.start_scans();

    assert_eq!(facade.last_scan_trigger(), Some(ScanTrigger::Startup));
    assert_eq!(facade.next_scan_at(), at(T0 + 10 * MINUTE));
    assert_eq!(facade.next_at(Job::Scan), at(T0 + 10 * MINUTE));
    assert_eq!(facade.next_at(Job::LiveScan), None);
}

#[test]
fn the_periodic_scan_runs_once_due_and_is_recorded() {
    let fixture = Fixture::new();
    let facade = fixture.facade();
    facade.start_scans();

    facade.run_if_due(Job::Scan);
    assert_eq!(fixture.written_scans(), [ScanTrigger::Startup]);

    fixture.clock.set(T0 + 10 * MINUTE);
    facade.run_if_due(Job::Scan);

    assert_eq!(
        fixture.written_scans(),
        [ScanTrigger::Startup, ScanTrigger::Scheduled]
    );
    assert_eq!(facade.next_at(Job::Scan), at(T0 + 20 * MINUTE));
}

#[test]
fn the_live_check_sees_the_game_once_due_and_scans_a_changed_save() {
    let mut fixture = Fixture::new();
    fixture.configured.live_scan_seconds = 1;
    fixture.game.set_running(true);
    let facade = fixture.facade();
    facade.start_scans();
    assert_eq!(facade.next_at(Job::LiveScan), at(T0 + SECOND));
    facade.run_if_due(Job::LiveScan);
    assert!(!facade.is_live_scan());

    let _ = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\Hero.d2s", "save");
    fixture.clock.set(T0 + SECOND);
    facade.run_if_due(Job::LiveScan);

    assert!(facade.is_live_scan());
    assert_eq!(facade.next_at(Job::LiveScan), at(T0 + 2 * SECOND));
    assert_eq!(
        fixture.written_scans(),
        [ScanTrigger::Startup, ScanTrigger::Live]
    );
}

#[test]
fn the_start_of_the_copies_copies_and_schedules_them() {
    let fixture = Fixture::new().with_copies(true);
    let facade = fixture.facade();

    facade.start_backups();

    assert_eq!(
        facade.last_backup().unwrap().run.trigger,
        BackupTrigger::Startup
    );
    let daily = facade.next_daily_backup_at().unwrap();
    assert!(daily > Timestamp::from_millis(T0));
    assert_eq!(facade.next_at(Job::DailyBackup), Some(daily));
    assert_eq!(facade.next_at(Job::GameBackup), at(T0 + 15 * SECOND));
}

#[test]
fn the_daily_copy_runs_once_due_and_is_recorded() {
    let fixture = Fixture::new().with_copies(false);
    let facade = fixture.facade();
    facade.start_backups();

    facade.run_if_due(Job::DailyBackup);
    facade.run_if_due(Job::GameBackup);
    assert_eq!(facade.last_backup(), None);

    let daily = facade.next_daily_backup_at().unwrap();
    fixture.clock.set(daily.as_millis());
    facade.run_if_due(Job::DailyBackup);

    assert_eq!(fixture.written_copies(), [BackupTrigger::Daily]);
    assert!(facade.next_daily_backup_at().unwrap() > daily);
}

#[test]
fn a_new_scan_interval_reschedules_the_periodic_scan() {
    let fixture = Fixture::new();
    let facade = fixture.facade();
    facade.start_scans();
    fixture.clock.set(T0 + SECOND);

    let settings = facade
        .update_settings(&SettingsUpdate {
            scan_interval_minutes: Some(20),
            ..SettingsUpdate::default()
        })
        .unwrap();

    assert_eq!(settings.settings.scan_interval_minutes, 20);
    assert_eq!(facade.next_scan_at(), at(T0 + SECOND + 20 * MINUTE));
}

#[test]
fn showing_the_misc_items_scans_again_with_them_listed_and_a_new_revision() {
    let facade = with_lydia("en").facade();
    let hidden = facade.snapshot(&scan_settings(&facade));
    facade
        .update_settings(&SettingsUpdate {
            show_misc_items: Some(true),
            ..SettingsUpdate::default()
        })
        .unwrap();

    let listed = facade.snapshot(&scan_settings(&facade));

    assert_eq!(facade.last_scan_trigger(), Some(ScanTrigger::Change));
    assert_ne!(listed.fingerprint, hidden.fingerprint);
    // her key, her two tomes, her quiver and the twelve potions of her belt
    assert_eq!(listed.items.len(), hidden.items.len() + 16);
    assert_eq!(hidden.hidden_items["/Lydia"].len(), 4);
    assert_eq!(listed.hidden_items["/Lydia"], []);
}

#[test]
fn choosing_another_mode_scans_again_and_shows_it_even_without_saves() {
    let facade = with_lydia("en").facade();
    let warlock = facade.snapshot(&scan_settings(&facade));
    let expansion = GameMode::new(GameKind::Expansion, true);
    facade
        .update_settings(&SettingsUpdate {
            game_kind: Some(GameKind::Expansion),
            hardcore: Some(true),
            ..SettingsUpdate::default()
        })
        .unwrap();

    let next = facade.snapshot(&scan_settings(&facade));

    assert_eq!(facade.last_scan_trigger(), Some(ScanTrigger::Change));
    assert_ne!(next.fingerprint, warlock.fingerprint);
    // Lydia is the only save, of another mode: the mode chosen is shown, empty
    assert_eq!(next.game_mode, expansion);
    assert_eq!(next.game_modes, [GameMode::default()]);
    assert!(next.characters.is_empty());
}

#[test]
fn a_refused_setting_changes_nothing() {
    let facade = Fixture::new().facade();
    let refused = facade.update_settings(&SettingsUpdate {
        scan_interval_minutes: Some(-1),
        ..SettingsUpdate::default()
    });
    assert!(matches!(
        refused,
        Err(SettingsError::ScanIntervalOutOfRange { .. })
    ));
    assert_eq!(facade.settings().scan_interval_minutes, 10);
}

#[test]
fn a_rescan_scans_with_the_manual_trigger() {
    let facade = Fixture::new().facade();
    facade.snapshot(&scan_settings(&facade));

    facade.rescan(&scan_settings(&facade));

    assert_eq!(facade.last_scan_trigger(), Some(ScanTrigger::Manual));
    assert_eq!(
        facade
            .scan_page(0, HistoryPageSize::new(10).expect("a page size"))
            .total,
        2
    );
}

#[test]
fn a_daily_copy_set_then_rescheduled_is_scheduled() {
    let facade = Fixture::new().facade();
    facade
        .update_backup(&BackupUpdate {
            enabled: Some(true),
            dir: Some(COPIES.to_owned()),
            ..BackupUpdate::default()
        })
        .unwrap();
    assert!(facade.settings().backup.active());
    assert_eq!(facade.next_daily_backup_at(), None);

    facade.reschedule_daily_backup();

    assert!(facade.next_daily_backup_at().unwrap() > Timestamp::from_millis(T0));
}

#[test]
fn a_refused_copy_setting_changes_nothing() {
    let facade = Fixture::new().facade();
    let refused = facade.update_backup(&BackupUpdate {
        enabled: Some(true),
        ..BackupUpdate::default()
    });
    assert_eq!(refused, Err(SettingsError::MissingBackupDir));
    assert!(!facade.settings().backup.enabled);
}

#[test]
fn a_copy_asked_runs_even_disabled_but_needs_a_folder() {
    let mut fixture = Fixture::new();
    assert_eq!(
        fixture.facade().run_backup(BackupTrigger::Manual),
        Err(BackupError::NoBackupFolder)
    );
    assert_eq!(fixture.written_copies(), []);
    fixture.configured.backup_dir = COPIES.to_owned();
    let facade = fixture.facade();

    facade.run_backup(BackupTrigger::Manual).unwrap();

    assert_eq!(
        facade.last_backup().unwrap().run.trigger,
        BackupTrigger::Manual
    );
}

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
            include_bytes!("../../../../testdata/saves/TestHardcore.d2s"),
        )
        .with_file("C:\\D2R\\saves\\Notes\\notes.txt", "notes")
        .with_folder("C:\\D2R\\saves\\Stash")
        .with_file(
            "C:\\D2R\\saves\\Stash\\SharedStashHardCoreV2.d2i",
            include_bytes!("../../../../testdata/saves/SharedStashHardCoreV2.d2i"),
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
        let _ = end_copy_rx.recv();
    });
    fixture.git = FakeGit::repository(move || {
        reading.send("add").expect("test waiting");
        let _ = end_add_rx.recv();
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

#[test]
fn the_inventory_is_exported_by_the_writer_of_its_format() {
    let facade = Fixture::new().facade();
    let snapshot = facade.snapshot(&scan_settings(&facade));
    let content = |format| facade.export_inventory(&snapshot, format).unwrap().content;
    assert_eq!(
        content(ExportFormat::Csv),
        ExportContent::Bytes(b"csv".to_vec())
    );
    assert_eq!(
        content(ExportFormat::Xlsx),
        ExportContent::Bytes(b"xlsx".to_vec())
    );
}

#[test]
fn the_menu_of_the_tray_reads_the_last_copy() {
    let fixture = Fixture::new().with_copies(false);
    let facade = fixture.facade();
    assert_eq!(facade.last_copy(), None);

    facade.backup_now().unwrap();

    assert_eq!(
        facade.last_backup().unwrap().run.trigger,
        BackupTrigger::Manual
    );
    assert_eq!(
        facade.last_copy(),
        Some(LastCopy {
            at: fixture.clock.local_date_time(Timestamp::from_millis(T0)),
            failed: false,
        })
    );
}

#[test]
fn the_menu_of_the_tray_cannot_back_up_without_a_folder() {
    let facade = Fixture::new().facade();
    assert_eq!(facade.backup_now(), Err(BackupError::NoBackupFolder));
    assert_eq!(facade.last_copy(), None);
}

#[test]
fn the_menu_of_the_tray_speaks_the_language_of_the_interface() {
    let mut fixture = Fixture::new();
    fixture.configured.language = "fr".to_owned();
    assert_eq!(fixture.facade().interface_language(), Language::Fr);
    fixture.configured.language = "en".to_owned();
    assert_eq!(fixture.facade().interface_language(), Language::En);
}

#[test]
fn the_menu_of_the_tray_sees_a_failed_copy() {
    let mut fixture = Fixture::new().with_copies(false);
    // the folder of the saves, missing for the copy
    fixture.disk = FakeDisk::default();
    let facade = fixture.facade();

    facade.backup_now().unwrap();

    assert!(facade.last_backup().unwrap().run.error.is_some());
    assert!(facade.last_copy().unwrap().failed);
}

#[test]
fn the_menu_of_the_tray_rescans_with_the_settings() {
    let mut fixture = Fixture::new();
    fixture.configured.language = "en".to_owned();
    fixture.configured.item_language = "fr".to_owned();
    let facade = fixture.facade();

    facade.rescan_now();

    assert_eq!(facade.last_scan_trigger(), Some(ScanTrigger::Manual));
    assert_eq!(fixture.written_scans(), [ScanTrigger::Manual]);
    // the snapshot of the settings is the one scanned
    let snapshot = facade.snapshot(&scan_settings(&facade));
    assert_eq!(snapshot.root, PathBuf::from(SAVES));
    assert_eq!(
        snapshot.languages,
        Languages {
            ui: Language::En,
            items: Language::Fr,
        }
    );
    assert_eq!(fixture.written_scans(), [ScanTrigger::Manual]);
}

/// The key of the item `number` of the save `bytes`, whose game identifier no other item
/// holds.
fn game_key(bytes: &[u8], number: usize) -> ItemKey {
    ItemKey::Game(read_d2s(bytes).unwrap().items[number].identifier.unwrap())
}

/// The short staff of the shared stash of the Expansion, hardcore.
fn expansion_staff() -> ItemKey {
    ItemKey::Game(
        read_d2i(SHARED_EXPANSION_HC)[0].items[0]
            .identifier
            .unwrap(),
    )
}

/// The first item of Lydia (Venom Grip), at the root of the saves folder.
fn venom_grip() -> ItemKey {
    game_key(LYDIA, 0)
}

/// A key that names no item of the saves.
fn unknown_item() -> ItemKey {
    ItemKey::Game(0x0bad_cafe)
}

/// A fixture whose saves folder holds Lydia, the items named in `item_language`.
fn with_lydia(item_language: &str) -> Fixture {
    let mut fixture = Fixture::new();
    fixture.disk = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\Lydia.d2s", LYDIA);
    fixture.configured.language = "en".to_owned();
    fixture.configured.item_language = item_language.to_owned();
    fixture
}

#[test]
fn an_item_is_added_to_the_buffer_from_the_saves_folder_even_while_the_game_runs() {
    let fixture = with_lydia("fr");
    fixture.game.set_running(true);
    let facade = fixture.facade();

    let added = facade.add_to_buffer(&venom_grip()).unwrap();

    // named in the language of the items, not in the one of the interface
    assert_eq!(added.name, "Étreinte venimeuse");
    assert_eq!(
        (added.file.folder.as_str(), added.file.name.as_str()),
        ("", "Lydia.d2s")
    );
    assert_eq!(fixture.buffer.references(), Some(vec![added]));
    assert_eq!(
        facade.add_to_buffer(&venom_grip()),
        Err(BufferError::AlreadyInBuffer)
    );
    assert_eq!(
        facade.add_to_buffer(&unknown_item()),
        Err(BufferError::NoSuchItem)
    );
}

/// Lydia's save without her item `number`: the items after it take the number before.
fn lydia_without(number: usize) -> Vec<u8> {
    let item = read_d2s(LYDIA).unwrap().items[number].byte_range.clone();
    remove_item(LYDIA, ListKind::Character, item).unwrap()
}

#[test]
fn an_item_whose_save_changed_since_the_scan_is_not_added_to_the_buffer() {
    let fixture = with_lydia("en");
    let facade = fixture.facade();
    facade.snapshot(&scan_settings(&facade));
    // the game saved since the scan: Venom Grip left, her item 1 is now the 0th
    let _ = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\Lydia.d2s", lydia_without(0));

    assert_eq!(
        facade.add_to_buffer(&venom_grip()),
        Err(BufferError::ItemChanged)
    );
    assert_eq!(fixture.buffer.references(), None);
}

#[test]
fn the_buffer_lists_its_references_found_again_in_the_saves_folder() {
    let fixture = with_lydia("fr");
    let facade = fixture.facade();
    assert_eq!(facade.list_buffer().entries, []);
    let added = facade.add_to_buffer(&venom_grip()).unwrap();
    // described as the scan describes it, in the language of the items
    let scanned = facade
        .snapshot(&scan_settings(&facade))
        .items
        .iter()
        .find(|indexed| indexed.record.id == venom_grip().to_string())
        .expect("Venom Grip scanned")
        .record
        .item
        .clone();

    let listing = facade.list_buffer();

    assert_eq!(
        listing.entries,
        [BufferEntry {
            reference: added.clone(),
            file: added.file.clone(),
            place: added.place.clone(),
            // in her personal stash
            item: ListedItem {
                id: ItemId {
                    owner: OwnerId {
                        folder: String::new(),
                        name: "Lydia".to_owned(),
                    },
                    number: 0,
                },
                key: venom_grip(),
                duplicate_id: false,
                location: Location::Stash,
                x: 0,
                y: 4,
                item: scanned,
            },
        }]
    );
    assert_eq!(listing.entries[0].reference.name, "Étreinte venimeuse");
}

#[test]
fn a_reference_is_removed_from_the_buffer_and_the_buffer_is_emptied() {
    let fixture = with_lydia("en");
    let facade = fixture.facade();
    let added = facade.add_to_buffer(&venom_grip()).unwrap();

    facade.remove_from_buffer(&added).unwrap();

    assert_eq!(fixture.buffer.references(), Some(vec![]));
    assert_eq!(
        facade.remove_from_buffer(&added),
        Err(BufferError::NotInBuffer)
    );
    facade.add_to_buffer(&venom_grip()).unwrap();

    facade.clear_buffer().unwrap();

    assert_eq!(fixture.buffer.references(), Some(vec![]));
    assert_eq!(facade.list_buffer().entries, []);
}

/// Chooses the mode of kind `game_kind`, hardcore or not, in the settings of `facade`.
fn choose_mode(facade: &Facade, game_kind: GameKind, hardcore: bool) {
    facade
        .update_settings(&SettingsUpdate {
            game_kind: Some(game_kind),
            hardcore: Some(hardcore),
            ..SettingsUpdate::default()
        })
        .unwrap();
}

#[test]
fn the_buffer_of_the_mode_shown_is_used_and_those_of_the_other_modes_are_kept() {
    let mut fixture = with_lydia("en");
    fixture.disk = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\TestExpensionHC.d2s", EXPANSION_HC)
        // the reference stash, of the Expansion hardcore by its name: its Crafted Sunder Charm
        // (`cs2`), of a base of Reign of the Warlock only, is ignored
        .with_file("C:\\D2R\\saves\\SharedStashHardCoreV2.d2i", STASH);
    let facade = fixture.facade();
    let grip = facade.add_to_buffer(&venom_grip()).unwrap();
    let expansion_hardcore = GameMode::new(GameKind::Expansion, true);

    choose_mode(&facade, GameKind::Expansion, true);

    assert_eq!(facade.list_buffer().entries, []);
    assert_eq!(
        facade.remove_from_buffer(&grip),
        Err(BufferError::NotInBuffer)
    );
    // Lydia's item is not among the saves of the mode shown
    assert_eq!(
        facade.add_to_buffer(&venom_grip()),
        Err(BufferError::NoSuchItem)
    );
    let snapshot = facade.snapshot(&scan_settings(&facade));
    assert!(
        snapshot
            .items
            .iter()
            .all(|indexed| indexed.record.item.code != "cs2")
    );
    let item = snapshot
        .items
        .iter()
        .find_map(|indexed| {
            let key = ItemKey::parse(&indexed.record.id)?;
            facade.add_to_buffer(&key).ok()
        })
        .expect("an item of the hardcore shared stash added");
    assert_eq!(
        fixture.buffer.references_of(expansion_hardcore),
        Some(vec![item.clone()])
    );
    assert_eq!(facade.list_buffer().entries.len(), 1);
    facade.clear_buffer().unwrap();
    assert_eq!(
        fixture.buffer.references_of(expansion_hardcore),
        Some(vec![])
    );
    assert_eq!(fixture.buffer.references(), Some(vec![grip.clone()]));

    // a mode chosen without saves is shown, with its own buffer, empty
    choose_mode(&facade, GameKind::Expansion, false);

    assert_eq!(facade.list_buffer().entries, []);
    assert_eq!(
        facade.remove_from_buffer(&grip),
        Err(BufferError::NotInBuffer)
    );
    assert_eq!(fixture.buffer.references(), Some(vec![grip.clone()]));
    let expansion = GameMode::new(GameKind::Expansion, false);
    assert_eq!(fixture.buffer.references_of(expansion), None);
}

/// The names of the lists of `view`, in its order.
fn list_names(view: &FavouritesView) -> Vec<&str> {
    view.lists.iter().map(|list| list.name.as_str()).collect()
}

#[test]
fn the_favourite_lists_are_created_renamed_and_deleted_each_command_answering_every_list() {
    let fixture = with_lydia("en");
    let facade = fixture.facade();
    assert_eq!(
        facade.favourites(),
        Ok(FavouritesView { lists: Vec::new() })
    );

    facade.create_favourite_list("Runes").unwrap();
    let created = facade.create_favourite_list("build").unwrap();

    assert_eq!(list_names(&created), ["build", "Runes"]);
    let renamed = facade.rename_favourite_list("runes", "Wanted").unwrap();
    assert_eq!(list_names(&renamed), ["build", "Wanted"]);
    let deleted = facade.delete_favourite_list("BUILD").unwrap();
    assert_eq!(list_names(&deleted), ["Wanted"]);
    assert_eq!(facade.favourites(), Ok(deleted));
    assert_eq!(
        facade.delete_favourite_list("build"),
        Err(FavouritesError::ListNotFound {
            name: "build".to_owned()
        })
    );
}

#[test]
fn lists_that_cannot_be_read_are_an_error_of_every_command() {
    let mut fixture = with_lydia("en");
    fixture.favourites = FakeFavouritesStore::default().unlistable("access denied");
    let facade = fixture.facade();
    let unreadable = || Err(FavouritesError::Unreadable("access denied".to_owned()));

    assert_eq!(facade.favourites(), unreadable());
    assert_eq!(facade.create_favourite_list("Runes"), unreadable());
    assert_eq!(facade.rename_favourite_list("Runes", "Build"), unreadable());
    assert_eq!(facade.delete_favourite_list("Runes"), unreadable());
    assert_eq!(facade.add_favourite("Runes", &venom_grip()), unreadable());
    assert_eq!(facade.remove_favourite("Runes", "9eb45d0e"), unreadable());
    assert_eq!(
        facade.put_favourites_in_buffer("Runes"),
        Err(FavouritesError::Unreadable("access denied".to_owned()))
    );
}

#[test]
fn an_item_of_the_last_scan_is_added_to_a_list_and_removed_from_it() {
    let fixture = with_lydia("fr");
    let facade = fixture.facade();
    facade.create_favourite_list("Gloves").unwrap();
    let scanned = facade
        .snapshot(&scan_settings(&facade))
        .items
        .iter()
        .find(|indexed| indexed.record.id == venom_grip().to_string())
        .expect("Venom Grip scanned")
        .record
        .clone();

    let added = facade.add_favourite("gloves", &venom_grip()).unwrap();

    let entry = &added.lists[0].entries[0];
    // kept in the language of the items, with its copy in the saves
    assert_eq!(entry.entry.id, venom_grip().to_string());
    assert_eq!(entry.entry.name, "Étreinte venimeuse");
    assert_eq!(entry.copies, [scanned]);
    assert_eq!(
        fixture.favourites.lists()[0].entries,
        slice::from_ref(&entry.entry)
    );
    assert_eq!(facade.favourites(), Ok(added));

    let removed = facade
        .remove_favourite("Gloves", &venom_grip().to_string())
        .unwrap();

    assert_eq!(removed.lists[0].entries, []);
    assert_eq!(
        facade.remove_favourite("Gloves", &venom_grip().to_string()),
        Err(FavouritesError::EntryNotFound)
    );
}

/// The favourite list "Gloves", holding Venom Grip as kept long ago.
fn stale_gloves() -> FakeFavouritesStore {
    let stale = StoredFavourite {
        id: venom_grip().to_string(),
        name: "Old name".to_owned(),
        base_name: "Old base".to_owned(),
        quality: "magic".to_owned(),
        code: "xxx".to_owned(),
        category: "misc".to_owned(),
        graphic: None,
        unique_id: None,
        set_item_id: None,
        inv_width: 1,
        inv_height: 1,
        last_seen: None,
    };
    FakeFavouritesStore::default().with_lists(vec![FavouriteList {
        name: "Gloves".to_owned(),
        entries: vec![stale],
    }])
}

#[test]
fn each_scan_refreshes_the_favourite_lists_from_the_first_copy_of_their_items() {
    let mut fixture = with_lydia("fr");
    fixture.favourites = stale_gloves();
    let facade = fixture.facade();

    // the scan at start
    let scanned = facade
        .snapshot(&scan_settings(&facade))
        .items
        .iter()
        .find(|indexed| indexed.record.id == venom_grip().to_string())
        .expect("Venom Grip scanned")
        .record
        .clone();

    let kept = fixture.favourites.lists()[0].entries[0].clone();
    assert_eq!(fixture.favourites.writes(), 1);
    assert_eq!(kept.name, "Étreinte venimeuse");
    assert_eq!(kept.code, scanned.item.code);
    assert_eq!(
        kept.last_seen,
        Some(LastSeen {
            owner_type: OwnerKind::Character,
            owner_id: "/Lydia".to_owned(),
            owner_name: "Lydia".to_owned(),
            folder: String::new(),
            archived: false,
            location: scanned.location.key(),
            x: scanned.x,
            y: scanned.y,
        })
    );
    assert_eq!(
        facade.favourites().expect("view").lists[0].entries[0].entry,
        kept
    );
    // a scan that changes nothing writes nothing
    facade.rescan_now();
    assert_eq!(fixture.favourites.writes(), 1);
}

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

#[test]
fn the_dated_collection_of_the_mode_shown_starts_records_and_is_deleted_following_the_setting() {
    let fixture = with_lydia("en");
    let facade = fixture.facade();
    let mode = GameMode::default();
    let dated = &fixture.dated_collections;
    assert_eq!(
        facade.dated_collection(),
        Err(DatedCollectionError::NotFound)
    );
    // started now, over what the saves hold: nothing found yet
    assert_eq!(
        facade.start_dated_collection(),
        Ok(Timestamp::from_millis(T0))
    );
    assert_eq!(
        facade.dated_collections(),
        DatedOverview {
            enabled: true,
            total: 676,
            dated: DatedState::InProgress {
                started_at: Timestamp::from_millis(T0),
                found: 0,
                paused: false,
                ended_at: None,
            },
            trophies: Ok(Vec::new()),
        }
    );
    assert_eq!(facade.dated_collection().map(|view| view.found), Ok(0));
    assert_eq!(
        facade.trophy(Timestamp::from_millis(T0)),
        Err(DatedCollectionError::TrophyNotFound)
    );
    assert_eq!(dated.writes(), 1);

    // a save that comes in: its items are new to the dated collection, whose novelties count
    let _eikar = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\Eikar.d2s", EIKAR);
    facade.rescan_now();
    assert_eq!(dated.writes(), 2);
    let found = facade.dated_collection().expect("in progress").found;
    assert!(found > 0);
    assert_eq!(facade.collection_novelties(mode), found);

    // turned off: the scan made at once pauses it, the next ones record nothing in it, and
    // the badge counts the global collection
    facade
        .update_settings(&SettingsUpdate {
            dated_collections: Some(false),
            ..SettingsUpdate::default()
        })
        .unwrap();
    assert_eq!(dated.writes(), 3);
    let LoadedDatedCollection::Kept(paused) = dated.load_dated(mode) else {
        panic!("no dated collection");
    };
    assert!(paused.paused());
    let _stash = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\ModernSharedStashSoftCoreV2.d2i", STASH);
    facade.rescan_now();
    assert_eq!(dated.writes(), 3);
    assert_eq!(
        facade.collection_novelties(mode),
        facade.collection().novelties
    );
    assert_eq!(
        facade.delete_dated_collection(),
        Err(DatedCollectionError::TurnedOff)
    );

    // turned on again: the scan made at once resumes it, the stash found in the pause counts
    // for nothing
    facade
        .update_settings(&SettingsUpdate {
            dated_collections: Some(true),
            ..SettingsUpdate::default()
        })
        .unwrap();
    assert_eq!(dated.writes(), 4);
    assert_eq!(facade.last_scan_trigger(), Some(ScanTrigger::Change));
    assert_eq!(facade.dated_collection().map(|view| view.found), Ok(found));
    // the next scan records the finds of the Chronicle of the stash dated after the pause
    // (the clock of the test stays at the start); an unchanged setting scans nothing more
    facade.rescan_now();
    assert_eq!(dated.writes(), 5);
    facade
        .update_settings(&SettingsUpdate {
            dated_collections: Some(true),
            ..SettingsUpdate::default()
        })
        .unwrap();
    assert_eq!(facade.last_scan_trigger(), Some(ScanTrigger::Manual));
    assert_eq!(dated.writes(), 5);

    // deleted, after it is set aside in the data folder
    let deleted = facade.delete_dated_collection().expect("deleted");
    assert!(deleted.found.is_some_and(|lost| lost > found));
    assert!(
        deleted
            .set_aside
            .is_some_and(|path| path.starts_with("C:\\data\\set-aside\\")),
    );
    assert_eq!(dated.load_dated(mode), LoadedDatedCollection::Absent);
}

#[test]
fn the_inbound_port_serves_the_dated_collections_of_the_mode_shown() {
    let mut fixture = with_lydia("en");
    let mode = GameMode::default();
    let trophy = Trophy::restore(
        Timestamp::from_millis(T0 - 10),
        Timestamp::from_millis(T0 - 5),
        BTreeMap::new(),
    );
    fixture.dated_collections = FakeDatedCollectionStore::default().with_trophy(mode, trophy);
    let facade = fixture.facade();
    let commands: &dyn CollectionCommands = &facade;
    // the first scan, made before, logs its own lines
    commands.collection();
    let (started, logged) = captured(|| commands.start_dated());
    assert_eq!(
        started,
        Ok(DatedCollectionStarted {
            started_at: Timestamp::from_millis(T0)
        })
    );
    assert_eq!(
        logged,
        [(
            Level::INFO,
            "Dated collection of Reign of the Warlock, softcore started: 40 items in its snapshot"
                .to_owned()
        )]
    );
    let (refused, logged) = captured(|| commands.start_dated());
    assert_eq!(refused, Err(DatedCollectionError::InProgress));
    assert_eq!(
        logged,
        [(
            Level::INFO,
            "Start of a dated collection of Reign of the Warlock, softcore refused: a dated \
             collection is in progress"
                .to_owned()
        )]
    );
    let overview = commands.dated_overview();
    assert_eq!(
        (overview.enabled, overview.total, overview.dated.state),
        (true, 676, DatedCollectionState::InProgress)
    );
    assert_eq!(
        overview.trophies,
        [TrophyEntry {
            started_at: Timestamp::from_millis(T0 - 10),
            ended_at: Timestamp::from_millis(T0 - 5),
            found: 0,
        }]
    );
    assert_eq!(
        commands.dated_view().map(|view| view.started_at),
        Ok(Some(Timestamp::from_millis(T0)))
    );
    assert_eq!(
        commands
            .trophy_view(Timestamp::from_millis(T0 - 10))
            .map(|view| view.started_at),
        Ok(Some(Timestamp::from_millis(T0 - 10)))
    );
    let (deleted, logged) = captured(|| commands.delete_dated());
    let deleted = deleted.expect("deleted");
    assert_eq!(deleted.found, Some(0));
    assert_eq!(logged.len(), 1, "{logged:?}");
    assert!(
        logged[0].1.starts_with(
            "Dated collection of Reign of the Warlock, softcore deleted: 0 finds lost; set aside \
             in C:\\data\\set-aside\\"
        ),
        "{logged:?}"
    );
    assert!(
        deleted
            .set_aside
            .is_some_and(|path| path.starts_with("C:\\data\\set-aside\\")),
    );
    assert_eq!(
        commands.dated_overview().dated.state,
        DatedCollectionState::None
    );
}

#[test]
fn a_collection_that_cannot_be_written_does_not_stop_the_refresh_of_the_favourite_lists() {
    let mut fixture = with_lydia("en");
    fixture.collections = FakeCollectionStore::default()
        .with_collection(
            GameMode::default(),
            Collection::start(Timestamp::from_millis(T0)),
        )
        .unwritable();
    fixture.favourites = stale_gloves();
    let facade = fixture.facade();

    let (_, logged) = captured(|| facade.snapshot(&scan_settings(&facade)));
    assert!(
        logged.contains(&(
            Level::ERROR,
            "The collection of Reign of the Warlock, softcore cannot be written: disk full"
                .to_owned()
        )),
        "{logged:?}"
    );
    assert_eq!(fixture.favourites.writes(), 1);
    assert_eq!(fixture.favourites.lists()[0].entries[0].name, "Venom Grip");
}

#[test]
fn the_favourite_lists_are_those_of_the_mode_shown_the_others_untouched() {
    let mut fixture = with_lydia("en");
    fixture.disk = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\TestExpensionHC.d2s", EXPANSION_HC)
        .with_file(
            "C:\\D2R\\saves\\SharedStashHardCoreV2.d2i",
            SHARED_EXPANSION_HC,
        );
    let warlock = GameMode::default();
    let expansion = GameMode::new(GameKind::Expansion, true);
    let runes = FavouriteList::new("Runes".to_owned());
    fixture.favourites = FakeFavouritesStore::default()
        .with_lists_of(warlock, vec![runes.clone()])
        .with_lists_of(expansion, vec![FavouriteList::new("Gear".to_owned())]);
    let facade = fixture.facade();
    let choose = |game_kind, hardcore| {
        facade
            .update_settings(&SettingsUpdate {
                game_kind: Some(game_kind),
                hardcore: Some(hardcore),
                ..SettingsUpdate::default()
            })
            .unwrap();
    };
    assert_eq!(list_names(&facade.favourites().unwrap()), ["Runes"]);

    choose(GameKind::Expansion, true);
    assert_eq!(list_names(&facade.favourites().unwrap()), ["Gear"]);
    // the same name as a list of another mode
    facade.create_favourite_list("Runes").unwrap();
    facade.rename_favourite_list("Gear", "Build").unwrap();
    let item = expansion_staff();
    let added = facade.add_favourite("Runes", &item).unwrap();
    assert_eq!(added.lists[1].entries[0].entry.id, item.to_string());
    let buffered = facade.put_favourites_in_buffer("Runes").unwrap();
    assert_eq!(buffered.names.added.len(), 1);
    // into the buffer of the mode shown, as listed back
    assert_eq!(buffered.buffer.entries.len(), 1);
    assert_eq!(
        fixture
            .buffer
            .references_of(expansion)
            .map(|references| references.len()),
        Some(1)
    );
    assert_eq!(fixture.buffer.references(), None);
    facade.remove_favourite("Runes", &item.to_string()).unwrap();
    let deleted = facade.delete_favourite_list("Build").unwrap();
    assert_eq!(list_names(&deleted), ["Runes"]);
    assert_eq!(fixture.favourites.lists_of(warlock), [runes]);

    // a mode without saves is shown, with its own lists
    choose(GameKind::Expansion, false);
    assert_eq!(
        list_names(&facade.favourites().unwrap()),
        Vec::<&str>::new()
    );
    facade.create_favourite_list("Empty mode").unwrap();
    assert_eq!(
        fixture
            .favourites
            .lists_of(GameMode::new(GameKind::Expansion, false)),
        [FavouriteList::new("Empty mode".to_owned())]
    );
}

#[test]
fn each_scan_refreshes_the_favourite_lists_of_the_mode_shown() {
    let mut fixture = Fixture::new();
    fixture.disk = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\TestExpensionHC.d2s", EXPANSION_HC)
        .with_file(
            "C:\\D2R\\saves\\SharedStashHardCoreV2.d2i",
            SHARED_EXPANSION_HC,
        );
    let expansion = GameMode::new(GameKind::Expansion, true);
    let facade = fixture.facade();
    facade
        .update_settings(&SettingsUpdate {
            game_kind: Some(GameKind::Expansion),
            hardcore: Some(true),
            ..SettingsUpdate::default()
        })
        .unwrap();
    facade.create_favourite_list("Gear").unwrap();
    let item = expansion_staff();
    facade.add_favourite("Gear", &item).unwrap();
    let mut stale = fixture.favourites.lists_of(expansion);
    let kept = stale[0].entries[0].clone();
    stale[0].entries[0].name = "Old name".to_owned();
    let _ = fixture.favourites.clone().with_lists_of(expansion, stale);

    facade.rescan_now();

    assert_eq!(fixture.favourites.lists_of(expansion)[0].entries, [kept]);
}

#[test]
fn a_compact_a_hidden_or_an_unknown_item_is_not_added_to_a_list() {
    let mut fixture = with_lydia("en");
    fixture.disk = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\ModernShared.d2i", STASH);
    let facade = fixture.facade();
    facade.create_favourite_list("Runes").unwrap();
    let compact = facade
        .snapshot(&scan_settings(&facade))
        .items
        .iter()
        .find(|indexed| indexed.record.compact)
        .and_then(|indexed| ItemKey::parse(&indexed.record.id))
        .expect("a compact item listed");

    let refusals =
        [compact, lydia_tome(), unknown_item()].map(|item| facade.add_favourite("Runes", &item));

    assert_eq!(
        refusals,
        [
            Err(FavouritesError::CompactItem),
            Err(FavouritesError::HiddenItem),
            Err(FavouritesError::ItemNotFound),
        ]
    );
    assert_eq!(fixture.favourites.lists()[0].entries, []);
}

#[test]
fn an_unknown_list_is_not_found_before_the_item_is_checked() {
    let mut fixture = with_lydia("en");
    fixture.disk = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\ModernShared.d2i", STASH);
    let facade = fixture.facade();
    let compact = facade
        .snapshot(&scan_settings(&facade))
        .items
        .iter()
        .find(|indexed| indexed.record.compact)
        .and_then(|indexed| ItemKey::parse(&indexed.record.id))
        .expect("a compact item listed");

    let refusals = [venom_grip(), compact, lydia_tome(), unknown_item()]
        .map(|item| facade.add_favourite("Runes", &item));

    assert_eq!(
        refusals,
        [(); 4].map(|()| Err(FavouritesError::ListNotFound {
            name: "Runes".to_owned()
        }))
    );
}

#[test]
fn a_favourite_list_is_put_in_the_buffer_after_the_items_it_already_holds() {
    let fixture = with_lydia("fr");
    let facade = fixture.facade();
    let second = game_key(LYDIA, 1);
    facade.create_favourite_list("Gloves").unwrap();
    facade.add_favourite("Gloves", &venom_grip()).unwrap();
    let favourites = facade.add_favourite("Gloves", &second).unwrap();
    let names: Vec<String> = favourites.lists[0]
        .entries
        .iter()
        .map(|favourite| favourite.entry.name.clone())
        .collect();
    let held = facade.add_to_buffer(&venom_grip()).unwrap();
    fixture.game.set_running(true);

    let result = facade.put_favourites_in_buffer("GLOVES").unwrap();

    assert_eq!(result.favourites, favourites);
    assert_eq!(
        result.names,
        BufferedFavourites {
            added: vec![names[1].clone()],
            already_in_buffer: vec![names[0].clone()],
            not_found: Vec::new(),
            first_copy_only: Vec::new(),
        }
    );
    let references = fixture.buffer.references().expect("written");
    assert_eq!(references[0], held);
    assert_eq!(references.len(), 2);
    // the buffer as listed, labelled in the interface language
    assert_eq!(
        result.buffer,
        BufferView::of(&facade.list_buffer(), Language::En)
    );
    assert_eq!(result.buffer.entries[0].location_label, "Personal stash");
    assert_eq!(
        facade.put_favourites_in_buffer("Runes"),
        Err(FavouritesError::ListNotFound {
            name: "Runes".to_owned()
        })
    );
}

#[test]
fn a_favourite_whose_save_changed_since_the_scan_is_not_found_without_stopping_the_others() {
    let fixture = with_lydia("en");
    let facade = fixture.facade();
    facade.create_favourite_list("Gloves").unwrap();
    facade.add_favourite("Gloves", &venom_grip()).unwrap();
    let favourites = facade.add_favourite("Gloves", &game_key(LYDIA, 1)).unwrap();
    let names: Vec<String> = favourites.lists[0]
        .entries
        .iter()
        .map(|favourite| favourite.entry.name.clone())
        .collect();
    // the game saved since the scan: Lydia's item 1 left, her item 2 is now the 1st
    let _ = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\Lydia.d2s", lydia_without(1));

    let result = facade.put_favourites_in_buffer("Gloves").unwrap();

    assert_eq!(
        result.names,
        BufferedFavourites {
            added: vec![names[0].clone()],
            already_in_buffer: Vec::new(),
            not_found: vec![names[1].clone()],
            first_copy_only: Vec::new(),
        }
    );
    let references = fixture.buffer.references().expect("written");
    assert_eq!(
        references
            .iter()
            .map(|added| added.identifier)
            .collect::<Vec<_>>(),
        [read_d2s(LYDIA).unwrap().items[0].identifier]
    );
}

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

/// Content of the save `name` of the saves folder.
fn save(disk: &FakeDisk, name: &str) -> Vec<u8> {
    SaveStore::read(disk, &Path::new(SAVES).join(name)).unwrap()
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
            let _ = end_archiving_rx.recv();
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

/// Lydia's Tome of Town Portal, item 33 of her inventory: a miscellaneous item.
fn lydia_tome() -> ItemKey {
    game_key(LYDIA, 33)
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

/// Saves holding Lydia; backups of Reign of the Warlock, softcore, in [`COPIES`]: the 15th
/// holding Lydia, the 16th Lydia and the archived Eikar; a folder that is not dated, a backup of
/// the 16th without a mode and one of the 17th of the Expansion, hardcore.
fn with_backups() -> Fixture {
    let mut fixture = with_lydia("en").with_copies(false);
    fixture.disk = fixture
        .disk
        .clone()
        .with_folder(COPIES)
        .with_folder("C:\\D2R\\copies\\20261215-ROTW")
        .with_file("C:\\D2R\\copies\\20261215-ROTW\\Lydia.d2s", LYDIA)
        .with_folder("C:\\D2R\\copies\\20261216-ROTW")
        .with_file("C:\\D2R\\copies\\20261216-ROTW\\Lydia.d2s", LYDIA)
        .with_folder("C:\\D2R\\copies\\20261216-ROTW\\Mules")
        .with_file("C:\\D2R\\copies\\20261216-ROTW\\Mules\\Eikar.d2s", EIKAR)
        .with_folder("C:\\D2R\\copies\\notes")
        // a backup of before the modes, and one of another mode
        .with_folder("C:\\D2R\\copies\\20261216")
        .with_file("C:\\D2R\\copies\\20261216\\Lydia.d2s", LYDIA)
        .with_folder("C:\\D2R\\copies\\20261217-EXPANSION-HC")
        .with_file(
            "C:\\D2R\\copies\\20261217-EXPANSION-HC\\Old.d2s",
            EXPANSION_HC,
        );
    fixture
}

fn backup_copy(day: &str, date: &str, character_count: usize) -> BackupCopy {
    BackupCopy {
        day: day.to_owned(),
        date: date.to_owned(),
        character_count,
    }
}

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

#[test]
fn the_folder_of_the_copies_exists_when_it_is_set_and_found() {
    let found = with_backups().facade();
    let missing = with_lydia("en").with_copies(false).facade();
    let mut unset = with_backups();
    unset.configured.backup_dir = " ".to_owned();
    let unset = unset.facade();
    assert_eq!(
        [found, missing, unset].map(|facade| facade.backup_dir_exists(&facade.settings())),
        [true, false, false]
    );
}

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
        facade.backup_character("20261216-ROTW", "", "Lydia"),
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
    let (refused, logs) = deleted_rx.recv().expect("asked during the copy");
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

/// A collection started at `millis` with the first `found` runes found, as novelties.
fn runes_found(millis: i64, found: usize) -> Collection {
    let mut collection = Collection::start(Timestamp::from_millis(millis));
    for rune in 1..=found {
        collection.record(
            Sighting::scan(format!("rune:r{rune:02}"), Timestamp::from_millis(millis)),
            Recording::AfterStart,
        );
    }
    collection
}

/// [`with_backups`], the collection of Reign of the Warlock, softcore, started with 5 runes
/// found; the backup of the 16th holds a copy of it with 3 runes found, that of the 15th an
/// unreadable copy, that of the Expansion, hardcore, a copy of its own.
fn with_collection_copies() -> Fixture {
    let mut fixture = with_backups();
    fixture.collections = FakeCollectionStore::default()
        .with_collection(GameMode::default(), runes_found(1, 5))
        .with_copy(
            "C:\\D2R\\copies\\20261216-ROTW\\collection.json",
            runes_found(2, 3),
        )
        .unreadable_copy(
            "C:\\D2R\\copies\\20261215-ROTW\\collection.json",
            "bad json",
        )
        .with_copy(
            "C:\\D2R\\copies\\20261217-EXPANSION-HC\\collection.json",
            runes_found(3, 1),
        );
    fixture
}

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
        restored_rx.recv().expect("asked during the copy"),
        Err(CollectionCopyError::BackupRunning)
    );
    // once the copy is over
    assert!(facade.restore_collection("20261216-ROTW", None).is_ok());
}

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
            .backup_character("20261216-ROTW", "Mules", "Eikar")
            .is_ok()
    );
}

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
    let live_lydia = read_queries::character(&live, "", "Lydia").unwrap();
    assert_eq!(
        (live.languages.ui, live.languages.items, live.misc_items),
        (Language::Fr, Language::En, MiscItems::Listed)
    );

    let lydia = facade
        .backup_character("20261215-ROTW", "", "lydia")
        .unwrap();

    assert_eq!(lydia, live_lydia);
    assert_eq!(
        facade.backup_characters("20261215-ROTW"),
        Ok(vec![live_lydia.character])
    );
}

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
            facade.backup_character(day, "", "Lydia"),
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
        facade.backup_character("20261216-ROTW", "", "Eikar"),
        character_not_found("Eikar")
    );
    assert_eq!(
        facade.backup_character("20261216-ROTW", "Mules", "Ilda"),
        character_not_found("Ilda")
    );
    assert_eq!(
        facade
            .backup_character("20261216-ROTW", "Mules", "Eikar")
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
