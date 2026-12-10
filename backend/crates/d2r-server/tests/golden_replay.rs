//! Replay of the API golden files (`backend/testdata/golden/api/<language>/`) against the
//! assembled application, on a copy of the reference saves, in the state they were recorded in.
//!
//! With `D2R_GOLDEN_UPDATE=1`, each golden file is rewritten with the exchange produced instead
//! of being compared (`Replay::update`); an exchange outside the API contract still fails.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use d2r_app::backup::game_process::GameProbe;
use d2r_app::history::scan_history::BUILD;
use d2r_core::describe::item_describer::ItemDescriber;
use d2r_http::contract::Contract;
use d2r_http::ports::ApiState;
use d2r_http::router::router;
use d2r_replay::{API_REQUESTS, Replay, replay};
use d2r_server::config::Config;
use d2r_server::services::Services;
use tempfile::TempDir;

/// Modification date of every save of the copy: 2026-01-01T00:00:00Z.
const SAVED_AT_MILLIS: u64 = 1_767_225_600_000;
/// Archive folder of the copy, which holds a second copy of [`ARCHIVED`].
const ARCHIVE: &str = "Archive";
const ARCHIVED: &str = "Lydia.d2s";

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
    let saved_at = SystemTime::UNIX_EPOCH + Duration::from_millis(SAVED_AT_MILLIS);
    for file in [dir.to_path_buf(), dir.join(ARCHIVE)]
        .iter()
        .flat_map(|folder| fs::read_dir(folder).unwrap())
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

/// The configuration of `ApiGoldenFilesTest`: everything in `dir`, interface and items in
/// `language`, scans and copies disabled, the other settings at their defaults.
fn config(dir: &Path, saves: &Path, language: &str) -> Config {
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
        "--d2r.backup.dir=".to_owned(),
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
    let services = Arc::new(Services::new(
        &config(dir.path(), &saves, language),
        Arc::new(StoppedGame),
    ));
    // the startup scan and the startup copy (none: the copies are disabled)
    services.start_scans();
    services.start_backups();
    let app = router(ApiState {
        app: services,
        describer: ItemDescriber::game(),
    });
    let contract = Contract::parse(&fs::read_to_string(testdata("openapi.yaml")).unwrap()).unwrap();
    let golden_dir = testdata("golden/api").join(language);
    let saves_dir = saves.display().to_string();

    let failures = replay(
        app,
        &Replay {
            golden_dir: &golden_dir,
            requests: &API_REQUESTS,
            saves_dir: &saves_dir,
            build: BUILD,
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
}

#[tokio::test]
async fn the_api_answers_like_its_english_golden_files() {
    replay_language("en").await;
}

#[tokio::test]
async fn the_api_answers_like_its_french_golden_files() {
    replay_language("fr").await;
}
