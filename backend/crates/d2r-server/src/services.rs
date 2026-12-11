//! The services of `d2r-app` wired to the adapters of `d2r-infra` (constructor injection),
//! and the facade of the routes ([`Application`]) over them.

use std::path::Path;
use std::sync::mpsc;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use d2r_app::archive::{ArchiveError, ArchiveService, CharacterRef};
use d2r_app::backup::backup_scheduler::BackupScheduler;
use d2r_app::backup::game_process::{GameProbe, GameProcess};
use d2r_app::backup::git_sync::{GitRepo, GitSync};
use d2r_app::backup::{BackupError, BackupService, BackupTrigger};
use d2r_app::export::format::ExportFormat;
use d2r_app::export::inventory::{ExportFile, InventoryExport};
use d2r_app::export::table::ExportWriteError;
use d2r_app::history::backup_history::{BackupHistory, BackupRecord};
use d2r_app::history::history_store::RunPage;
use d2r_app::history::scan_history::{ScanHistory, ScanRecord};
use d2r_app::models::archive::MoveResult;
use d2r_app::scan::Languages;
use d2r_app::scan::library::{SaveLibrary, ScanSettings, ScanTrigger};
use d2r_app::scan::scan_scheduler::{LibraryScans, ScanScheduler, update_settings};
use d2r_app::scan::snapshot::Snapshot;
use d2r_app::settings::{
    AppSettings, BackupUpdate, Settings, SettingsError, SettingsUpdate, detect_saves_dir,
};
use d2r_app::time::clock::Clock;
use d2r_app::time::timestamp::Timestamp;
use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::language::Language;
use d2r_http::ports::{Application, ArchiveCommands, BackupCommands, SettingsCommands};
use d2r_infra::csv_zip_writer::CsvZipWriter;
use d2r_infra::fs_backup_target::FsBackupTarget;
use d2r_infra::fs_save_store::FsSaveStore;
use d2r_infra::git_process::ProcessGit;
use d2r_infra::json_history_store::JsonHistoryStore;
use d2r_infra::json_settings_store::JsonSettingsStore;
use d2r_infra::system_clock::SystemClock;
use d2r_infra::xlsx_writer::XlsxWriter;

use crate::config::Config;
use crate::shared::Shared;
use crate::timer::{Job, Jobs};
use crate::tray::{LastCopy, TrayFacade};

/// The probe of the game, shared by its cache.
pub type Probe = Arc<dyn GameProbe + Send + Sync>;
type SettingsService = AppSettings<JsonSettingsStore>;
type Library = SaveLibrary<FsSaveStore, SystemClock>;
type Game = GameProcess<Shared<dyn GameProbe + Send + Sync>, SystemClock>;
type Scans = ScanScheduler<
    LibraryScans<FsSaveStore, SystemClock, JsonSettingsStore>,
    Shared<Game>,
    SystemClock,
>;
/// One archiving at a time.
type Archive = Mutex<ArchiveService<FsSaveStore, Shared<Game>, Shared<Library>>>;
type Git = GitSync<ProcessGit, FsSaveStore, SystemClock, JsonSettingsStore>;
type Copies = BackupService<FsBackupTarget, Shared<Git>, SystemClock, JsonSettingsStore>;
type CopySchedule = BackupScheduler<Shared<Copies>, Shared<Game>, SystemClock, JsonSettingsStore>;
type Export = InventoryExport<CsvZipWriter, XlsxWriter<SystemClock>, SystemClock>;

/// The services of the application, wired.
pub struct Services {
    settings: Arc<SettingsService>,
    library: Arc<Library>,
    scans: Scans,
    scan_history: ScanHistory<JsonHistoryStore>,
    copies: Arc<Copies>,
    copy_history: BackupHistory<JsonHistoryStore>,
    copy_schedule: CopySchedule,
    git: Arc<Git>,
    game: Arc<Game>,
    archive: Archive,
    export: Export,
    clock: SystemClock,
}

impl Services {
    /// The services of `config`, the game looked for by `probe`: the settings and the
    /// histories are read, nothing is scanned nor scheduled yet.
    pub fn new(config: &Config, probe: Probe) -> Self {
        let clock = SystemClock::local();
        let settings_store = JsonSettingsStore::new(config.settings_file.clone());
        let data_dir = settings_store.data_dir();
        let settings = Arc::new(AppSettings::new(&config.configured, settings_store, || {
            detect_saves_dir(
                &FsSaveStore,
                config.user_profile.as_deref(),
                &config.user_home,
            )
        }));
        let histories = JsonHistoryStore::new(&data_dir);
        let (scan_runs, scans_received) = mpsc::channel();
        let scan_history = ScanHistory::new(histories.clone(), scans_received);
        let library = Arc::new(SaveLibrary::new(
            FsSaveStore,
            clock.clone(),
            ItemDescriber::game(),
            scan_runs,
        ));
        let game = Arc::new(GameProcess::new(Shared(probe), clock.clone()));
        let scans = ScanScheduler::new(
            LibraryScans {
                library: library.clone(),
                settings: settings.clone(),
            },
            Shared(game.clone()),
            clock.clone(),
        );
        let git = Arc::new(GitSync::new(
            settings.clone(),
            ProcessGit::new(&config.git),
            FsSaveStore,
            clock.clone(),
            data_dir,
            config.git_ssh_command,
        ));
        let (copy_runs, copies_received) = mpsc::channel();
        let copy_history = BackupHistory::new(histories, copies_received);
        let copies = Arc::new(BackupService::new(
            settings.clone(),
            FsBackupTarget,
            Shared(git.clone()),
            clock.clone(),
            copy_runs,
        ));
        let copy_schedule = BackupScheduler::new(
            settings.clone(),
            Shared(copies.clone()),
            Shared(game.clone()),
            clock.clone(),
        );
        let archive = Mutex::new(ArchiveService::new(
            FsSaveStore,
            Shared(game.clone()),
            Shared(library.clone()),
        ));
        let export =
            InventoryExport::new(CsvZipWriter, XlsxWriter::new(clock.clone()), clock.clone());
        Services {
            archive,
            export,
            settings,
            library,
            scans,
            scan_history,
            copies,
            copy_history,
            copy_schedule,
            git,
            game,
            clock,
        }
    }
}

impl Services {
    /// Schedules the scans following the settings, then scans at once (`Startup`).
    pub fn start_scans(&self) {
        let settings = self.settings.current();
        self.scans
            .start(settings.scan_interval_minutes, settings.live_scan_seconds);
        self.scan_history.record_received();
    }

    /// Schedules the copies following the settings, then copies at once if asked at startup.
    pub fn start_backups(&self) {
        self.copy_schedule.start();
        self.copy_history.record_received();
    }
}

impl Jobs for Services {
    fn now(&self) -> Timestamp {
        self.clock.now()
    }

    fn next_at(&self, job: Job) -> Option<Timestamp> {
        match job {
            Job::Scan => self.scans.next_run(),
            Job::LiveScan => self.scans.next_live_check(),
            Job::DailyBackup => self.copy_schedule.next_daily_at(),
            Job::GameBackup => self.copy_schedule.next_game_check(),
        }
    }

    fn run_if_due(&self, job: Job) {
        match job {
            Job::Scan => self.scans.scan_if_due(),
            Job::LiveScan => self.scans.live_check_if_due(),
            Job::DailyBackup => self.copy_schedule.daily_if_due(),
            Job::GameBackup => self.copy_schedule.game_check_if_due(),
        }
        self.scan_history.record_received();
        self.copy_history.record_received();
    }
}

impl SettingsCommands for Services {
    fn update_settings(&self, update: &SettingsUpdate) -> Result<Settings, SettingsError> {
        update_settings(&self.settings, &self.scans, update)
    }

    fn rescan(&self, settings: &ScanSettings) {
        self.library.refresh(settings, ScanTrigger::Manual);
        self.scan_history.record_received();
    }
}

impl BackupCommands for Services {
    fn update_backup(&self, update: &BackupUpdate) -> Result<(), SettingsError> {
        self.settings.update_backup(update)
    }

    fn reschedule_daily_backup(&self) {
        self.copy_schedule.reschedule_daily();
    }

    fn run_backup(&self, trigger: BackupTrigger) -> Result<(), BackupError> {
        let run = self.copies.run(trigger);
        self.copy_history.record_received();
        run.map(|_| ())
    }
}

impl Services {
    /// The archiving, locked; an archiving that panicked left the disk to the next one, which
    /// checks it again.
    fn archive(
        &self,
    ) -> MutexGuard<'_, ArchiveService<FsSaveStore, Shared<Game>, Shared<Library>>> {
        self.archive.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl ArchiveCommands for Services {
    fn move_characters(
        &self,
        saves_dir: &Path,
        characters: &[CharacterRef],
        target: &str,
        create_target: bool,
        force: bool,
    ) -> Result<Vec<MoveResult>, ArchiveError> {
        self.archive()
            .move_characters(saves_dir, characters, target, create_target, force)
    }

    fn create_folder(&self, saves_dir: &Path, name: Option<&str>) -> Result<(), ArchiveError> {
        self.archive().create_folder(saves_dir, name)
    }

    fn rename_folder(
        &self,
        saves_dir: &Path,
        name: &str,
        new_name: Option<&str>,
        force: bool,
    ) -> Result<(), ArchiveError> {
        self.archive()
            .rename_folder(saves_dir, name, new_name, force)
    }

    fn delete_folder(&self, saves_dir: &Path, name: &str) -> Result<(), ArchiveError> {
        self.archive().delete_folder(saves_dir, name)
    }
}

impl Application for Services {
    fn settings(&self) -> Settings {
        self.settings.current()
    }

    fn snapshot(&self, settings: &ScanSettings) -> Arc<Snapshot> {
        let snapshot = self.library.current(settings);
        self.scan_history.record_received();
        snapshot
    }

    fn last_scan_trigger(&self) -> Option<ScanTrigger> {
        self.library.last_trigger()
    }

    fn next_scan_at(&self) -> Option<Timestamp> {
        self.scans.next_run()
    }

    fn is_live_scan(&self) -> bool {
        self.scans.is_live()
    }

    fn scan_page(&self, page: i32, size: i32) -> RunPage<ScanRecord> {
        self.scan_history.page(page, size)
    }

    fn is_backup_running(&self) -> bool {
        self.copies.is_running()
    }

    fn backup_page(&self, page: i32, size: i32) -> RunPage<BackupRecord> {
        self.copy_history.page(page, size)
    }

    fn last_backup(&self) -> Option<BackupRecord> {
        self.copy_history.last()
    }

    fn next_daily_backup_at(&self) -> Option<Timestamp> {
        self.copy_schedule.next_daily_at()
    }

    fn next_game_backup_at(&self) -> Option<Timestamp> {
        self.copy_schedule.next_game_at()
    }

    fn git_repo(&self, dir: &Path) -> GitRepo {
        self.git.detect_cached(dir)
    }

    fn is_game_running(&self) -> bool {
        self.game.is_running()
    }

    fn now(&self) -> Timestamp {
        Jobs::now(self)
    }

    fn export_inventory<'a>(
        &self,
        snapshot: &'a Snapshot,
        format: ExportFormat,
    ) -> Result<ExportFile<'a>, ExportWriteError> {
        self.export.export(snapshot, format)
    }
}

impl TrayFacade for Services {
    fn game_running(&self) -> bool {
        self.is_game_running()
    }

    fn last_copy(&self) -> Option<LastCopy> {
        self.last_backup().map(|last| LastCopy {
            at: self.clock.local_date_time(last.run.started_at),
            failed: last.run.error.is_some(),
        })
    }

    fn interface_language(&self) -> Language {
        self.settings.current().language
    }

    fn backup_now(&self) -> Result<(), BackupError> {
        self.run_backup(BackupTrigger::Manual)
    }

    fn rescan_now(&self) {
        let settings = self.settings.current();
        self.rescan(&ScanSettings {
            saves_dir: settings.saves_dir,
            languages: Languages {
                ui: settings.language,
                items: settings.item_language,
            },
        });
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::ops::Deref;
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    use d2r_app::archive::{ArchiveError, CharacterRef};
    use d2r_app::backup::BackupError;
    use d2r_app::backup::BackupTrigger;
    use d2r_app::backup::game_process::GameProbe;
    use d2r_app::scan::Languages;
    use d2r_app::scan::library::{ScanSettings, ScanTrigger};
    use d2r_app::settings::{BackupUpdate, ConfiguredSettings, SettingsError, SettingsUpdate};
    use d2r_app::time::clock::Clock;
    use d2r_app::time::timestamp::Timestamp;
    use d2r_core::language::Language;
    use d2r_http::ports::{Application, ArchiveCommands, BackupCommands, SettingsCommands};
    use d2r_infra::system_clock::SystemClock;

    use super::Services;
    use crate::config::Config;
    use crate::temp_dir::TempDir;
    use crate::timer::{Job, Jobs};
    use crate::tray::{LastCopy, TrayFacade};

    /// The game, running or not as the test says.
    #[derive(Default)]
    struct FakeGame(AtomicBool);

    impl GameProbe for FakeGame {
        fn is_running(&self) -> bool {
            self.0.load(Ordering::SeqCst)
        }
    }

    /// Now, on the clock of the system.
    fn now() -> Timestamp {
        SystemClock::local().now()
    }

    /// A folder of saves `saves`, the data in `data`, all in a temporary folder.
    struct Fixture {
        dir: Arc<TempDir>,
        config: Config,
        game: Arc<FakeGame>,
    }

    impl Fixture {
        /// The saves in an empty `saves` folder, nothing scheduled nor copied, git missing.
        fn new() -> Self {
            let dir = Arc::new(TempDir::new());
            fs::create_dir(dir.path().join("saves")).unwrap();
            let config = Config {
                configured: ConfiguredSettings {
                    saves_dir: dir.path().join("saves").display().to_string(),
                    scan_interval_minutes: 10,
                    live_scan_seconds: 0,
                    ..ConfiguredSettings::default()
                },
                settings_file: dir.path().join("data").join("settings.json"),
                git: dir.path().join("no-git.exe").display().to_string(),
                git_ssh_command: false,
                address: "127.0.0.1".to_owned(),
                port: 0,
                web_dir: None,
                user_profile: None,
                user_home: dir.path().join("home"),
                log_max_size_mb: 10,
                tray: false,
            };
            Fixture {
                dir,
                config,
                game: Arc::default(),
            }
        }

        fn path(&self, relative: &str) -> PathBuf {
            self.dir.path().join(relative)
        }

        /// Copies enabled into `copies`, with a daily copy, at startup if `on_startup`.
        fn with_copies(mut self, on_startup: bool) -> Self {
            self.config.configured.backup_enabled = true;
            self.config.configured.backup_dir = self.path("copies").display().to_string();
            self.config.configured.backup_on_startup = on_startup;
            self
        }

        /// The services of the fixture; they keep its folder until they are dropped, even
        /// after the fixture, since they write their histories there.
        fn services(&self) -> TestServices {
            TestServices {
                services: Services::new(&self.config, self.game.clone()),
                _dir: Arc::clone(&self.dir),
            }
        }
    }

    /// Services that keep the folder of their fixture; dropped before it.
    struct TestServices {
        services: Services,
        _dir: Arc<TempDir>,
    }

    impl Deref for TestServices {
        type Target = Services;

        fn deref(&self) -> &Services {
            &self.services
        }
    }

    /// Number of the runs with the trigger `trigger` in the file `history/<name>.json` of the
    /// data folder of `fixture`, as written on the disk (0 without file).
    fn written(fixture: &Fixture, name: &str, trigger: &str) -> usize {
        fs::read_to_string(fixture.path(&format!("data/history/{name}.json")))
            .unwrap_or_default()
            .matches(&format!("\"trigger\":\"{trigger}\""))
            .count()
    }

    /// The scan settings of `services`.
    fn scan_settings(services: &Services) -> ScanSettings {
        let settings = services.settings();
        ScanSettings {
            saves_dir: settings.saves_dir,
            languages: Languages {
                ui: settings.language,
                items: settings.item_language,
            },
        }
    }

    #[test]
    fn the_folder_of_a_test_is_deleted_once_its_services_are_dropped_even_after_its_fixture() {
        let fixture = Fixture::new();
        let root = fixture.dir.path().to_path_buf();
        let services = fixture.services();
        drop(fixture);
        // the history of the scans written in the data folder
        services.start_scans();
        drop(services);
        assert!(!root.exists(), "{} left behind", root.display());
    }

    #[test]
    fn the_settings_are_the_configured_ones_overridden_by_their_file() {
        let fixture = Fixture::new();
        fs::create_dir_all(fixture.path("data")).unwrap();
        fs::write(fixture.path("data/settings.json"), r#"{"language":"en"}"#).unwrap();
        let settings = fixture.services().settings();
        assert_eq!(settings.saves_dir, fixture.path("saves"));
        assert_eq!(settings.language, Language::En);
        assert_eq!(settings.scan_interval_minutes, 10);
    }

    #[test]
    fn without_a_folder_of_the_saves_it_is_looked_for_in_the_windows_profile() {
        let mut fixture = Fixture::new();
        let saves = fixture.path("profile/Saved Games/Diablo II Resurrected");
        fs::create_dir_all(&saves).unwrap();
        fixture.config.configured.saves_dir = String::new();
        fixture.config.user_profile = Some(fixture.path("profile"));
        assert_eq!(fixture.services().settings().saves_dir, saves);
    }

    #[test]
    fn the_first_snapshot_scans_and_is_recorded_in_the_history_of_the_scans() {
        let fixture = Fixture::new();
        let services = fixture.services();
        assert_eq!(services.last_scan_trigger(), None);
        assert_eq!(services.scan_page(0, 10).total, 0);

        let snapshot = services.snapshot(&scan_settings(&services));

        assert!(snapshot.root_exists);
        assert_eq!(snapshot.root, fixture.path("saves"));
        assert_eq!(services.last_scan_trigger(), Some(ScanTrigger::Startup));
        let page = services.scan_page(0, 10);
        assert_eq!(page.total, 1);
        assert_eq!(page.items[0].trigger, ScanTrigger::Startup);
        assert!(fixture.path("data/history/scans.json").is_file());
    }

    #[test]
    fn each_scan_is_written_to_the_history_file_before_its_call_returns() {
        let fixture = Fixture::new();
        let services = fixture.services();
        services.snapshot(&scan_settings(&services));
        assert_eq!(written(&fixture, "scans", "STARTUP"), 1);
        services.rescan(&scan_settings(&services));
        services.rescan_now();
        assert_eq!(written(&fixture, "scans", "MANUAL"), 2);
        // a snapshot taken after a change
        services
            .create_folder(&fixture.path("saves"), Some("New"))
            .unwrap();
        services.snapshot(&scan_settings(&services));
        assert_eq!(written(&fixture, "scans", "CHANGE"), 1);

        let fixture = Fixture::new();
        fixture.services().start_scans();
        assert_eq!(written(&fixture, "scans", "STARTUP"), 1);
    }

    #[test]
    fn each_copy_is_written_to_the_history_file_before_its_call_returns() {
        let fixture = Fixture::new().with_copies(true);
        let services = fixture.services();
        services.start_backups();
        assert_eq!(written(&fixture, "backups", "STARTUP"), 1);
        services.run_backup(BackupTrigger::Manual).unwrap();
        services.backup_now().unwrap();
        assert_eq!(written(&fixture, "backups", "MANUAL"), 2);
    }

    #[test]
    fn the_history_of_the_scans_is_read_back_from_the_data_folder() {
        let fixture = Fixture::new();
        let first = fixture.services();
        first.snapshot(&scan_settings(&first));
        assert_eq!(fixture.services().scan_page(0, 10).total, 1);
    }

    #[test]
    fn nothing_is_scheduled_before_the_start() {
        let services = Fixture::new().with_copies(false).services();
        assert_eq!(services.next_scan_at(), None);
        assert!(!services.is_live_scan());
        assert_eq!(services.next_daily_backup_at(), None);
        assert_eq!(services.next_game_backup_at(), None);
    }

    #[test]
    fn a_copy_is_recorded_in_the_history_of_the_copies() {
        let fixture = Fixture::new().with_copies(false);
        let services = fixture.services();
        assert_eq!(services.last_backup(), None);

        services.copies.run(BackupTrigger::Manual).unwrap();

        assert!(!services.is_backup_running());
        let last = services.last_backup().unwrap();
        assert_eq!(last.run.trigger, BackupTrigger::Manual);
        assert_eq!(services.backup_page(0, 10).total, 1);
        assert!(fixture.path("data/history/backups.json").is_file());
    }

    #[test]
    fn a_copy_is_seen_running_while_it_runs() {
        let fixture = Fixture::new().with_copies(false);
        for number in 0..50 {
            fs::write(fixture.path(&format!("saves/{number}.d2s")), [0; 4096]).unwrap();
        }
        let services = fixture.services();
        let seen = std::thread::scope(|scope| {
            let copy = scope.spawn(|| services.copies.run(BackupTrigger::Manual));
            let mut seen = false;
            while !copy.is_finished() {
                seen |= services.is_backup_running();
            }
            copy.join().unwrap().unwrap();
            seen
        });
        assert!(seen);
        assert!(!services.is_backup_running());
    }

    #[test]
    fn a_copy_while_the_game_runs_gives_the_next_one() {
        let fixture = Fixture::new().with_copies(false);
        fixture.game.0.store(true, Ordering::SeqCst);
        let services = fixture.services();
        let before = now();

        services.copy_schedule.game_check();

        assert_eq!(
            services.last_backup().unwrap().run.trigger,
            BackupTrigger::GameStart
        );
        let next = services.next_game_backup_at().unwrap();
        let interval = Duration::from_mins(30);
        assert!((before + interval..=now() + interval).contains(&next));
    }

    #[test]
    fn the_game_is_the_one_of_the_probe() {
        let fixture = Fixture::new();
        fixture.game.0.store(true, Ordering::SeqCst);
        assert!(fixture.services().is_game_running());
        assert!(!Fixture::new().services().is_game_running());
    }

    #[test]
    fn git_is_the_configured_executable() {
        let fixture = Fixture::new();
        let repo = fixture.services().git_repo(&fixture.path("saves"));
        assert!(!repo.git_found);
    }

    #[test]
    fn the_time_is_the_one_of_the_system() {
        let services = Fixture::new().services();
        let before = now();
        let time = Application::now(&*services);
        assert!((before..=now()).contains(&time));
    }

    #[test]
    fn the_start_of_the_scans_scans_and_schedules_the_next_one() {
        let services = Fixture::new().services();
        let before = now();

        services.start_scans();

        assert_eq!(services.last_scan_trigger(), Some(ScanTrigger::Startup));
        let next = services.next_scan_at().unwrap();
        let interval = Duration::from_mins(10);
        assert!((before + interval..=now() + interval).contains(&next));
        assert_eq!(services.next_at(Job::Scan), Some(next));
        assert_eq!(services.next_at(Job::LiveScan), None);
    }

    #[test]
    fn a_scan_that_is_not_due_does_not_run() {
        let services = Fixture::new().services();
        services.start_scans();
        let next = services.next_at(Job::Scan);

        services.run_if_due(Job::Scan);

        assert_eq!(services.scan_page(0, 10).total, 1);
        assert_eq!(services.next_at(Job::Scan), next);
    }

    #[test]
    fn the_live_check_sees_the_game_once_due_and_scans_a_changed_save() {
        let mut fixture = Fixture::new();
        fixture.config.configured.live_scan_seconds = 1;
        fixture.game.0.store(true, Ordering::SeqCst);
        let services = fixture.services();
        services.start_scans();
        let due = services.next_at(Job::LiveScan).unwrap();
        services.run_if_due(Job::LiveScan);
        assert!(!services.is_live_scan());

        fs::write(fixture.path("saves/Hero.d2s"), b"save").unwrap();
        std::thread::sleep(due.saturating_duration_since(now()) + Duration::from_millis(50));
        services.run_if_due(Job::LiveScan);

        assert!(services.is_live_scan());
        assert!(services.next_at(Job::LiveScan).unwrap() > due);
        assert_eq!(written(&fixture, "scans", "LIVE"), 1);
    }

    #[test]
    fn the_start_of_the_copies_copies_and_schedules_them() {
        let services = Fixture::new().with_copies(true).services();
        let before = now();

        services.start_backups();

        assert_eq!(
            services.last_backup().unwrap().run.trigger,
            BackupTrigger::Startup
        );
        let daily = services.next_daily_backup_at().unwrap();
        assert!(daily > before);
        assert_eq!(services.next_at(Job::DailyBackup), Some(daily));
        let game = services.next_at(Job::GameBackup).unwrap();
        let check = Duration::from_secs(15);
        assert!((before + check..=now() + check).contains(&game));
    }

    #[test]
    fn copies_that_are_not_due_do_not_run() {
        let services = Fixture::new().with_copies(false).services();
        services.start_backups();

        services.run_if_due(Job::DailyBackup);
        services.run_if_due(Job::GameBackup);

        assert_eq!(services.last_backup(), None);
    }

    #[test]
    fn a_new_scan_interval_reschedules_the_periodic_scan() {
        let services = Fixture::new().services();
        services.start_scans();
        let before = now();

        let settings = services
            .update_settings(&SettingsUpdate {
                scan_interval_minutes: Some(20),
                ..SettingsUpdate::default()
            })
            .unwrap();

        assert_eq!(settings.scan_interval_minutes, 20);
        let next = services.next_scan_at().unwrap();
        let interval = Duration::from_mins(20);
        assert!((before + interval..=now() + interval).contains(&next));
    }

    #[test]
    fn a_refused_setting_changes_nothing() {
        let services = Fixture::new().services();
        let refused = services.update_settings(&SettingsUpdate {
            scan_interval_minutes: Some(-1),
            ..SettingsUpdate::default()
        });
        assert!(matches!(
            refused,
            Err(SettingsError::ScanIntervalOutOfRange { .. })
        ));
        assert_eq!(services.settings().scan_interval_minutes, 10);
    }

    #[test]
    fn a_rescan_scans_with_the_manual_trigger() {
        let services = Fixture::new().services();
        services.snapshot(&scan_settings(&services));

        services.rescan(&scan_settings(&services));

        assert_eq!(services.last_scan_trigger(), Some(ScanTrigger::Manual));
        assert_eq!(services.scan_page(0, 10).total, 2);
    }

    #[test]
    fn a_daily_copy_set_then_rescheduled_is_scheduled() {
        let fixture = Fixture::new();
        let services = fixture.services();
        services
            .update_backup(&BackupUpdate {
                enabled: Some(true),
                dir: Some(fixture.path("copies").display().to_string()),
                ..BackupUpdate::default()
            })
            .unwrap();
        assert!(services.settings().backup.active());
        assert_eq!(services.next_daily_backup_at(), None);

        services.reschedule_daily_backup();

        assert!(services.next_daily_backup_at().unwrap() > now());
    }

    #[test]
    fn a_refused_copy_setting_changes_nothing() {
        let services = Fixture::new().services();
        let refused = services.update_backup(&BackupUpdate {
            enabled: Some(true),
            ..BackupUpdate::default()
        });
        assert_eq!(refused, Err(SettingsError::MissingBackupDir));
        assert!(!services.settings().backup.enabled);
    }

    #[test]
    fn a_copy_asked_runs_even_disabled_but_needs_a_folder() {
        let fixture = Fixture::new();
        assert_eq!(
            fixture.services().run_backup(BackupTrigger::Manual),
            Err(BackupError::NoBackupFolder)
        );
        let mut fixture = fixture;
        fixture.config.configured.backup_dir = fixture.path("copies").display().to_string();
        let services = fixture.services();

        services.run_backup(BackupTrigger::Manual).unwrap();

        assert_eq!(
            services.last_backup().unwrap().run.trigger,
            BackupTrigger::Manual
        );
    }

    #[test]
    fn a_folder_created_renamed_then_deleted_changes_the_disk_and_the_snapshot() {
        let fixture = Fixture::new();
        let services = fixture.services();
        let saves = fixture.path("saves");
        services.snapshot(&scan_settings(&services));

        services.create_folder(&saves, Some("Old")).unwrap();
        assert!(saves.join("Old").is_dir());
        let snapshot = services.snapshot(&scan_settings(&services));
        assert_eq!(services.last_scan_trigger(), Some(ScanTrigger::Change));
        let names: Vec<&str> = snapshot.folders.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["", "Old"]);

        services
            .rename_folder(&saves, "Old", Some("New"), false)
            .unwrap();
        assert!(saves.join("New").is_dir());
        assert!(!saves.join("Old").exists());

        services.delete_folder(&saves, "New").unwrap();
        assert!(!saves.join("New").exists());
        let snapshot = services.snapshot(&scan_settings(&services));
        assert_eq!(snapshot.folders.len(), 1);
    }

    #[test]
    fn a_character_moves_to_an_archive_folder_unless_the_game_runs() {
        let fixture = Fixture::new();
        let saves = fixture.path("saves");
        fs::write(saves.join("Hero.d2s"), b"save").unwrap();
        fixture.game.0.store(true, Ordering::SeqCst);
        let services = fixture.services();
        let hero = [CharacterRef {
            folder: None,
            name: "Hero".to_owned(),
        }];

        assert_eq!(
            services.move_characters(&saves, &hero, "Old", true, false),
            Err(ArchiveError::GameRunning)
        );
        assert!(saves.join("Hero.d2s").is_file());

        let moved = services
            .move_characters(&saves, &hero, "Old", true, true)
            .unwrap();

        assert_eq!(moved[0].files, ["Hero.d2s"]);
        assert!(saves.join("Old").join("Hero.d2s").is_file());
    }

    #[test]
    fn the_menu_of_the_tray_reads_the_game_and_the_last_copy() {
        let fixture = Fixture::new().with_copies(false);
        fixture.game.0.store(true, Ordering::SeqCst);
        let services = fixture.services();
        assert!(services.game_running());
        assert_eq!(services.last_copy(), None);

        services.backup_now().unwrap();

        let last = services.last_backup().unwrap();
        assert_eq!(last.run.trigger, BackupTrigger::Manual);
        let started = last.run.started_at;
        assert_eq!(
            services.last_copy(),
            Some(LastCopy {
                at: SystemClock::local().local_date_time(started),
                failed: false,
            })
        );
        assert!(!Fixture::new().services().game_running());
    }

    #[test]
    fn the_menu_of_the_tray_cannot_back_up_without_a_folder() {
        let services = Fixture::new().services();
        assert_eq!(services.backup_now(), Err(BackupError::NoBackupFolder));
        assert_eq!(services.last_copy(), None);
    }

    #[test]
    fn the_menu_of_the_tray_speaks_the_language_of_the_interface() {
        let mut fixture = Fixture::new();
        assert_eq!(fixture.services().interface_language(), Language::Fr);
        fixture.config.configured.language = "en".to_owned();
        assert_eq!(fixture.services().interface_language(), Language::En);
    }

    #[test]
    fn the_menu_of_the_tray_sees_a_failed_copy() {
        let fixture = Fixture::new().with_copies(false);
        fs::write(fixture.path("saves/Hero.d2s"), b"save").unwrap();
        // a file where the folder of the copies should be
        fs::write(fixture.path("copies"), b"").unwrap();
        let services = fixture.services();

        services.backup_now().unwrap();

        assert!(services.last_backup().unwrap().run.error.is_some());
        assert!(services.last_copy().unwrap().failed);
    }

    #[test]
    fn the_menu_of_the_tray_rescans_with_the_settings() {
        let fixture = Fixture::new();
        let services = fixture.services();

        services.rescan_now();

        assert_eq!(services.last_scan_trigger(), Some(ScanTrigger::Manual));
        let snapshot = services.snapshot(&scan_settings(&services));
        assert_eq!(snapshot.root, fixture.path("saves"));
        assert_eq!(services.scan_page(0, 10).total, 1);
    }
}
