//! A hand-written fake of every port of the router, its answers set by the tests, and what
//! the router asked recorded.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use d2r_app::backup_history::BackupRecord;
use d2r_app::clock::Clock;
use d2r_app::game_process::GameProbe;
use d2r_app::git_sync::GitRepo;
use d2r_app::history_store::{RunPage, page_of};
use d2r_app::library::{ScanSettings, ScanTrigger};
use d2r_app::scan::Languages;
use d2r_app::scan_history::ScanRecord;
use d2r_app::settings::{Backup, Settings};
use d2r_app::snapshot::Snapshot;
use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::language::Language;

use crate::ports::{
    ApiState, BackupRuns, BackupSchedule, BackupState, GitRepoSource, ScanRuns, ScanSchedule,
    SettingsSource, SnapshotSource,
};

/// 2026-01-01T00:00:00Z, the time of the fake clock.
pub(crate) const NEW_YEAR: i64 = 1_767_225_600_000;

/// The answers of the ports, and what the router asked them.
pub(crate) struct FakeApp {
    pub settings: Settings,
    pub snapshot: Arc<Snapshot>,
    pub last_trigger: Option<ScanTrigger>,
    pub game_running: bool,
    pub next_run: Option<i64>,
    pub live: bool,
    pub scan_runs: Vec<ScanRecord>,
    pub backup_running: bool,
    pub backup_runs: Vec<BackupRecord>,
    pub next_daily_at: Option<i64>,
    pub next_game_at: Option<i64>,
    pub git_repo: GitRepo,
    /// Settings of each snapshot asked.
    pub scanned_with: Mutex<Vec<ScanSettings>>,
    /// Folder of each git detection.
    pub git_asked: Mutex<Vec<PathBuf>>,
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
                backup: Backup {
                    enabled: false,
                    dir: String::new(),
                    on_startup: true,
                    game_interval_minutes: 30,
                    daily_time: "22:00".to_owned(),
                    git: false,
                    git_message: "{date}".to_owned(),
                    git_ssh_key: String::new(),
                },
            },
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
            scanned_with: Mutex::default(),
            git_asked: Mutex::default(),
        }
    }

    /// The state of a router whose every port is `app`.
    pub(crate) fn state(app: &Arc<FakeApp>) -> ApiState {
        ApiState {
            settings: app.clone(),
            library: app.clone(),
            describer: ItemDescriber::game(),
            game: app.clone(),
            scan_schedule: app.clone(),
            scan_runs: app.clone(),
            backup_state: app.clone(),
            backup_runs: app.clone(),
            backup_schedule: app.clone(),
            git: app.clone(),
            clock: app.clone(),
        }
    }
}

/// A snapshot of `root` without any save.
pub(crate) fn empty_snapshot(root: PathBuf) -> Snapshot {
    Snapshot {
        scanned_at: NEW_YEAR,
        fingerprint: 0,
        root,
        languages: Languages {
            ui: Language::En,
            items: Language::En,
        },
        root_exists: true,
        folders: Vec::new(),
        characters: Vec::new(),
        stashes: Vec::new(),
        items: Vec::new(),
        hidden_cells: Default::default(),
        signatures: Vec::new(),
    }
}

impl SettingsSource for FakeApp {
    fn current(&self) -> Settings {
        self.settings.clone()
    }
}

impl SnapshotSource for FakeApp {
    fn current(&self, settings: &ScanSettings) -> Arc<Snapshot> {
        self.scanned_with.lock().unwrap().push(settings.clone());
        self.snapshot.clone()
    }

    fn last_trigger(&self) -> Option<ScanTrigger> {
        self.last_trigger
    }
}

impl GameProbe for FakeApp {
    fn is_running(&self) -> bool {
        self.game_running
    }
}

impl ScanSchedule for FakeApp {
    fn next_run(&self) -> Option<i64> {
        self.next_run
    }

    fn is_live(&self) -> bool {
        self.live
    }
}

impl ScanRuns for FakeApp {
    fn page(&self, page: i32, size: i32) -> RunPage<ScanRecord> {
        page_of(&self.scan_runs, page, size)
    }
}

impl BackupState for FakeApp {
    fn is_running(&self) -> bool {
        self.backup_running
    }
}

impl BackupRuns for FakeApp {
    fn page(&self, page: i32, size: i32) -> RunPage<BackupRecord> {
        page_of(&self.backup_runs, page, size)
    }

    fn last(&self) -> Option<BackupRecord> {
        self.backup_runs.last().cloned()
    }
}

impl BackupSchedule for FakeApp {
    fn next_daily_at(&self) -> Option<i64> {
        self.next_daily_at
    }

    fn next_game_at(&self) -> Option<i64> {
        self.next_game_at
    }
}

impl GitRepoSource for FakeApp {
    fn detect_cached(&self, dir: &Path) -> GitRepo {
        self.git_asked.lock().unwrap().push(dir.to_path_buf());
        self.git_repo.clone()
    }
}

impl Clock for FakeApp {
    fn now_millis(&self) -> i64 {
        NEW_YEAR
    }

    fn utc_offset_seconds(&self, _millis: i64) -> i32 {
        3600
    }
}

mod tests {
    use d2r_app::clock::Clock;

    use super::{FakeApp, NEW_YEAR};

    #[test]
    fn the_fake_clock_is_stopped_one_hour_ahead_of_utc() {
        // the timestamps of the errors of Spring are in UTC whatever the local time
        let app = FakeApp::new();
        assert_eq!(app.now_millis(), NEW_YEAR);
        assert_eq!(app.utc_offset_seconds(NEW_YEAR), 3600);
    }
}
