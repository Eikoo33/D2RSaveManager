//! The adapters of `d2r-infra` handed to the application facade of `d2r-app` (constructor
//! injection): the facade holds the use cases and their sequences, this module only chooses
//! the adapters and their configuration.

use std::marker::PhantomData;
use std::sync::Arc;

use d2r_app::backup::trash::Trash;
use d2r_app::facade::{Adapters, AppFacade, Ports, Setup};
use d2r_app::folder_opener::FolderOpener;
use d2r_app::game_process::GameProbe;
use d2r_app::logs::{OVERLAY_LOG, logs_folder};
use d2r_app::time::clock::Clock;
use d2r_infra::csv_zip_writer::CsvZipWriter;
use d2r_infra::data_folder::FsDataFolder;
use d2r_infra::fs_backup_target::FsBackupTarget;
use d2r_infra::fs_save_store::FsSaveStore;
use d2r_infra::git_process::ProcessGit;
use d2r_infra::json_collection_store::JsonCollectionStore;
use d2r_infra::json_favourites_store::JsonFavouritesStore;
use d2r_infra::json_history_store::JsonHistoryStore;
use d2r_infra::json_move_buffer_store::JsonMoveBufferStore;
use d2r_infra::json_settings_store::JsonSettingsStore;
use d2r_infra::log_folder::LogFolder;
use d2r_infra::system_clock::SystemClock;
use d2r_infra::xlsx_writer::XlsxWriter;

use crate::config::Config;
use crate::logging::{self, LevelSwitch};

/// The probe of the game, shared by its cache.
pub type Probe = Arc<dyn GameProbe + Send + Sync>;

/// The opener of the folders in the file explorer.
pub type Folders = Arc<dyn FolderOpener + Send + Sync>;

/// The Recycle Bin, where a backup deleted by the user goes.
pub type RecycleBins = Arc<dyn Trash + Send + Sync>;

/// The adapters of the server: the disk, the clock `C` (the clock of the system, but for the
/// replay of the golden files) and the processes of the system.
pub struct ServerPorts<C = SystemClock>(PhantomData<C>);

impl<C: Clock + Clone + Send + Sync + 'static> Ports for ServerPorts<C> {
    type Saves = FsSaveStore;
    type Clock = C;
    type Histories = JsonHistoryStore;
    type Settings = JsonSettingsStore;
    type Game = Probe;
    type Target = FsBackupTarget;
    type Git = ProcessGit;
    type Csv = CsvZipWriter;
    type Xlsx = XlsxWriter<C>;
    type MoveBuffer = JsonMoveBufferStore;
    type Favourites = JsonFavouritesStore;
    type Collections = JsonCollectionStore;
    type DatedCollections = JsonCollectionStore;
    type Data = FsDataFolder;
    type LogLevels = LevelSwitch;
    type LogFiles = LogFolder;
    type Folders = Folders;
    type Trash = RecycleBins;
}

/// The services of the application, over the adapters of the server.
pub type Services = AppFacade<ServerPorts>;

/// The services of `config`, the game looked for by `probe`, the level of the logs set by
/// `log_levels`, the folders opened by `folders`, the deleted backups sent to `trash`: the
/// settings and the histories are read from the data folder, nothing is scanned nor scheduled
/// yet.
pub fn services(
    config: &Config,
    probe: Probe,
    log_levels: LevelSwitch,
    folders: Folders,
    trash: RecycleBins,
) -> Services {
    services_at(
        config,
        probe,
        log_levels,
        folders,
        trash,
        SystemClock::local(),
    )
}

/// The [`services`] read on `clock` instead of the clock of the system: the replay of the
/// golden files reads a stopped clock, so that the dates the application records (the start
/// of a collection) are always the same.
pub fn services_at<C: Clock + Clone + Send + Sync + 'static>(
    config: &Config,
    probe: Probe,
    log_levels: LevelSwitch,
    folders: Folders,
    trash: RecycleBins,
    clock: C,
) -> AppFacade<ServerPorts<C>> {
    let settings = JsonSettingsStore::new(config.settings_file.clone());
    let data_dir = settings.data_dir();
    AppFacade::new(
        Adapters {
            saves: FsSaveStore,
            clock: clock.clone(),
            histories: JsonHistoryStore::new(&data_dir),
            settings,
            game: probe,
            backup_target: FsBackupTarget,
            git: ProcessGit::new(&config.git),
            csv: CsvZipWriter,
            xlsx: XlsxWriter::new(clock),
            move_buffer: JsonMoveBufferStore::new(&data_dir),
            favourites: JsonFavouritesStore::new(&data_dir),
            collections: JsonCollectionStore::new(&data_dir),
            dated_collections: JsonCollectionStore::new(&data_dir),
            data: FsDataFolder::new(&data_dir),
            log_levels,
            log_files: LogFolder::new(logs_folder(&data_dir), logging::NAME),
            overlay_log_files: LogFolder::new(logs_folder(&data_dir), OVERLAY_LOG),
            folders,
            trash,
        },
        &Setup {
            configured: &config.configured,
            user_profile: config.user_profile.as_deref(),
            user_home: &config.user_home,
            data_dir,
            git_ssh_command: config.git_ssh_command,
        },
    )
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io;
    use std::ops::Deref;
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use d2r_app::archive::{ArchiveError, CharacterRef};
    use d2r_app::backup::BackupTrigger;
    use d2r_app::collection::collection_dto::CollectionState;
    use d2r_app::game_process::GameProbe;
    use d2r_app::history::history_store::HistoryPageSize;
    use d2r_app::inbound::{
        Application, ArchiveCommands, BackupCommands, BufferCommands, CollectionCommands,
        DataCommands, FavouritesCommands, LogCommands, RestoreCommands, TrayFacade,
    };
    use d2r_app::logs::recent_logs::{LogQuery, LogSource};
    use d2r_app::scan::item_key::ItemKey;
    use d2r_app::scan::library::ScanSettings;
    use d2r_app::scan::scan_history::ScanFilter;
    use d2r_app::settings::ConfiguredSettings;
    use d2r_app::testing::folder_opener::FakeFolderOpener;
    use d2r_app::testing::trash::FakeTrash;
    use d2r_app::time::clock::Clock;
    use d2r_game_data::language::Language;
    use d2r_infra::system_clock::SystemClock;
    use d2r_test_tag::tag;
    use tracing_subscriber::fmt::writer::BoxMakeWriter;

    use super::{Services, services};
    use crate::config::Config;
    use crate::logging::{self, LevelSwitch};
    use tempfile::TempDir;

    /// A switch of the level of logs that no test reads.
    fn log_levels() -> LevelSwitch {
        let clock = Arc::new(SystemClock::local());
        logging::dispatch(None, BoxMakeWriter::new(io::sink), clock, None).1
    }

    const LYDIA: &[u8] = include_bytes!("../../../testdata/saves/Lydia.d2s");

    /// The game, running or not as the test says.
    #[derive(Default)]
    struct FakeGame(AtomicBool);

    impl GameProbe for FakeGame {
        fn is_running(&self) -> bool {
            self.0.load(Ordering::SeqCst)
        }
    }

    /// A folder of saves `saves`, the data in `data`, all in a temporary folder.
    struct Fixture {
        dir: Arc<TempDir>,
        config: Config,
        game: Arc<FakeGame>,
        folders: Arc<FakeFolderOpener>,
        trash: Arc<FakeTrash>,
    }

    impl Fixture {
        /// The saves in an empty `saves` folder, nothing scheduled nor copied, git missing.
        fn new() -> Self {
            let dir = Arc::new(TempDir::new().expect("temporary folder"));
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
                log_max_files: 5,
                tray: false,
            };
            Fixture {
                dir,
                config,
                game: Arc::default(),
                folders: Arc::default(),
                trash: Arc::default(),
            }
        }

        fn path(&self, relative: &str) -> PathBuf {
            self.dir.path().join(relative)
        }

        /// Copies enabled into `copies`, not at startup.
        fn with_copies(mut self) -> Self {
            self.config.configured.backup_enabled = true;
            self.config.configured.backup_dir = self.path("copies").display().to_string();
            self.config.configured.backup_on_startup = false;
            self
        }

        /// The services of the fixture; they keep its folder until they are dropped, even
        /// after the fixture, since they write their histories there.
        fn services(&self) -> TestServices {
            TestServices {
                services: services(
                    &self.config,
                    self.game.clone(),
                    log_levels(),
                    self.folders.clone(),
                    self.trash.clone(),
                ),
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
        ScanSettings::of(&services.settings())
    }

    #[tag(integration)]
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

    #[tag(integration)]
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

    #[tag(integration)]
    #[test]
    fn without_a_folder_of_the_saves_it_is_looked_for_in_the_windows_profile() {
        let mut fixture = Fixture::new();
        let saves = fixture.path("profile/Saved Games/Diablo II Resurrected");
        fs::create_dir_all(&saves).unwrap();
        fixture.config.configured.saves_dir = String::new();
        fixture.config.user_profile = Some(fixture.path("profile"));
        assert_eq!(fixture.services().settings().saves_dir, saves);
    }

    #[tag(integration)]
    #[test]
    fn the_saves_are_scanned_on_the_disk_and_the_scans_written_to_the_data_folder() {
        let fixture = Fixture::new();
        let services = fixture.services();

        let snapshot = services.snapshot(&scan_settings(&services));

        assert!(snapshot.root_exists);
        assert_eq!(snapshot.root, fixture.path("saves"));
        assert_eq!(written(&fixture, "scans", "STARTUP"), 1);
        // read back by the next services
        assert_eq!(
            fixture
                .services()
                .scan_page(
                    ScanFilter::All,
                    0,
                    HistoryPageSize::new(10).expect("a page size")
                )
                .total,
            1
        );
    }

    #[tag(integration)]
    #[test]
    fn the_saves_are_copied_on_the_disk_and_the_copies_written_to_the_data_folder() {
        let fixture = Fixture::new().with_copies();
        fs::write(fixture.path("saves/Lydia.d2s"), LYDIA).unwrap();
        let services = fixture.services();

        services.run_backup(BackupTrigger::Manual).unwrap();

        // the dated folder of Reign of the Warlock, softcore
        let target_dirs = services.last_backup().unwrap().run.target_dirs;
        assert_eq!(target_dirs.len(), 1, "{target_dirs:?}");
        let target = PathBuf::from(&target_dirs[0]);
        assert!(target.starts_with(fixture.path("copies")));
        assert!(target.to_string_lossy().ends_with("-ROTW"), "{target:?}");
        assert_eq!(fs::read(target.join("Lydia.d2s")).unwrap(), LYDIA);
        assert_eq!(written(&fixture, "backups", "MANUAL"), 1);
        // read back by the next services
        assert_eq!(
            fixture
                .services()
                .backup_page(0, HistoryPageSize::new(10).expect("a page size"))
                .total,
            1
        );
    }

    #[tag(integration)]
    #[test]
    fn the_collection_is_copied_on_the_disk_into_the_dated_folder_of_its_mode() {
        let fixture = Fixture::new().with_copies();
        fs::write(fixture.path("saves/Lydia.d2s"), LYDIA).unwrap();
        let services = fixture.services();
        // the first scan sees Lydia: the collection of her mode is taken over
        assert_eq!(services.collection().state, CollectionState::Started);

        services.run_backup(BackupTrigger::Manual).unwrap();

        let target = PathBuf::from(&services.last_backup().unwrap().run.target_dirs[0]);
        assert_eq!(
            fs::read_to_string(target.join("collection.json")).unwrap(),
            fs::read_to_string(fixture.path("data/collection/rotw.json")).unwrap()
        );
        // nothing written in the saves folder but the character
        let saves: Vec<_> = fs::read_dir(fixture.path("saves"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(saves, ["Lydia.d2s"]);
    }

    #[tag(integration)]
    #[test]
    fn the_game_is_the_one_of_the_probe() {
        let fixture = Fixture::new();
        fixture.game.0.store(true, Ordering::SeqCst);
        assert!(fixture.services().is_game_running());
        assert!(!Fixture::new().services().is_game_running());
    }

    #[tag(integration)]
    #[test]
    fn git_is_the_configured_executable() {
        let fixture = Fixture::new();
        let repo = fixture.services().git_repo(&fixture.path("saves"));
        assert!(!repo.git_found);
    }

    #[tag(integration)]
    #[test]
    fn the_time_is_the_one_of_the_system() {
        let services = Fixture::new().services();
        let before = SystemClock::local().now();
        let time = Application::now(&*services);
        assert!((before..=SystemClock::local().now()).contains(&time));
    }

    #[tag(integration)]
    #[test]
    fn a_character_moves_on_the_disk_to_an_archive_folder_unless_the_game_runs() {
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
        services
            .move_characters(&saves, &hero, "Old", true, true)
            .unwrap();

        assert!(saves.join("Old").join("Hero.d2s").is_file());
    }

    #[tag(integration)]
    #[test]
    fn the_menu_of_the_tray_dates_the_last_copy_in_local_time() {
        let fixture = Fixture::new().with_copies();
        let services = fixture.services();

        services.backup_now().unwrap();

        let started = services.last_backup().unwrap().run.started_at;
        assert_eq!(
            services.last_copy().map(|copy| copy.at),
            Some(SystemClock::local().local_date_time(started))
        );
    }

    #[tag(integration)]
    #[test]
    fn the_move_buffer_is_kept_in_the_data_folder() {
        let fixture = Fixture::new();
        fs::write(fixture.path("saves/Lydia.d2s"), LYDIA).unwrap();
        // Venom Grip, named by its game identifier
        let venom_grip = ItemKey::Game(0x9eb4_5d0e);

        let added = fixture.services().add_to_buffer(&venom_grip).unwrap();

        // the buffer of the mode of Lydia, Reign of the Warlock softcore
        assert!(fixture.path("data/move-buffer-rotw.json").is_file());
        // read back by the next services
        let listing = fixture.services().list_buffer();
        assert_eq!(listing.entries.len(), 1);
        assert_eq!(listing.entries[0].reference, added);
    }

    #[tag(integration)]
    #[test]
    fn the_favourite_lists_are_kept_in_the_data_folder() {
        let fixture = Fixture::new();
        fs::write(fixture.path("saves/Lydia.d2s"), LYDIA).unwrap();
        // Venom Grip, named by its game identifier
        let venom_grip = ItemKey::Game(0x9eb4_5d0e);
        let services = fixture.services();
        services.create_favourite_list("Gloves").unwrap();

        let added = services.add_favourite("Gloves", &venom_grip, None).unwrap();

        // the lists of the mode of Lydia, Reign of the Warlock softcore
        assert!(fixture.path("data/favourites/rotw/Gloves.json").is_file());
        // read back by the next services
        assert_eq!(fixture.services().favourites(), Ok(added));
    }

    #[tag(integration)]
    #[test]
    fn the_logs_are_read_from_the_log_files_of_the_data_folder() {
        let fixture = Fixture::new();
        let logs = fixture.path("data/logs");
        fs::create_dir_all(&logs).unwrap();
        let dated = "2026-12-18 13:20:56.508 INFO  [scan]       ";
        fs::write(
            logs.join("d2r-save-manager.log"),
            format!("{dated}Current\n"),
        )
        .unwrap();
        fs::write(
            logs.join("d2r-save-manager.1.log"),
            format!("{dated}Rolled\n"),
        )
        .unwrap();

        let read = fixture.services().recent_logs(&LogQuery::default());

        let messages: Vec<&str> = read
            .entries
            .iter()
            .map(|entry| entry.message.as_str())
            .collect();
        assert_eq!(messages, ["Rolled", "Current"]);
    }

    #[tag(integration)]
    #[test]
    fn the_logs_of_the_overlay_are_read_from_its_own_files_of_the_same_folder() {
        let fixture = Fixture::new();
        let logs = fixture.path("data/logs");
        fs::create_dir_all(&logs).unwrap();
        for (file, message) in [
            ("d2r-save-manager.log", "Backend"),
            ("d2r-overlay.log", "Current"),
            ("d2r-overlay.1.log", "Rolled"),
        ] {
            let line = format!("2026-12-18 13:20:56.508 INFO  [overlay]    {message}\n");
            fs::write(logs.join(file), line).unwrap();
        }
        let query = LogQuery {
            source: LogSource::Overlay,
            ..LogQuery::default()
        };

        let read = fixture.services().recent_logs(&query);

        let messages: Vec<&str> = read
            .entries
            .iter()
            .map(|entry| entry.message.as_str())
            .collect();
        assert_eq!(messages, ["Rolled", "Current"]);
    }

    #[tag(integration)]
    #[test]
    fn the_older_logs_of_each_source_are_read_while_its_current_one_is_renamed() {
        let fixture = Fixture::new();
        let logs = fixture.path("data/logs");
        fs::create_dir_all(&logs).unwrap();
        for file in ["d2r-save-manager.1.log", "d2r-overlay.1.log"] {
            let line = format!("2026-12-18 13:20:56.508 INFO  [server]     {file}\n");
            fs::write(logs.join(file), line).unwrap();
        }
        let services = fixture.services();
        let read = [LogSource::Application, LogSource::Overlay].map(|source| {
            let query = LogQuery {
                source,
                ..LogQuery::default()
            };
            let entries = services.recent_logs(&query).entries.into_iter();
            entries.map(|entry| entry.message).collect::<Vec<_>>()
        });
        assert_eq!(read, [["d2r-save-manager.1.log"], ["d2r-overlay.1.log"]]);
    }

    #[tag(integration)]
    #[test]
    fn a_backup_deleted_by_the_user_goes_to_the_recycle_bin_of_the_services() {
        let fixture = Fixture::new().with_copies();
        let backup = fixture.path("copies").join("20261216-ROTW");
        fs::create_dir_all(&backup).unwrap();
        assert_eq!(fixture.services().delete_backup("20261216-ROTW"), Ok(()));
        assert_eq!(fixture.trash.trashed(), [backup]);
    }

    #[tag(integration)]
    #[test]
    fn the_data_are_exported_from_the_data_folder() {
        let fixture = Fixture::new();
        fs::create_dir_all(fixture.path("data")).unwrap();
        fs::write(fixture.path("data/settings.json"), r#"{"language":"en"}"#).unwrap();

        let exported = fixture.services().export_data().unwrap();

        let mut zip = zip::ZipArchive::new(io::Cursor::new(exported.bytes)).unwrap();
        let mut settings = String::new();
        io::Read::read_to_string(&mut zip.by_name("settings.json").unwrap(), &mut settings)
            .unwrap();
        assert_eq!(settings, r#"{"language":"en"}"#);
    }

    #[tag(integration)]
    #[test]
    fn the_folder_of_the_logs_of_the_data_folder_is_opened() {
        let fixture = Fixture::new();
        LogCommands::open_logs_folder(&*fixture.services());
        assert_eq!(fixture.folders.opened(), [fixture.path("data/logs")]);
    }
}
