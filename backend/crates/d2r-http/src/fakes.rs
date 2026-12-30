//! A hand-written fake of the application facade of the router, its answers set by the
//! tests, and what the router asked recorded.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use d2r_app::backup::backup_history::BackupRecord;
use d2r_app::backup::git_sync::GitRepo;
use d2r_app::export::format::ExportFormat;
use d2r_app::export::inventory::{ExportFile, InventoryExport};
use d2r_app::export::table::ExportWriteError;
use d2r_app::history::history_store::{HistoryPageSize, RunPage, page_of};
use d2r_app::inbound::Application;
use d2r_app::scan::item_identities::ItemIdentities;
use d2r_app::scan::item_keys::ItemKeys;
use d2r_app::scan::library::{ScanSettings, ScanTrigger};
use d2r_app::scan::scan_history::{ScanFilter, ScanRecord};
use d2r_app::scan::snapshot::Snapshot;
use d2r_app::scan::{Languages, MiscItems};
use d2r_app::settings::log_level::LogLevel;
use d2r_app::settings::overlay_place::OverlayPlace;
use d2r_app::settings::overlay_shortcut::OverlayShortcut;
use d2r_app::settings::{Backup, Settings, TimeOfDay, VersionedSettings};
use d2r_app::testing::clock::FakeClock;
use d2r_app::testing::log_capture::{Logged, captured};
use d2r_app::testing::table_writer::FakeTableWriter;
use d2r_app::time::clock::Clock;
use d2r_app::time::timestamp::Timestamp;
use d2r_core::game_mode::GameMode;
use d2r_game_data::language::Language;
use serde_json::Value;
use tracing::Level;

use crate::ports::ApiState;

mod settings_commands;
pub(crate) use settings_commands::{FakeSettingsCommands, SettingsCommand};
mod archive_commands;
pub(crate) use archive_commands::ArchiveCommand;
use archive_commands::FakeArchive;
mod backup_commands;
pub(crate) use backup_commands::{BackupCommand, FakeBackupCommands};
mod move_commands;
pub(crate) use move_commands::{FakeMoves, MoveCommand};
mod buffer_commands;
pub(crate) use buffer_commands::{BufferCommand, FakeBuffer};
mod favourites_commands;
pub(crate) use favourites_commands::{FakeFavourites, FavouritesCommand};
mod collection_commands;
pub(crate) use collection_commands::{CollectionCommand, FakeCollections};
mod restore_commands;
pub(crate) use restore_commands::{FakeRestore, RestoreCommand};
mod log_commands;
pub(crate) use log_commands::FakeLogs;
mod data_commands;
pub(crate) use data_commands::FakeData;

/// 2026-01-01T00:00:00Z, the time of the fake clock.
pub(crate) const NEW_YEAR: i64 = 1_767_225_600_000;

/// [`NEW_YEAR`] as the API writes it.
pub(crate) const NEW_YEAR_TEXT: &str = "2026-01-01T00:00:00.000Z";

/// The body of a golden error, its `timestamp` marker replaced by the time of the fake clock.
pub(crate) fn error_at_fake_time(body: &Value) -> Value {
    let mut body = body.clone();
    assert_eq!(
        body["timestamp"], "<TIMESTAMP>",
        "the body of a golden error"
    );
    body["timestamp"] = Value::from(NEW_YEAR_TEXT);
    body
}

/// The body of an error answered at the time of the fake clock.
pub(crate) fn error_now(code: &str, message: &str) -> Value {
    serde_json::json!({ "code": code, "message": message, "timestamp": NEW_YEAR_TEXT })
}

/// Runs `action` and returns its result with the events it logged at `INFO` and above, in
/// order: without the `DEBUG` line of each request answered by the router.
pub(crate) fn captured_above_debug<T>(action: impl FnOnce() -> T) -> (T, Vec<Logged>) {
    let (result, logged) = captured(action);
    let kept = logged
        .into_iter()
        .filter(|(level, _)| *level < Level::DEBUG);
    (result, kept.collect())
}

/// The answers of the application, and what the router asked it.
pub(crate) struct FakeApp {
    pub settings: Settings,
    /// Version of [`FakeApp::settings`].
    pub settings_version: u64,
    /// Whether the folder of the saves is imposed at start-up.
    pub saves_dir_imposed: bool,
    pub snapshot: Arc<Snapshot>,
    pub last_trigger: Option<ScanTrigger>,
    pub game_running: bool,
    pub next_run: Option<Timestamp>,
    pub live: bool,
    pub scan_runs: Vec<ScanRecord>,
    pub backup_running: bool,
    pub backup_runs: Vec<BackupRecord>,
    pub next_daily_at: Option<Timestamp>,
    pub next_game_at: Option<Timestamp>,
    pub git_repo: GitRepo,
    /// The folder of the copies found on the disk, none if none is.
    pub existing_backup_dir: Option<String>,
    /// Settings of each snapshot asked.
    pub scanned_with: Mutex<Vec<ScanSettings>>,
    /// Folder of each git detection.
    pub git_asked: Mutex<Vec<PathBuf>>,
    /// Commands of the settings.
    pub settings_commands: FakeSettingsCommands,
    /// Commands of the copy.
    pub backup_commands: FakeBackupCommands,
    /// The archiving.
    pub archive: FakeArchive,
    /// The export of the inventory.
    pub export: FakeExport,
    /// The item move.
    pub moves: FakeMoves,
    /// The move buffer.
    pub buffer: FakeBuffer,
    /// The favourite lists.
    pub favourites: FakeFavourites,
    /// The collections.
    pub collections: FakeCollections,
    /// The dated backups and the restore.
    pub restore: FakeRestore,
    /// The logs.
    pub logs: FakeLogs,
    /// The data of the data folder.
    pub data: FakeData,
    /// The clock: stopped at [`NEW_YEAR`] unless a test makes it advance.
    pub clock: FakeClock,
}

/// The export of the fake application: its writers are fakes, its clock stopped at
/// [`NEW_YEAR`], in UTC.
pub(crate) type FakeExport = InventoryExport<FakeTableWriter, FakeTableWriter, FakeClock>;

/// The export writing the zip of CSV files with `csv` and the `.xlsx` with `xlsx`.
pub(crate) fn fake_export(csv: FakeTableWriter, xlsx: FakeTableWriter) -> FakeExport {
    InventoryExport::new(csv, xlsx, FakeClock::new(NEW_YEAR, 0))
}

impl FakeApp {
    /// Settings of the golden files, an empty snapshot of `C:/saves`, nothing scheduled.
    pub(crate) fn new() -> Self {
        let saves_dir = PathBuf::from("C:/saves");
        FakeApp {
            settings: Settings {
                saves_dir: saves_dir.clone(),
                language: Language::En,
                item_language: Language::En,
                scan_interval_minutes: 0,
                live_scan_seconds: 0,
                mule_regex: "^(Mule|Toto)".to_owned(),
                show_misc_items: false,
                dated_collections: true,
                log_level: LogLevel::Info,
                game_mode: GameMode::default(),
                game_mode_locked: false,
                max_floating_cards: 10,
                overlay_opacity: 50,
                overlay_start_with_game: true,
                overlay_place: OverlayPlace::default(),
                overlay_shortcut: OverlayShortcut::default(),
                backup: Backup {
                    enabled: false,
                    dir: String::new(),
                    on_startup: true,
                    game_interval_minutes: 30,
                    daily_time: Some(TimeOfDay {
                        hour: 22,
                        minute: 0,
                    }),
                    git: false,
                    git_message: "{date}".to_owned(),
                    git_ssh_key: String::new(),
                    kept_copies: 10,
                },
            },
            settings_version: 1,
            saves_dir_imposed: false,
            snapshot: Arc::new(empty_snapshot(saves_dir)),
            last_trigger: Some(ScanTrigger::Startup),
            game_running: false,
            next_run: None,
            live: false,
            scan_runs: Vec::new(),
            backup_running: false,
            backup_runs: Vec::new(),
            next_daily_at: None,
            next_game_at: None,
            git_repo: GitRepo {
                git_found: true,
                repo: None,
                branch: None,
                upstream: None,
                error: None,
            },
            existing_backup_dir: None,
            scanned_with: Mutex::default(),
            git_asked: Mutex::default(),
            settings_commands: FakeSettingsCommands::default(),
            backup_commands: FakeBackupCommands::default(),
            archive: FakeArchive::default(),
            export: fake_export(
                FakeTableWriter::returning(b"csv files"),
                FakeTableWriter::returning(b"workbook"),
            ),
            moves: FakeMoves::default(),
            buffer: FakeBuffer::default(),
            favourites: FakeFavourites::default(),
            collections: FakeCollections::default(),
            restore: FakeRestore::new(empty_snapshot(PathBuf::from("C:/copies/20260101"))),
            logs: FakeLogs::default(),
            data: FakeData::default(),
            clock: FakeClock::new(NEW_YEAR, 0),
        }
    }

    /// The state of a router whose application is `app`.
    pub(crate) fn state(app: &Arc<FakeApp>) -> ApiState {
        ApiState { app: app.clone() }
    }
}

/// A snapshot of `root` without any save.
pub(crate) fn empty_snapshot(root: PathBuf) -> Snapshot {
    Snapshot {
        scanned_at: Timestamp::from_millis(NEW_YEAR),
        fingerprint: 0,
        root,
        languages: Languages {
            ui: Language::En,
            items: Language::En,
        },
        misc_items: MiscItems::Hidden,
        game_mode: GameMode::default(),
        game_modes: Vec::new(),
        root_exists: true,
        folders: Vec::new(),
        characters: Vec::new(),
        stashes: Vec::new(),
        chronicles: Vec::new(),
        items: Vec::new(),
        hidden_cells: Default::default(),
        hidden_items: Default::default(),
        inventory_carry_conflicts: Default::default(),
        experiences: Default::default(),
        stats: Default::default(),
        mercenary_stats: Default::default(),
        mercenaries: Default::default(),
        quests: Default::default(),
        skills: Default::default(),
        auras: Default::default(),
        read_characters: Default::default(),
        signatures: Vec::new(),
        item_keys: ItemKeys::default(),
        other_modes: Vec::new(),
        identities: ItemIdentities::default(),
    }
}

impl Application for FakeApp {
    fn versioned_settings(&self) -> VersionedSettings {
        VersionedSettings {
            settings: self.settings.clone(),
            version: self.settings_version,
            saves_dir_imposed: self.saves_dir_imposed,
        }
    }

    fn snapshot(&self, settings: &ScanSettings) -> Arc<Snapshot> {
        self.scanned_with.lock().unwrap().push(settings.clone());
        self.snapshot.clone()
    }

    fn last_scan_trigger(&self) -> Option<ScanTrigger> {
        self.last_trigger
    }

    fn next_scan_at(&self) -> Option<Timestamp> {
        self.next_run
    }

    fn is_live_scan(&self) -> bool {
        self.live
    }

    fn scan_page(
        &self,
        filter: ScanFilter,
        page: u32,
        size: HistoryPageSize,
    ) -> RunPage<ScanRecord> {
        let runs = self.scan_runs.iter();
        page_of(runs.filter(|run| filter.shows(run)), page, size)
    }

    fn is_backup_running(&self) -> bool {
        self.backup_running
    }

    fn backup_page(&self, page: u32, size: HistoryPageSize) -> RunPage<BackupRecord> {
        page_of(&self.backup_runs, page, size)
    }

    fn last_backup(&self) -> Option<BackupRecord> {
        self.backup_runs.last().cloned()
    }

    fn next_daily_backup_at(&self) -> Option<Timestamp> {
        self.next_daily_at
    }

    fn next_game_backup_at(&self) -> Option<Timestamp> {
        self.next_game_at
    }

    fn backup_dir_exists(&self, settings: &Settings) -> bool {
        self.existing_backup_dir.as_deref() == Some(settings.backup.dir.as_str())
    }

    fn git_repo(&self, dir: &Path) -> GitRepo {
        self.git_asked.lock().unwrap().push(dir.to_path_buf());
        self.git_repo.clone()
    }

    fn is_game_running(&self) -> bool {
        self.game_running
    }

    fn now(&self) -> Timestamp {
        self.clock.now()
    }

    fn export_inventory<'a>(
        &self,
        snapshot: &'a Snapshot,
        format: ExportFormat,
    ) -> Result<ExportFile<'a>, ExportWriteError> {
        self.export.export(snapshot, format)
    }
}
