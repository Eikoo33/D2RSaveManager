//! Replay of the API golden files (`backend/testdata/golden/api/<language>/`) against the
//! assembled application, on a copy of the reference saves, in the state they were recorded in.
//!
//! With `D2R_GOLDEN_UPDATE=1`, each golden file is rewritten with the exchange produced instead
//! of being compared (`Replay::update`); an exchange outside the API contract still fails.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use d2r_app::game_process::GameProbe;
use d2r_app::testing::clock::FakeClock;
use d2r_app::testing::folder_opener::FakeFolderOpener;
use d2r_app::testing::trash::FakeTrash;
use d2r_game_data::language::Language;
use d2r_http::contract::Contract;
use d2r_http::ports::ApiState;
use d2r_http::router::router;
use d2r_infra::system_clock::SystemClock;
use d2r_replay::{API_REQUESTS, Replay, replay};
use d2r_server::config::Config;
use d2r_server::logging::{self, LevelSwitch};
use d2r_server::services::services_at;
use d2r_test_tag::tag;
use tempfile::TempDir;
use tracing_subscriber::fmt::writer::BoxMakeWriter;

/// Modification date of every save of the copy: 2026-01-01T00:00:00Z.
const SAVED_AT_MILLIS: u64 = 1_767_225_600_000;
/// Time of the stopped clock of the application, in UTC: 2026-12-01T00:00:00Z, after the last
/// find of the Chronicle of the reference shared stash. The dates the application records (the
/// start of the collection, its finds taken over) are this one.
const NOW_MILLIS: i64 = 1_796_083_200_000;
/// Archive folder of the copy, which holds a second copy of [`ARCHIVED`].
const ARCHIVE: &str = "Archive";
const ARCHIVED: &str = "Lydia.d2s";
/// Dated folder of the copies folder, a backup of the saves of 2026-01-01 of Reign of the
/// Warlock, softcore: the mode shown.
const COPY_DAY: &str = "20260101-ROTW";
/// The saves of [`COPY_DAY`], relative to it: two active characters and an archived one.
const COPIED: [&str; 3] = ["Lydia.d2s", "Eikar.d2s", "Archive/Lydia.d2s"];
/// A folder of the copies folder whose name is not a date, holding a save: not a backup.
const NOT_A_DAY: &str = "notes";
/// Folders of the copies folder that are not backups of the mode shown, each holding a save:
/// a backup of the Expansion, softcore, and a dated folder without a mode (a backup made before
/// the backups by mode).
const OTHER_BACKUPS: [(&str, &str); 2] = [
    ("20260101-EXPANSION", "Testexpension.d2s"),
    ("20260101", "Lydia.d2s"),
];

/// Rewrites the golden files instead of comparing them when it is `1`.
const UPDATE_VARIABLE: &str = "D2R_GOLDEN_UPDATE";

/// The game is never running.
struct StoppedGame;

impl GameProbe for StoppedGame {
    fn is_running(&self) -> bool {
        false
    }
}

/// `backend/testdata/<relative>`.
fn testdata(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata")
        .join(relative)
}

/// The reference saves copied into `dir`, plus `Archive/Lydia.d2s`, all dated
/// [`SAVED_AT_MILLIS`].
fn copy_saves(dir: &Path) {
    fs::create_dir_all(dir.join(ARCHIVE)).unwrap();
    for entry in fs::read_dir(testdata("saves")).unwrap() {
        let source = entry.unwrap().path();
        fs::copy(&source, dir.join(source.file_name().unwrap())).unwrap();
    }
    fs::copy(dir.join(ARCHIVED), dir.join(ARCHIVE).join(ARCHIVED)).unwrap();
    for folder in [dir.to_path_buf(), dir.join(ARCHIVE)] {
        date_files(&folder);
    }
}

/// The copies folder `dir`: the saves of [`COPIED`] in [`COPY_DAY`], a save in [`NOT_A_DAY`] and
/// in each of [`OTHER_BACKUPS`], all dated [`SAVED_AT_MILLIS`].
fn copy_backups(dir: &Path) {
    let day = dir.join(COPY_DAY);
    fs::create_dir_all(day.join(ARCHIVE)).unwrap();
    fs::create_dir_all(dir.join(NOT_A_DAY)).unwrap();
    for copied in COPIED {
        let name = Path::new(copied).file_name().unwrap();
        fs::copy(testdata("saves").join(name), day.join(copied)).unwrap();
    }
    fs::copy(
        testdata("saves").join(ARCHIVED),
        dir.join(NOT_A_DAY).join(ARCHIVED),
    )
    .unwrap();
    for folder in [day.clone(), day.join(ARCHIVE), dir.join(NOT_A_DAY)] {
        date_files(&folder);
    }
    for (folder, save) in OTHER_BACKUPS {
        fs::create_dir_all(dir.join(folder)).unwrap();
        fs::copy(testdata("saves").join(save), dir.join(folder).join(save)).unwrap();
        date_files(&dir.join(folder));
    }
}

/// The log files of an overlay that ran before the replay, in `logs`, the only ones there: the
/// application of the replay writes none.
fn write_overlay_log(logs: &Path) {
    fs::create_dir_all(logs).unwrap();
    fs::write(
        logs.join("d2r-overlay.log"),
        "2026-11-30 20:15:42.118 INFO  [overlay]    Overlay started\n\
         2026-11-30 20:15:42.431 WARN  [overlay]    Shortcut refused: taken\n    \
         by another program\n",
    )
    .unwrap();
}

/// The files of `folder` dated [`SAVED_AT_MILLIS`].
fn date_files(folder: &Path) {
    let saved_at = SystemTime::UNIX_EPOCH + Duration::from_millis(SAVED_AT_MILLIS);
    for file in fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_file())
    {
        fs::File::options()
            .write(true)
            .open(file)
            .unwrap()
            .set_modified(saved_at)
            .unwrap();
    }
}

/// The configuration of the golden files: everything in `dir`, interface and items in
/// `language`, scans and automatic copies disabled (their folder is `copies`), the other
/// settings at their defaults.
fn config(dir: &Path, saves: &Path, copies: &Path, language: &str) -> Config {
    let args: Vec<String> = [
        format!(
            "--d2r.settings-file={}",
            dir.join("data").join("settings.json").display()
        ),
        format!("--d2r.saves-dir={}", saves.display()),
        format!("--d2r.language={language}"),
        format!("--d2r.item-language={language}"),
        "--d2r.scan.interval-minutes=0".to_owned(),
        "--d2r.scan.live-seconds=0".to_owned(),
        "--d2r.backup.enabled=false".to_owned(),
        "--d2r.backup.git=false".to_owned(),
        "--d2r.mule-regex=^(Mule|Toto)".to_owned(),
        format!("--d2r.backup.dir={}", copies.display()),
        "--d2r.backup.on-startup=true".to_owned(),
        "--d2r.backup.game-interval-minutes=30".to_owned(),
        "--d2r.backup.daily-time=22:00".to_owned(),
        "--d2r.backup.git-message=".to_owned(),
        "--d2r.git=".to_owned(),
    ]
    .into();
    Config::read(&args, &|_| None, dir.join("home")).unwrap()
}

/// Replays the golden files of `language` against the application started on a copy of the
/// reference saves, and fails with every difference.
async fn replay_language(language: &str) {
    let dir = TempDir::new().unwrap();
    let saves = dir.path().join("saves");
    copy_saves(&saves);
    let copies = dir.path().join("copies");
    copy_backups(&copies);
    write_overlay_log(&dir.path().join("data").join("logs"));
    // no window opened by the replay
    let folders = Arc::new(FakeFolderOpener::default());
    let services = Arc::new(services_at(
        &config(dir.path(), &saves, &copies, language),
        Arc::new(StoppedGame),
        log_levels(),
        folders.clone(),
        Arc::new(FakeTrash::default()),
        FakeClock::new(NOW_MILLIS, 0),
    ));
    // the startup scan and the startup copy (none: the copies are disabled)
    services.start_scans();
    services.start_backups();
    let app = router(ApiState { app: services });
    let contract = Contract::parse(&fs::read_to_string(testdata("openapi.yaml")).unwrap()).unwrap();
    let golden_dir = testdata("golden/api").join(language);
    let saves_dir = saves.display().to_string();
    let backup_dir = copies.display().to_string();

    let failures = replay(
        app,
        &Replay {
            golden_dir: &golden_dir,
            requests: &API_REQUESTS,
            saves_dir: &saves_dir,
            backup_dir: Some(&backup_dir),
            version: env!("CARGO_PKG_VERSION"),
            contract: &contract,
            update: std::env::var_os(UPDATE_VARIABLE).is_some_and(|value| value == "1"),
        },
    )
    .await;

    let report: Vec<String> = failures.iter().map(ToString::to_string).collect();
    assert!(
        failures.is_empty(),
        "{} exchanges differ from testdata/golden/api/{language}:\n{}",
        failures.len(),
        report.join("\n")
    );
    // the folders opened by the exchanges that open one, in their order
    assert_eq!(
        folders.opened(),
        [
            copies.clone(),
            copies.join("20260101-ROTW"),
            dir.path().join("data").join("logs")
        ]
    );
}

#[tag(golden)]
#[tokio::test]
async fn the_api_answers_like_its_golden_files_in_every_language() {
    for language in Language::ALL {
        replay_language(language.key()).await;
    }
}

/// A switch of the level of logs that no test reads.
fn log_levels() -> LevelSwitch {
    let clock = Arc::new(SystemClock::local());
    logging::dispatch(None, BoxMakeWriter::new(std::io::sink), clock, None).1
}
